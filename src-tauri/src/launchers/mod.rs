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
    /// Whether the game reads its mod list from `used_mods.txt` in the game folder.
    fn uses_mods_file(&self) -> bool {
        true
    }
}

/// Whether any process whose name contains `name` is running.
#[cfg(any(target_os = "windows", target_os = "linux"))]
pub(crate) fn process_running(name: &str) -> bool {
    sysinfo::System::new_with_specifics(
        sysinfo::RefreshKind::nothing().with_processes(sysinfo::ProcessRefreshKind::nothing()),
    )
    .is_ok_and(|sys| sys.processes_by_name(name.as_ref()).next().is_some())
}

/// Pick the right launcher for this platform and install.
pub(crate) async fn create(
    app_handle: &tauri::AppHandle,
    game_id: SupportedGames,
    game_path: &Path,
) -> Result<Box<dyn GameManager>, String> {
    #[cfg(target_os = "windows")]
    {
        let _ = (game_id, game_path);
        log::info!("Initializing windows game launcher");
        Ok(Box::new(windows::WindowsLauncher::new(app_handle).await))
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
            Ok(Box::new(linux::LinuxLauncher::new(app_handle).await?))
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn steam_config(app_handle: &tauri::AppHandle) -> crate::utils::steam::SteamConfig {
    crate::utils::steam::SteamConfig::from_app_handle(app_handle).unwrap_or_default()
}
