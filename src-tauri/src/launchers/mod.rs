use crate::{mods::writer::Mod, supported_games::SupportedGames};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

#[cfg(any(target_os = "macos", target_os = "linux"))]
mod feral;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;

pub trait GameManager: Send {
    fn launch_game(
        &mut self,
        game_id: SupportedGames,
        game_path: &Path,
        save_path: Option<&PathBuf>, // the absolute path conteining the savegame file too
        mods: &[Mod],                // enabled mods, in load order
    ) -> Result<(), Box<dyn Error>>;
    fn kill_game(&mut self) -> Result<(), Box<dyn Error>>;
    /// Whether the game this launcher started still has a running process.
    fn is_running(&self) -> bool;
    fn is_launching(&self) -> bool {
        false
    }
    /// Whether the game reads its mod list from `used_mods.txt` in the game folder.
    fn uses_mods_file(&self) -> bool {
        true
    }
}

/// A snapshot of the running processes only (no CPU, memory or disk data).
pub(crate) fn processes() -> Result<sysinfo::System, sysinfo::Error> {
    sysinfo::System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_processes(sysinfo::ProcessRefreshKind::nothing()),
    )
}

/// Whether any process whose name contains `name` is running.
pub(crate) fn process_running(name: &str) -> bool {
    processes().is_ok_and(|sys| sys.processes_by_name(name.as_ref()).next().is_some())
}

/// Kill the game a launcher started, by the process name it tracks in `running_exe`.
/// It's forgotten only once every matching process was killed, so a failed stop can be
/// retried.
#[cfg(any(target_os = "windows", target_os = "linux"))]
pub(crate) fn kill_tracked_game(
    running_exe: &mut Option<&'static str>,
) -> Result<(), Box<dyn Error>> {
    let Some(exe_name) = *running_exe else {
        log::warn!("kill_game: no running game");
        return Err("No running game found".into());
    };

    let sys = processes()?;
    let (mut killed, mut failed) = (0, 0);
    for process in sys.processes_by_name(exe_name.as_ref()) {
        if process.kill() {
            killed += 1;
        } else {
            log::warn!("Couldn't kill {} (pid {})", exe_name, process.pid());
            failed += 1;
        }
    }
    log::info!("Killed {} process(es) matching '{}'", killed, exe_name);

    if failed > 0 {
        return Err(format!("Couldn't kill {failed} {exe_name} process(es)").into());
    }
    *running_exe = None;
    Ok(())
}

/// The arguments that make the game load `save_path` on start, as the game's own script:
/// `game_startup_mode campaign_load "<save>";`. The game looks the save up by file name
/// in its saves folder, so the host path isn't passed.
pub(crate) fn save_file_name(save_path: Option<&PathBuf>) -> Result<Option<String>, String> {
    let Some(name) = save_path.and_then(|p| p.file_name()) else {
        return Ok(None);
    };
    let name = name.to_string_lossy();
    Ok(Some(check_name(&name)?.to_string()))
}

/// The game's script has no escaping, so a `"` or `;` would end the entry early.
pub(crate) fn check_name(name: &str) -> Result<&str, String> {
    if name.contains(['"', ';']) {
        return Err(format!(
            "{name:?} can't be passed to the game: names can't contain '\"' or ';'"
        ));
    }
    Ok(name)
}

/// Pick the right launcher for this platform and install. Blocking (the Proton launcher
/// may download umu-launcher), so call it off the async runtime.
pub(crate) fn create(
    app_handle: &tauri::AppHandle,
    game_id: SupportedGames,
    game_path: &Path,
) -> Result<Box<dyn GameManager>, String> {
    #[cfg(target_os = "windows")]
    {
        let _ = (game_id, game_path);
        log::info!("Initializing windows game launcher");
        Ok(Box::new(windows::WindowsLauncher::new(app_handle)))
    }

    #[cfg(target_os = "macos")]
    {
        let _ = game_path;
        log::info!("Initializing native (Feral) game launcher for {}", game_id);
        Ok(Box::new(feral::FeralLauncher::new(steam_config(
            app_handle,
        ))))
    }

    #[cfg(target_os = "linux")]
    {
        let native = crate::defaults::games::DefaultGameInfo::find_by_id(game_id)
            .and_then(|g| g.native_port(game_path))
            .is_some();
        if native {
            log::info!("Initializing native (Feral) game launcher for {}", game_id);
            Ok(Box::new(feral::FeralLauncher::new(steam_config(
                app_handle,
            ))))
        } else {
            log::info!("Initializing linux (Proton) game launcher");
            Ok(Box::new(linux::LinuxLauncher::new(app_handle)?))
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn steam_config(app_handle: &tauri::AppHandle) -> crate::utils::steam::SteamConfig {
    crate::utils::steam::SteamConfig::from_app_handle(app_handle).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_is_passed_by_file_name() {
        let save = PathBuf::from("/home/x/saves/my campaign.save");
        assert_eq!(
            save_file_name(Some(&save)).unwrap().as_deref(),
            Some("my campaign.save")
        );
        assert_eq!(save_file_name(None).unwrap(), None);
        assert!(save_file_name(Some(&PathBuf::from("/s/a;b.save"))).is_err());
    }
}
