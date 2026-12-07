use crate::{mods::writer::Mod, supported_games::SupportedGames};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

#[cfg(any(target_os = "macos", target_os = "linux"))]
pub(crate) mod feral;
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
    /// Whether the game reads its mod list from `used_mods.txt` in the game folder.
    fn uses_mods_file(&self) -> bool {
        true
    }
}

/// Pick the right launcher for this platform and install.
pub(crate) async fn create(
    app_handle: &tauri::AppHandle,
    game_id: SupportedGames,
    game_path: &Path,
) -> Box<dyn GameManager> {
    #[cfg(target_os = "windows")]
    {
        let _ = (game_id, game_path);
        log::info!("Initializing windows game launcher");
        Box::new(windows::WindowsLauncher::new(app_handle).await)
    }

    #[cfg(target_os = "macos")]
    {
        let _ = game_path;
        log::info!("Initializing native (Feral) game launcher for {}", game_id);
        Box::new(feral::FeralLauncher::new(steam_config(app_handle)))
    }

    #[cfg(target_os = "linux")]
    {
        if feral::is_native_install(game_id, game_path) {
            log::info!("Initializing native (Feral) game launcher for {}", game_id);
            Box::new(feral::FeralLauncher::new(steam_config(app_handle)))
        } else {
            log::info!("Initializing linux (Proton) game launcher");
            Box::new(linux::LinuxLauncher::new(app_handle).await)
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "linux"))]
fn steam_config(app_handle: &tauri::AppHandle) -> crate::utils::steam::SteamConfig {
    crate::utils::steam::SteamConfig::from_app_handle(app_handle).unwrap_or(
        crate::utils::steam::SteamConfig {
            steam_path: None,
            steam_library_path: None,
        },
    )
}
