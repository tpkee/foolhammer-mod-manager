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

use crate::defaults::games::{DefaultGameInfo, FeralGameInfo};
use crate::mods::writer::Mod;
use crate::supported_games::SupportedGames;
use crate::utils::steam::SteamConfig;
use prefs::Registry;

#[cfg(target_os = "macos")]
const PREFS_FILE: &str = "Preferences Data";
#[cfg(not(target_os = "macos"))]
const PREFS_FILE: &str = "preferences";

#[cfg(target_os = "macos")]
const VENDOR_DIR: &str = "Feral Interactive";
#[cfg(not(target_os = "macos"))]
const VENDOR_DIR: &str = "feral-interactive";

fn feral_info(game_id: SupportedGames) -> Option<&'static FeralGameInfo> {
    DefaultGameInfo::find_by_id(game_id)?.feral.as_ref()
}

fn process_name(info: &FeralGameInfo) -> &'static str {
    if cfg!(target_os = "macos") {
        info.mac_process_name
    } else {
        info.linux_process_name
    }
}

/// Feral's per-game data folder (preferences, VFS, saves).
pub fn feral_data_dir(game_id: SupportedGames) -> Option<PathBuf> {
    let info = feral_info(game_id)?;
    // ~/Library/Application Support | ~/.local/share
    Some(dirs::data_dir()?.join(VENDOR_DIR).join(info.data_dir_name))
}

/// Whether `game_path` holds a native Feral build (as opposed to the Windows build run
/// through Proton).
#[cfg_attr(target_os = "macos", allow(dead_code))]
pub fn is_native_install(game_id: SupportedGames, game_path: &Path) -> bool {
    feral_info(game_id).is_some_and(|info| {
        let marker = if cfg!(target_os = "macos") {
            info.mac_app_bundle
        } else {
            info.linux_launch_script
        };
        game_path.join(marker).exists()
    })
}

/// A snapshot of the running processes only (no CPU, memory or disk data).
fn processes() -> Result<sysinfo::System, sysinfo::Error> {
    sysinfo::System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_processes(sysinfo::ProcessRefreshKind::nothing()),
    )
}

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

        let info = feral_info(game_id).ok_or("Game has no native port")?;
        let process_name = process_name(info);

        // The game rewrites its preferences when it quits, so editing them while it runs
        // would be pointless (and a second instance would just fail).
        if is_running(process_name) {
            return Err("The game is already running".into());
        }

        let data_dir = feral_data_dir(game_id).ok_or("Couldn't resolve the Feral data folder")?;
        let game_data_dir = DefaultGameInfo::find_by_id(game_id).and_then(|g| {
            crate::resolve_existing_path!(game_path, g.platform_mods_path(game_path))
        });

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

        spawn(info, game_id, game_path)?;
        self.process_name = Some(process_name);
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
}

/// Make every enabled pack visible to the game and return the names to load them by,
/// in load order.
///
/// Packs already in the game's data folder or in `vfs_mods_dir` are used as they are;
/// everything else gets a symlink in `vfs_mods_dir`. Links made for an earlier launch
/// that aren't needed any more are removed; links made by anyone else are left alone.
fn link_mods(
    mods: &[Mod],
    vfs_mods_dir: &Path,
    game_data_dir: Option<&Path>,
) -> Result<Vec<String>, Box<dyn Error>> {
    std::fs::create_dir_all(vfs_mods_dir)?;

    let mut seen = std::collections::HashSet::new();
    let mut our_links = Vec::new();
    let load_names = mods
        .iter()
        .map(|m| {
            let file_name = format!("{}.pack", m.name);
            // Feral's VFS is case-insensitive, so two packs that differ only by case would
            // end up as the same file.
            if !seen.insert(file_name.to_lowercase()) {
                return Err(format!(
                    "Two enabled mods are both called {file_name:?} (ignoring case); disable one of them"
                )
                .into());
            }
            let parent = m.path.parent();
            if parent == Some(vfs_mods_dir) || (game_data_dir.is_some() && parent == game_data_dir)
            {
                return Ok(file_name);
            }
            // Feral lower-cases everything it links into the VFS; do the same so names
            // resolve identically on case-sensitive file systems.
            let link_name = file_name.to_lowercase();
            if link_pack(&m.path, &vfs_mods_dir.join(&link_name))? {
                our_links.push(link_name.clone());
            }
            Ok(link_name)
        })
        .collect::<Result<Vec<String>, Box<dyn Error>>>()?;

    replace_our_links(vfs_mods_dir, &our_links)?;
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

    // Inside the Feral VFS the host path means nothing; the game looks the save up by
    // name in its own save folder.
    if let Some(save_name) = save_path.and_then(|p| p.file_name()) {
        let save_name = save_name.to_string_lossy();
        entries.push(format!(
            "game_startup_mode campaign_load \"{}\";",
            check_name(&save_name)?
        ));
    }

    Ok(entries.join(" "))
}

