use std::error::Error;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;
use tauri::Manager;

/// Upper bound for the downloaded umu-launcher archive (it's a few MB).
const MAX_ARCHIVE_SIZE: u64 = 200 * 1024 * 1024;

use crate::utils;
use crate::utils::steam::SteamConfig;
use crate::{defaults::games::DefaultGameInfo, supported_games::SupportedGames};

#[derive(Debug, Clone)]
struct LauncherRelease {
    release_date: String,
    url: String,
}

#[derive(Debug)]
pub(crate) struct LinuxLauncher {
    runner_path: PathBuf,
    steam_config: SteamConfig,
    running_exe: Option<&'static str>, // use this to kill
    /// The umu-run process. It lives as long as the game, and before the game shows up
    /// it may spend minutes downloading the Steam runtime on its first run.
    umu: Option<Arc<Mutex<Child>>>,
}

impl LinuxLauncher {
    pub fn new(app_handler: &tauri::AppHandle) -> Result<Self, String> {
        let launcher_path = Self::update_or_install(app_handler)
            .map_err(|e| format!("Failed to update or install umu-launcher: {e}"))?;
        ensure_executable(&launcher_path)
            .map_err(|e| format!("Couldn't make {} executable: {e}", launcher_path.display()))?;

        let steam_config = SteamConfig::from_app_handle(app_handler).unwrap_or_default();

        Ok(Self {
            runner_path: launcher_path,
            steam_config,
            running_exe: None,
            umu: None,
        })
    }

    fn umu_alive(&self) -> bool {
        self.umu.as_ref().is_some_and(|child| {
            matches!(
                child
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .try_wait(),
                Ok(None)
            )
        })
    }

    fn get_launcher_base_path(app_handler: &tauri::AppHandle) -> Result<PathBuf, Box<dyn Error>> {
        let app_data = app_handler.path().app_data_dir()?;
        Ok(app_data.join("umu-launcher"))
    }

    // returns the path of the executable itself
    fn update_or_install(app_handler: &tauri::AppHandle) -> Result<PathBuf, Box<dyn Error>> {
        let launcher_dir = Self::get_launcher_base_path(app_handler)?;
        let runner_path = launcher_dir.join("umu/umu-run");
        let version_file_path = launcher_dir.join("version");
        let installed = runner_path.exists() && version_file_path.exists();

        match Self::update(app_handler, &launcher_dir, &version_file_path) {
            Ok(()) => Ok(runner_path),
            // The update needs the network (and GitHub's rate limit allowing it). If it
            // fails but umu is already installed, launch with the installed copy.
            Err(e) if installed => {
                log::warn!(
                    "Couldn't update umu-launcher, using the installed copy: {}",
                    e
                );
                Ok(runner_path)
            }
            Err(e) => Err(e),
        }
    }

    /// Install the latest umu-launcher release, unless the installed one is current.
    fn update(
        app_handler: &tauri::AppHandle,
        launcher_dir: &Path,
        version_file_path: &Path,
    ) -> Result<(), Box<dyn Error>> {
        let launcher = Self::get_runner_release()?;

        if let Ok(current_version) = std::fs::read_to_string(version_file_path) {
            let current_version_date =
                chrono::DateTime::parse_from_rfc3339(current_version.trim())?
                    .with_timezone(&chrono::Utc);
            let launcher_release_date =
                chrono::DateTime::parse_from_rfc3339(&launcher.release_date)?
                    .with_timezone(&chrono::Utc);

            if launcher_release_date <= current_version_date {
                log::info!(
                    "umu-launcher up to date (current={}, remote={})",
                    current_version.trim(),
                    launcher.release_date
                );
                return Ok(());
            }
        }

        log::info!(
            "Downloading latest umu-launcher (release_date={})",
            launcher.release_date
        );

        let mut res = utils::download(app_handler, &launcher.url, "linux-runner")?;
        let archive = res
            .body_mut()
            .with_config()
            .limit(MAX_ARCHIVE_SIZE)
            .read_to_vec()?;

        // Unpack next to the install and swap it in only once it's complete, so a failed
        // or partial extraction never leaves a broken umu behind, and files from the old
        // release don't linger.
        let staging_dir = launcher_dir.with_extension("new");
        if staging_dir.exists() {
            std::fs::remove_dir_all(&staging_dir)?;
        }
        std::fs::create_dir_all(&staging_dir)?;

        log::info!("Extracting linux runner to {}", staging_dir.display());
        tar::Archive::new(archive.as_slice()).unpack(&staging_dir)?;

        if !staging_dir.join("umu/umu-run").exists() {
            std::fs::remove_dir_all(&staging_dir)?;
            return Err("The umu-launcher archive has no umu/umu-run".into());
        }

        // write the release date to a version file
        File::create(staging_dir.join("version"))?.write_all(launcher.release_date.as_bytes())?;

        if launcher_dir.exists() {
            std::fs::remove_dir_all(launcher_dir)?;
        }
        std::fs::rename(&staging_dir, launcher_dir)?;
        log::info!("Installed umu-launcher to {}", launcher_dir.display());

        Ok(())
    }

