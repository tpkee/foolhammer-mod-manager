use crate::{
    defaults::{self},
    stores::StoreDocument,
    supported_games::SupportedGames,
    utils::{self, AppError},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{path::PathBuf, sync::Arc};
use tauri::Wry;

#[derive(Debug)]
pub enum SettingsKey {
    DefaultGame,
    SteamPath,
    SteamLibraryPath,
    InvertModNames,
    SetupCompleted,
    SetupStep,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SettingsStore {
    pub default_game: SupportedGames,
    pub steam_path: Option<PathBuf>,
    pub steam_library_path: Option<PathBuf>,
    pub invert_mod_names: bool,
    #[serde(default)]
    pub setup_completed: bool,
    #[serde(default)]
    pub setup_step: u8,
}

impl From<SettingsKey> for String {
    fn from(val: SettingsKey) -> Self {
        match val {
            SettingsKey::DefaultGame => "default_game".to_string(),
            SettingsKey::SteamPath => "steam_path".to_string(),
            SettingsKey::SteamLibraryPath => "steam_library_path".to_string(),
            SettingsKey::InvertModNames => "invert_mod_names".to_string(),
            SettingsKey::SetupCompleted => "setup_completed".to_string(),
            SettingsKey::SetupStep => "setup_step".to_string(),
        }
    }
}

impl Default for SettingsStore {
    fn default() -> Self {
        Self {
            default_game: defaults::games::DEFAULT_GAME_ID,
            steam_path: None,
            steam_library_path: None,
            invert_mod_names: false,
            setup_completed: false,
            setup_step: 0,
        }
    }
}

impl SettingsStore {
    pub fn get_store(
        app_handle: &tauri::AppHandle,
    ) -> Result<Arc<tauri_plugin_store::Store<Wry>>, AppError> {
        let defaults = Self::default().to_map().map_err(|e| {
            AppError::internal(format!("Failed to serialize default settings: {e}"))
        })?;

        let path = utils::path::generate_store_path(app_handle, "settings.json");

        let store = tauri_plugin_store::StoreBuilder::new(app_handle, path)
            .defaults(defaults)
            .auto_save(std::time::Duration::from_millis(500))
            .build()
            .map_err(|e| AppError::internal(format!("Failed to open the settings store: {e}")))?;

        Ok(store)
    }

    pub fn migrate_setup_completed(app_handle: &tauri::AppHandle) -> Result<(), AppError> {
        let settings_path = utils::path::generate_store_path(app_handle, "settings.json");
        let key: String = SettingsKey::SetupCompleted.into();

        let already_set = std::fs::read_to_string(&settings_path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .is_some_and(|json| json.get(&key).is_some());
        if already_set {
            return Ok(());
        }

        let has_existing_data = settings_path
            .parent()
            .and_then(|dir| std::fs::read_dir(dir).ok())
            .is_some_and(|entries| {
                entries
                    .flatten()
                    .any(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
            });
        if has_existing_data {
            log::info!("Existing user data found, marking first-run setup as completed");
        } else {
            log::info!("First run, starting the setup");
        }
        let store = Self::get_store(app_handle)?;
        store.set(key, serde_json::json!(has_existing_data));
        store
            .save()
            .map_err(|e| AppError::internal(format!("Failed to save settings: {e}")))
    }
}

impl super::StoreDocument for SettingsStore {}
