use std::path::{Path, PathBuf};

use tauri::Manager;

use crate::{join_path, supported_games::SupportedGames, utils::steam::SteamConfig};

pub fn generate_store_path(app: &tauri::AppHandle, relative_path: &str) -> std::path::PathBuf {
    let path = app
        .path()
        .config_dir()
        .expect("Failed to get config directory")
        .join(format!("foolhammer-mod-manager/{}", relative_path));
    log::debug!("Store path for '{}': {}", relative_path, path.display());
    path
}

#[cfg_attr(not(target_os = "linux"), allow(unused_variables))]
pub fn retrieve_saves_absolute_path(
    game_id: SupportedGames,
    relative_path: &str,
    steam_config: &SteamConfig,
    game_path: &Path,
) -> Option<PathBuf> {
    let game_id_str: String = game_id.into();
    log::info!(
        "Resolving saves path for game {} (relative: {})",
        game_id_str,
        relative_path
    );

    let data_dir = dirs::data_dir().expect("Failed to get data directory");

    let path = match std::env::consts::OS {
        "windows" => {
            log::info!("Saves path (windows data dir): {}", data_dir.display());
            Some(data_dir)
        }
        #[cfg(target_os = "macos")]
        "macos" => {
            let path = feral_saves_path(game_id, relative_path);
            log::info!("Saves path (macOS/Feral): {:?}", path);
            path
        }
        #[cfg(target_os = "linux")]
        _ if crate::launchers::feral::is_native_install(game_id, game_path) => {
            let path = feral_saves_path(game_id, relative_path);
            log::info!("Saves path (linux/Feral): {:?}", path);
            path
        }
        _ => {
            if let Some(steam_path) = steam_config.get_steam_path() {
                let path = join_path!(
                    &steam_path,
                    "steamapps",
                    "compatdata",
                    &game_id_str,
                    "pfx",
                    "drive_c",
                    "users",
                    "steamuser",
                    "AppData",
                    "Roaming",
                    relative_path
                );
                log::info!("Saves path (linux/proton): {}", path.display());
                Some(path)
            } else {
                log::warn!(
                    "Saves path unavailable for game {}: no Steam path configured",
                    game_id_str
                );
                None
            }
        }
    };

    if let Some(ref p) = path
        && !p.exists()
    {
        log::warn!("Saves path does not exist: {}", p.display());
    }

    path
}

/// Saves folder of a native Feral port. Feral maps `Roaming\The Creative Assembly\<Game>`
/// onto `SaveData/Steam Saves (<steam id>)/<Game>` (see vfs-config.xml in the app bundle).
/// With several Steam accounts, the most recently used one wins.
#[cfg(any(target_os = "macos", target_os = "linux"))]
fn feral_saves_path(game_id: SupportedGames, relative_path: &str) -> Option<PathBuf> {
    let save_data = crate::launchers::feral::feral_data_dir(game_id)?.join("SaveData");
    let steam_saves = std::fs::read_dir(&save_data)
        .ok()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir() && e.file_name().to_string_lossy().starts_with("Steam Saves"))
        .max_by_key(|e| e.metadata().and_then(|m| m.modified()).ok())?
        .path();
    let relative = relative_path
        .trim_matches('/')
        .trim_start_matches("The Creative Assembly/");
    Some(steam_saves.join(relative))
}