    fn get_runner_release() -> Result<LauncherRelease, Box<dyn Error>> {
        let res = ureq::get(
            "https://api.github.com/repos/Open-Wine-Components/umu-launcher/releases/latest",
        )
        .call()?
        .body_mut()
        .read_json::<serde_json::Value>()?;

        let Some(release_date) = res.get("updated_at").and_then(|v| v.as_str()) else {
            return Err("Failed to get updated_at from GitHub API response".into());
        };

        let Some(assets) = res.get("assets").and_then(|v| v.as_array()) else {
            return Err("Failed to get assets from GitHub API response".into());
        };

        let asset_name = |asset: &serde_json::Value| -> Option<String> {
            asset
                .get("name")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };
        let download_url = |asset: &serde_json::Value| -> Option<String> {
            asset
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .map(str::to_string)
        };

        // The tarball itself, not its `.sha512sum` sibling (both contain "zipapp").
        let zipapp = assets
            .iter()
            .find(|asset| {
                asset_name(asset)
                    .is_some_and(|name| name.contains("zipapp") && name.ends_with(".tar"))
            })
            .ok_or("Failed to find the zipapp asset in the GitHub API response")?;
        let zipapp_url =
            download_url(zipapp).ok_or("Failed to get zipapp URL from GitHub API response")?;

        Ok(LauncherRelease {
            release_date: release_date.to_string(),
            url: zipapp_url,
        })
    }
}

impl super::GameManager for LinuxLauncher {
    fn launch_game(
        &mut self,
        game_id: SupportedGames,
        game_path: &Path,
        save_path: Option<&PathBuf>,
        _mods: &[crate::mods::writer::Mod], // read from used_mods.txt instead
    ) -> Result<(), Box<dyn Error>> {
        let game_id_str: String = game_id.into();
        log::info!(
            "LinuxLauncher::launch_game game={}, path={}, save={:?}",
            game_id_str,
            game_path.display(),
            save_path
        );
        let steam_config = self.steam_config.clone();

        // umu-run is a zipapp with a `python3` shebang, so run it directly rather than
        // through an interpreter name that varies between distros.
        let mut command = Command::new(&self.runner_path);

        command.current_dir(game_path); // umu needs to be run in the game directory to find the used_mods.txt file

        if SteamConfig::is_steam_install(game_path) {
            let pfx_path = steam_config
                .retrieve_wine_pfx_path(game_id)
                .ok_or("Failed to find wine prefix path")?;

            let proton_version_file = File::open(pfx_path.join("version"));
            let mut proton_version = String::new();

            std::io::Read::read_to_string(
                &mut proton_version_file.expect("Couldn't read the proton version file"),
                &mut proton_version,
            )
            .expect("Couldn't parse the proton version file");

            log::info!("Wine prefix: {}", pfx_path.display());
            log::info!("PROTONPATH={}", proton_version.trim());
            command.env("PROTONPATH", proton_version.trim());
            command.env("WINEPREFIX", pfx_path.join("pfx/"));
            command.env("SteamGameId", &game_id_str);

            // we have to make sure steam is running, otherwise umu will fail to launch the game.
            steam_config
                .run_steam()
                .map_err(|e| format!("Failed to start Steam: {:?}", e))?;
        }

        let game_preset =
            DefaultGameInfo::find_by_id(game_id).ok_or("Couldn't find game preset")?;

        command.arg(game_preset.executable_name);
        command.arg("used_mods.txt;");

        if let Some(save_name) = super::save_file_name(save_path)? {
            log::info!("Loading save: {}", save_name);
            // Wine quotes the name if it has spaces; the `;` ends the statement.
            command
                .args(["game_startup_mode", "campaign_load"])
                .arg(save_name)
                .arg(";");
        }

        log::info!("Spawning game process");
        log::debug!("Running command: {:?}", command);

        let child = command.spawn().map_err(|e| {
            format!(
                "Couldn't start umu-run ({}): {e}",
                self.runner_path.display()
            )
        })?;
        let child = Arc::new(Mutex::new(child));

        // Reap umu-run once it exits, so it doesn't linger as a zombie.
        let reaped = Arc::clone(&child);
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(1));
                let status = reaped
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .try_wait();
                if !matches!(status, Ok(None)) {
                    return;
                }
            }
        });

        self.umu = Some(child);
        self.running_exe = Some(game_preset.executable_name);
        Ok(())
    }

    fn kill_game(&mut self) -> Result<(), Box<dyn Error>> {
        // Stop umu-run too, in case the game hasn't shown up yet (e.g. it's still
        // downloading the runtime).
        if self.umu_alive()
            && let Some(child) = &self.umu
            && let Err(e) = child.lock().unwrap_or_else(PoisonError::into_inner).kill()
        {
            log::warn!("Couldn't stop umu-run: {e}");
        }
        super::kill_tracked_game(&mut self.running_exe)
    }

    fn is_running(&self) -> bool {
        self.running_exe.is_some_and(super::process_running)
    }

    fn is_launching(&self) -> bool {
        self.umu_alive()
    }
}

/// The tarball should keep umu-run's executable bit, but make sure: we exec it directly.
fn ensure_executable(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;

    let mut permissions = std::fs::metadata(path)?.permissions();
    if permissions.mode() & 0o111 == 0 {
        permissions.set_mode(permissions.mode() | 0o755);
        std::fs::set_permissions(path, permissions)?;
    }
    Ok(())
}
