//! Launcher for the native Feral Interactive ports (macOS and native Linux).
//!
//! The Feral build ignores the `used_mods.txt;` argument the Windows/Proton launchers
//! pass, and always shows its own launcher ("PGOW") first. We get around both by
//! editing Feral's preferences file before starting the game:
//!
//! - `Setup/GameOptionsDialogShouldShow = 0` is the launcher's own "show at startup"
//!   checkbox, so the game goes straight in.
//! - `MacDoze/Config/ExtraCommandLine` is appended to the game's command line when
//!   `ExtraCommandLineEnabled = 1`. We put the ordered `mod "x.pack";` list there,
//!   which is exactly what the Windows game reads from `used_mods.txt`.
//! - `SystemMonitor/Config/QuitIntentional = 1` stops Feral from holding the game at
//!   its "the game quit unexpectedly" prompt after we killed it last time.
//!
//! These values are left in place after the game quits, so launching it from Steam
//! afterwards reuses the last mod list (and save) and skips Feral's launcher.
//!
//! The game only resolves `mod` entries against its data folder and Feral's virtual
//! `mods` folder (`VFS/Local/mods`), so every enabled pack that lives elsewhere (Steam
//! Workshop, custom folders) is symlinked there first, the same way Feral's own
//! launcher does it.

mod prefs;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::defaults::games::{DefaultGameInfo, FeralGameInfo, FeralPlatform};
use crate::mods::writer::Mod;
use crate::supported_games::SupportedGames;
use crate::utils::steam::SteamConfig;
use prefs::Registry;

#[cfg(target_os = "macos")]
const PREFS_FILE: &str = "Preferences Data";
#[cfg(not(target_os = "macos"))]
const PREFS_FILE: &str = "preferences";

use super::{check_name, processes};

fn is_running(process_name: &str) -> bool {
    processes().is_ok_and(|sys| sys.processes_by_exact_name(process_name.as_ref()).count() > 0)
}

#[derive(Debug)]
pub(crate) struct FeralLauncher {
    steam_config: SteamConfig,
    /// Set while a game we started may be running.
    process_name: Option<&'static str>,
}

impl FeralLauncher {
    pub fn new(steam_config: SteamConfig) -> Self {
        Self {
            steam_config,
            process_name: None,
        }
    }
}

impl super::GameManager for FeralLauncher {
    fn launch_game(
        &mut self,
        game_id: SupportedGames,
        game_path: &Path,
        save_path: Option<&PathBuf>,
        mods: &[Mod],
    ) -> Result<(), Box<dyn Error>> {
        log::info!(
            "FeralLauncher::launch_game game={}, path={}, save={:?}, mods={}",
            game_id,
            game_path.display(),
            save_path,
            mods.len()
        );

        let info = DefaultGameInfo::find_by_id(game_id)
            .and_then(|g| g.feral.as_ref())
            .ok_or("Game has no native port")?;
        let platform = info.current();

        // The game rewrites its preferences when it quits, so editing them while it runs
        // would be pointless (and a second instance would just fail).
        if is_running(platform.process_name) {
            return Err("The game is already running".into());
        }

        let data_dir = info
            .data_dir()
            .ok_or("Couldn't resolve the Feral data folder")?;
        let game_data_dir = crate::resolve_existing_path!(game_path, platform.mods_path);

        let load_names = link_mods(
            mods,
            &data_dir.join("VFS/Local/mods"),
            game_data_dir.as_deref(),
        )?;
        let command_line = build_command_line(&load_names, save_path)?;
        log::info!("Feral extra command line: {}", command_line);

        write_preferences(info, &data_dir.join(PREFS_FILE), &command_line)?;

        if let Err(e) = self.steam_config.run_steam() {
            log::warn!("Couldn't make sure Steam is running: {:?}", e);
        }

        spawn(platform, game_id, game_path)?;
        self.process_name = Some(platform.process_name);
        Ok(())
    }

