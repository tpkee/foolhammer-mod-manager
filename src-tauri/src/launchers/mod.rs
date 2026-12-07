use crate::{mods::writer::Mod, supported_games::SupportedGames};
use std::{
    error::Error,
    path::{Path, PathBuf},
};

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
    let _ = (game_id, game_path);

    #[cfg(target_os = "windows")]
    {
        log::info!("Initializing windows game launcher");
        Box::new(windows::WindowsLauncher::new(app_handle).await)
    }

    #[cfg(target_os = "linux")]
    {
        log::info!("Initializing linux (Proton) game launcher");
        Box::new(linux::LinuxLauncher::new(app_handle).await)
    }
}
