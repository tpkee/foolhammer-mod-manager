use std::path::PathBuf;

use steamlocate::SteamDir;
use tauri::Emitter;

use crate::db::{Db, schema::mods};
use crate::stores::mods::mod_ids;
use crate::{
    defaults::system::STEAMDIR_INSTANCE, mods::pack::ModPack, resolve_existing_path,
    stores::StoreDocument, stores::settings::SettingsStore, supported_games::SupportedGames,
    utils::AppError,
};
use diesel::prelude::*;
use std::collections::HashSet;
use tauri::Manager;

#[derive(Debug, Clone, Default)]
pub struct SteamConfig {
    pub steam_path: Option<PathBuf>,
    pub steam_library_path: Option<PathBuf>,
}

impl SteamConfig {
    pub fn from_settings(settings: &SettingsStore) -> Self {
        let config = Self {
            steam_path: settings.steam_path.clone(),
            steam_library_path: settings.steam_library_path.clone(),
        };
        log::debug!(
            "SteamConfig from settings: steam_path={:?}, steam_library_path={:?}",
            config.steam_path.as_ref().map(|p| p.display().to_string()),
            config
                .steam_library_path
                .as_ref()
                .map(|p| p.display().to_string())
        );
        config
    }

    pub fn from_app_handle(app_handle: &tauri::AppHandle) -> Result<Self, AppError> {
        let store = SettingsStore::get_store(app_handle)?;
        let settings = SettingsStore::read(&store)?;
        Ok(Self::from_settings(&settings))
    }

    /// User-configured Steam installation path, or the auto-detected default.
    pub fn get_steam_path(&self) -> Option<PathBuf> {
        if let Some(path) = &self.steam_path {
            log::trace!("Using configured steam_path: {}", path.display());
            return Some(path.clone());
        }

        STEAMDIR_INSTANCE
            .as_ref()
            .map(|steam_dir| steam_dir.path().to_path_buf())
    }

    /// SteamDir from user installation path, or the auto-detected default instance.
    pub fn get_steam_dir(&self) -> Option<SteamDir> {
        if let Some(path) = &self.steam_path
            && let Ok(steam_dir) = SteamDir::from_dir(path)
        {
            log::debug!("SteamDir from configured path: {}", path.display());
            return Some(steam_dir);
        }

        STEAMDIR_INSTANCE.clone()
    }

    /// The Steam library (the folder holding `steamapps`) that has the game installed,
    /// which can be a secondary library rather than the main Steam folder.
    pub fn find_game_library(&self, game_id: SupportedGames) -> Option<PathBuf> {
        let steam_dir = self.get_steam_dir()?;
        match steam_dir.find_app(game_id.into()) {
            Ok(Some((_, library))) => Some(library.path().to_path_buf()),
            Ok(None) => None,
            Err(e) => {
                log::warn!(
                    "Failed to look up the Steam library for {}: {:?}",
                    game_id,
                    e
                );
                None
            }
        }
    }

    /// Library to look for the game's workshop content and Proton prefix in: the
    /// user-configured library, then the library the game is installed in, then the
    /// Steam installation path.
    pub fn get_game_library_path(&self, game_id: SupportedGames) -> Option<PathBuf> {
        if let Some(path) = &self.steam_library_path {
            log::trace!("Using configured steam_library_path: {}", path.display());
            return Some(path.clone());
        }

        self.find_game_library(game_id)
            .or_else(|| self.get_steam_path())
    }

    /// Whether `game_path` is a Steam install (`.../steamapps/common/<game>`), in any library.
    pub fn is_steam_install(game_path: &std::path::Path) -> bool {
        let names: Vec<String> = game_path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
            .collect();
        names
            .windows(2)
            .any(|pair| pair[0] == "steamapps" && pair[1] == "common")
    }