    fn kill_game(&mut self) -> Result<(), Box<dyn Error>> {
        let process_name = self.process_name.ok_or("No running game found")?;

        let sys = processes()?;
        let mut killed = 0;
        for process in sys.processes_by_exact_name(process_name.as_ref()) {
            log::info!("Killing {} (pid {})", process_name, process.pid());
            if process.kill() {
                killed += 1;
            }
        }
        if killed == 0 {
            return Err(
                format!("No running process named {process_name:?} could be killed").into(),
            );
        }
        self.process_name = None;
        Ok(())
    }

    fn uses_mods_file(&self) -> bool {
        false
    }

    fn is_running(&self) -> bool {
        self.process_name.is_some_and(is_running)
    }
}

/// Make every enabled pack visible to the game and return the names to load them by,
/// in load order.
///
/// Packs in the game's data folder are loaded from there. Everything else (Workshop)
/// gets a symlink in `vfs_mods_dir`, after every symlink already there is removed (ours
/// from earlier launches and Feral's launcher's alike), so disabled mods don't linger.
fn link_mods(
    mods: &[Mod],
    vfs_mods_dir: &Path,
    game_data_dir: Option<&Path>,
) -> Result<Vec<String>, Box<dyn Error>> {
    std::fs::create_dir_all(vfs_mods_dir)?;
    for entry in std::fs::read_dir(vfs_mods_dir)? {
        let path = entry?.path();
        if path.is_symlink() {
            std::fs::remove_file(&path)?;
        }
    }

    let mut seen = std::collections::HashSet::new();
    let mut load_names = Vec::with_capacity(mods.len());
    for m in mods {
        let file_name = format!("{}.pack", m.name);
        if !seen.insert(file_name.to_lowercase()) {
            log::warn!(
                "Skipping {}: another enabled pack is already loaded as {}",
                m.path.display(),
                file_name
            );
            continue;
        }
        if game_data_dir.is_some() && m.path.parent() == game_data_dir {
            load_names.push(file_name);
            continue;
        }
        // Feral lower-cases everything it links into the VFS; do the same so names
        // resolve identically on case-sensitive file systems.
        let load_name = file_name.to_lowercase();
        let link = vfs_mods_dir.join(&load_name);
        if link.symlink_metadata().is_ok() {
            // A real file the user put there (we just removed every symlink).
            log::warn!(
                "{} already exists in Feral's mods folder, loading it instead of {}",
                link.display(),
                m.path.display()
            );
        } else {
            std::os::unix::fs::symlink(&m.path, &link).map_err(|e| {
                format!(
                    "Couldn't link {} to {}: {e}",
                    m.path.display(),
                    link.display()
                )
            })?;
        }
        load_names.push(load_name);
    }
    Ok(load_names)
}

/// The script appended to the game's command line: the same `mod "x.pack";` entries
/// the Windows game reads from `used_mods.txt`, plus the save to load, if any.
fn build_command_line(
    load_names: &[String],
    save_path: Option<&PathBuf>,
) -> Result<String, Box<dyn Error>> {
    let mut entries = Vec::with_capacity(load_names.len() + 1);
    for name in load_names {
        entries.push(format!("mod \"{}\";", check_name(name)?));
    }

    if let Some(save_name) = super::save_file_name(save_path)? {
        entries.push(format!("game_startup_mode campaign_load \"{save_name}\";"));
    }

    Ok(entries.join(" "))
}

/// Point Feral at our mod list and skip its launcher.
fn write_preferences(
    info: &FeralGameInfo,
    prefs_path: &Path,
    command_line: &str,
) -> Result<(), Box<dyn Error>> {
    let mut registry = match std::fs::read_to_string(prefs_path) {
        Ok(xml) => Registry::parse(&xml)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Registry::default(),
        Err(e) => return Err(e.into()),
    };

    let setup = [
        "HKEY_CURRENT_USER",
        "Software",
        "Feral Interactive",
        info.prefs_game_key,
        "Setup",
    ];
    let doze = ["HKEY_CURRENT_USER", "Software", "MacDoze", "Config"];
    let monitor = ["HKEY_CURRENT_USER", "Software", "SystemMonitor", "Config"];

    registry.set_integer(&setup, "GameOptionsDialogShouldShow", 0);
    registry.set_integer(&doze, "ExtraCommandLineEnabled", 1);
    registry.set_string(&doze, "ExtraCommandLine", command_line);
    registry.set_integer(&monitor, "QuitIntentional", 1);

    std::fs::write(prefs_path, registry.to_xml()?)?;
    Ok(())
}