/// The game's script has no escaping, so a `"` or `;` would end the entry early.
fn check_name(name: &str) -> Result<&str, String> {
    if name.contains(['"', ';']) {
        return Err(format!(
            "{name:?} can't be passed to the game: names can't contain '\"' or ';'"
        ));
    }
    Ok(name)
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
    info: &FeralGameInfo,
    game_id: SupportedGames,
    game_path: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut command = if cfg!(target_os = "macos") {
        // Go through LaunchServices: exec'ing the binary directly makes it exit right
        // after Steam init.
        let mut c = Command::new("open");
        c.arg("-a").arg(game_path.join(info.mac_app_bundle));
        c
    } else {
        let app_id: String = game_id.into();
        let mut c = Command::new(game_path.join(info.linux_launch_script));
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

/// Point `link` at `target`. Returns whether `link` is now our symlink, or `false` if a
/// real file with that name was already there (the user put it there, so it's used as is).
fn link_pack(target: &Path, link: &Path) -> std::io::Result<bool> {
    match std::fs::read_link(link) {
        Ok(existing) if existing == target => return Ok(true),
        Ok(_) => std::fs::remove_file(link)?,
        Err(_) if link.exists() => {
            log::warn!(
                "{} exists and isn't a symlink; using it as is",
                link.display()
            );
            return Ok(false);
        }
        Err(_) => {}
    }
    std::os::unix::fs::symlink(target, link)?;
    Ok(true)
}

/// Lists the links in the VFS mods folder that this app made, so disabled mods can be
/// unlinked without touching the links Feral's own launcher keeps in the same folder.
const OUR_LINKS_FILE: &str = ".foolhammer-links";

/// Remove the links made for the previous launch that this one doesn't use, so a
/// disabled mod doesn't stay in the game's mods folder, then record this launch's links.
fn replace_our_links(dir: &Path, keep: &[String]) -> std::io::Result<()> {
    let list_path = dir.join(OUR_LINKS_FILE);
    let previous = std::fs::read_to_string(&list_path).unwrap_or_default();
    for name in previous
        .lines()
        .filter(|name| !keep.iter().any(|k| k == name))
    {
        let path = dir.join(name);
        if path.is_symlink() {
            log::debug!("Removing stale mod link {}", path.display());
            let _ = std::fs::remove_file(&path);
        }
    }
    std::fs::write(list_path, keep.join("\n"))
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
    fn only_our_stale_links_are_removed() {
        let dir = std::env::temp_dir().join(format!("feral-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let target = dir.join("target.pack");
        std::fs::write(&target, "").unwrap();
        let link = |name: &str| std::os::unix::fs::symlink(&target, dir.join(name)).unwrap();

        link("ours-kept.pack");
        link("ours-disabled.pack");
        link("feral.pack");
        std::fs::write(
            dir.join(OUR_LINKS_FILE),
            "ours-kept.pack\nours-disabled.pack",
        )
        .unwrap();

        replace_our_links(&dir, &["ours-kept.pack".to_string()]).unwrap();

        assert!(dir.join("ours-kept.pack").is_symlink());
        assert!(!dir.join("ours-disabled.pack").is_symlink());
        assert!(dir.join("feral.pack").is_symlink());
        assert_eq!(
            std::fs::read_to_string(dir.join(OUR_LINKS_FILE)).unwrap(),
            "ours-kept.pack"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