    pub fn retrieve_steam_workshop_path(&self, game_id: SupportedGames) -> Option<PathBuf> {
        let game_id_str: String = game_id.into();
        log::info!("Resolving workshop path for game {}", game_id_str);

        if let Some(library_path) = self.get_game_library_path(game_id) {
            let path = resolve_existing_path!(
                &library_path,
                "steamapps",
                "workshop",
                "content",
                &game_id_str,
            );
            match &path {
                Some(p) => log::info!("Workshop path: {}", p.display()),
                None => log::warn!(
                    "Workshop path not found under library {}",
                    library_path.display()
                ),
            }
            return path;
        }

        log::warn!(
            "Workshop path unavailable for game {}: no Steam library path",
            game_id_str
        );
        None
    }

    /// Ensure the Steam client is running, starting it if necessary. This is a
    /// prerequisite for any steamworks call. A no-op when Steam is already up.
    pub fn run_steam(&self) -> Result<(), AppError> {
        if crate::launchers::process_running("steam") {
            log::trace!("Steam already running");
            return Ok(());
        }

        log::info!("Steam not running, launching Steam");
        self.spawn_steam()
    }

    #[cfg(target_os = "windows")]
    fn spawn_steam(&self) -> Result<(), AppError> {
        use std::os::windows::process::CommandExt;

        const DETACHED_PROCESS: u32 = 0x00000008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x00000200;

        let steam_path = self
            .get_steam_path()
            .ok_or_else(|| AppError::not_found("Cannot launch Steam: Steam isn't installed"))?;

        let steam_exe = resolve_existing_path!(&steam_path, "steam.exe").ok_or_else(|| {
            AppError::not_found(format!(
                "Cannot launch Steam: steam.exe not found under {}",
                steam_path.display()
            ))
        })?;

        log::info!("Steam executable: {}", steam_exe.display());

        std::process::Command::new(&steam_exe)
            .creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP)
            .spawn()
            .map_err(|e| AppError::internal(format!("Failed to launch Steam: {e}")))?;

        Ok(())
    }

    #[cfg(target_os = "linux")]
    fn spawn_steam(&self) -> Result<(), AppError> {
        std::process::Command::new("steam")
            .spawn()
            .map_err(|e| AppError::internal(format!("Failed to launch Steam: {e}")))?;

        // Steam is eepy on a cold start; give it a moment before callers query it.
        std::thread::sleep(std::time::Duration::from_secs(10));

        Ok(())
    }

    #[cfg(target_os = "macos")]
    fn spawn_steam(&self) -> Result<(), AppError> {
        // `-g` keeps Steam in the background; the game window is what the user wants to see.
        std::process::Command::new("open")
            .args(["-g", "-a", "Steam"])
            .spawn()
            .map_err(|e| AppError::internal(format!("Failed to launch Steam: {e}")))?;

        std::thread::sleep(std::time::Duration::from_secs(10));

        Ok(())
    }

    pub fn retrieve_wine_pfx_path(&self, game_id: SupportedGames) -> Option<PathBuf> {
        let game_id_str: String = game_id.into();
        log::info!("Resolving wine prefix path for game {}", game_id_str);

        if let Some(library_path) = self.get_game_library_path(game_id) {
            let path =
                resolve_existing_path!(&library_path, "steamapps", "compatdata", &game_id_str);
            match &path {
                Some(p) => log::info!("Wine prefix path: {}", p.display()),
                None => log::warn!(
                    "Wine prefix not found under library {}",
                    library_path.display()
                ),
            }
            return path;
        }

        log::warn!(
            "Wine prefix unavailable for game {}: no Steam library path",
            game_id_str
        );
        None
    }
}