fn spawn(
    platform: &FeralPlatform,
    game_id: SupportedGames,
    game_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let target = game_path.join(platform.launch_target);
    let mut command = if cfg!(target_os = "macos") {
        // Go through LaunchServices: exec'ing the binary directly makes it exit right
        // after Steam init.
        let mut c = Command::new("open");
        c.arg("-a").arg(target);
        c
    } else {
        let app_id: String = game_id.into();
        let mut c = Command::new(target);
        c.current_dir(game_path)
            .env("SteamAppId", &app_id)
            .env("SteamGameId", &app_id);
        c
    };

    log::debug!("Running command: {:?}", command);
    let mut child = command.spawn()?;
    // Reap the child when it exits, or it lingers as a zombie under the game's process
    // name and `is_running` keeps matching it.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_line_keeps_order_and_adds_save() {
        let names = vec!["!b.pack".to_string(), "a.pack".to_string()];
        let save = PathBuf::from("/saves/my campaign.save");
        assert_eq!(
            build_command_line(&names, Some(&save)).unwrap(),
            r#"mod "!b.pack"; mod "a.pack"; game_startup_mode campaign_load "my campaign.save";"#
        );
        assert_eq!(build_command_line(&[], None).unwrap(), "");
    }

    #[test]
    fn command_line_rejects_unsafe_names() {
        let bad = vec!["a\"b.pack".to_string(), "ok.pack".to_string()];
        assert!(build_command_line(&bad, None).is_err());
        let bad_save = PathBuf::from("/saves/x;y.save");
        assert!(build_command_line(&["ok.pack".to_string()], Some(&bad_save)).is_err());
    }

    #[test]
    fn links_workshop_packs_and_clears_old_links() {
        let root = std::env::temp_dir().join(format!("feral-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (data, workshop, vfs) = (root.join("data"), root.join("workshop"), root.join("vfs"));
        for dir in [&data, &workshop, &vfs] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(data.join("Local.pack"), "").unwrap();
        std::fs::write(workshop.join("Shop.pack"), "").unwrap();
        std::os::unix::fs::symlink(workshop.join("Shop.pack"), vfs.join("old.pack")).unwrap();
        std::fs::write(vfs.join("user.pack"), "").unwrap();

        let m = |name: &str, dir: &Path| Mod {
            name: name.to_string(),
            path: dir.join(format!("{name}.pack")),
            order: 0,
            from_steam_workshop: false,
        };
        let names = link_mods(
            &[m("Shop", &workshop), m("Local", &data)],
            &vfs,
            Some(&data),
        )
        .unwrap();

        assert_eq!(names, ["shop.pack", "Local.pack"]);
        assert!(vfs.join("shop.pack").is_symlink());
        assert!(!vfs.join("old.pack").exists());
        assert!(vfs.join("user.pack").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn name_collisions_dont_fail_the_launch() {
        let root = std::env::temp_dir().join(format!("feral-collide-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (one, two, vfs) = (root.join("111"), root.join("222"), root.join("vfs"));
        for dir in [&one, &two, &vfs] {
            std::fs::create_dir_all(dir).unwrap();
        }
        std::fs::write(one.join("Shop.pack"), "").unwrap();
        std::fs::write(two.join("shop.pack"), "").unwrap();
        std::fs::write(vfs.join("user.pack"), "").unwrap();

        let m = |name: &str, dir: &Path| Mod {
            name: name.to_string(),
            path: dir.join(format!("{name}.pack")),
            order: 0,
            from_steam_workshop: true,
        };
        let names = link_mods(
            &[m("Shop", &one), m("shop", &two), m("user", &two)],
            &vfs,
            None,
        )
        .unwrap();

        assert_eq!(names, ["shop.pack", "user.pack"]);
        assert_eq!(
            std::fs::read_link(vfs.join("shop.pack")).unwrap(),
            one.join("Shop.pack")
        );
        assert!(vfs.join("user.pack").is_file());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