/// Fill in missing custom names for Steam Workshop mods by querying their real
/// titles from Steam. Only mods that don't already have a custom name are
/// touched, so manual renames are never overwritten.
///
/// This is best-effort and cosmetic: any failure (no workshop path, Steam can't
/// be started, query fails) is logged and ignored — mods still load with their
/// pack-name fallback.
///
/// Blocking (it may start Steam and wait for it): run it on a blocking thread.
pub fn enrich_missing_workshop_names(app_handle: &tauri::AppHandle, game_id: SupportedGames) {
    let steam_config = match SteamConfig::from_app_handle(app_handle) {
        Ok(config) => config,
        Err(e) => {
            log::warn!("Skipping workshop name enrichment: {:?}", e);
            return;
        }
    };

    let Some(workshop_path) = steam_config.retrieve_steam_workshop_path(game_id) else {
        log::debug!("No workshop path; skipping workshop name enrichment");
        return;
    };

    let gid = game_id.to_string();
    let named: QueryResult<HashSet<String>> = mods::table
        .filter(mods::game_id.eq(&gid))
        .filter(mods::custom_name.is_not_null())
        .select(mods::name)
        .load(&mut *app_handle.state::<Db>().conn())
        .map(|names| names.into_iter().collect());
    let existing = match named {
        Ok(names) => names,
        Err(e) => {
            log::warn!("Could not read custom names, skipping enrichment: {:?}", e);
            return;
        }
    };

    // Cheap scan: pack_name -> workshop_id for mods lacking a name.
    let pending: Vec<(String, u64)> = ModPack::scan_workshop_ids(&workshop_path)
        .into_iter()
        .filter(|(name, _)| !existing.contains(name))
        .collect();

    if pending.is_empty() {
        return;
    }

    log::info!(
        "{} workshop mod(s) missing names; fetching from Steam",
        pending.len()
    );

    if let Err(e) = steam_config.run_steam() {
        log::warn!("Could not start Steam, skipping name fetch: {:?}", e);
        return;
    }

    let ids: Vec<u64> = pending.iter().map(|(_, id)| *id).collect();
    let titles = crate::utils::steam_client::fetch_workshop_titles(game_id, ids);

    // Map fetched titles back to pack names.
    let resolved: Vec<(String, String)> = pending
        .into_iter()
        .filter_map(|(name, id)| titles.get(&id).map(|title| (name, title.clone())))
        .collect();

    if resolved.is_empty() {
        return;
    }

    let persisted = add_missing_custom_names(&mut app_handle.state::<Db>().conn(), &gid, resolved);

    match persisted {
        // Names changed; ask the frontend to reload so they appear without the user
        // having to refresh manually. A re-fetch finds nothing pending, so this
        // settles after a single extra cycle.
        Ok(_) => {
            if let Err(e) = app_handle.emit(crate::events::AppEvent::RefreshGame.into(), ()) {
                log::warn!("Failed to emit refresh_game after enrichment: {:?}", e);
            }
        }
        Err(e) => log::warn!("Failed to persist fetched workshop names: {:?}", e),
    }
}

fn add_missing_custom_names(
    conn: &mut SqliteConnection,
    game_id: &str,
    names: Vec<(String, String)>,
) -> QueryResult<()> {
    conn.immediate_transaction(|conn| {
        let packs: Vec<String> = names.iter().map(|(name, _)| name.clone()).collect();
        let ids = mod_ids(conn, game_id, &packs)?;
        for (name, title) in names {
            diesel::update(mods::table.find(ids[&name]))
                .filter(mods::custom_name.is_null())
                .set(mods::custom_name.eq(title))
                .execute(conn)?;
        }
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::SteamConfig;
    use std::path::Path;

    #[test]
    fn steam_install_in_any_library() {
        assert!(SteamConfig::is_steam_install(Path::new(
            "/home/u/.local/share/Steam/steamapps/common/Total War WARHAMMER III"
        )));
        assert!(SteamConfig::is_steam_install(Path::new(
            "/mnt/games/SteamLibrary/steamapps/common/Total War WARHAMMER III"
        )));
        assert!(SteamConfig::is_steam_install(Path::new(
            "/mnt/games/SteamLibrary/SteamApps/Common/Total War WARHAMMER III"
        )));
        assert!(!SteamConfig::is_steam_install(Path::new(
            "/home/u/Games/Steam/Total War WARHAMMER III"
        )));
    }
}
