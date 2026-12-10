use std::path::PathBuf;

use crate::{
    defaults::system::STEAMDIR_INSTANCE, stores::settings::SettingsStore,
    supported_games::SupportedGames, utils::steam::SteamConfig,
};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UserSettingsResponseDto {
    pub default_game: Option<SupportedGames>,
    pub steam_path: Option<PathBuf>,
    pub steam_library_path: Option<PathBuf>,
    /// Auto-detected paths, used when the user hasn't set an override.
    pub detected_steam_path: Option<PathBuf>,
    pub detected_steam_library_path: Option<PathBuf>,
    pub invert_mod_names: bool,
    pub setup_completed: bool,
    pub setup_step: u8,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateUserSettingsDto {
    pub steam_path: Option<PathBuf>,
    pub steam_library_path: Option<PathBuf>,
}

impl From<&SettingsStore> for UserSettingsResponseDto {
    fn from(settings: &SettingsStore) -> Self {
        let detected_steam_path = STEAMDIR_INSTANCE
            .as_ref()
            .map(|steam_dir| steam_dir.path().to_path_buf());
        // The library that actually holds the default game, which can be a secondary
        // library rather than the Steam folder itself. Ignores the user's overrides.
        let detected_steam_library_path = SteamConfig::default()
            .find_game_library(settings.default_game)
            .or_else(|| detected_steam_path.clone());
        Self {
            default_game: Some(settings.default_game),
            steam_path: settings.steam_path.clone(),
            steam_library_path: settings.steam_library_path.clone(),
            detected_steam_path,
            detected_steam_library_path,
            invert_mod_names: settings.invert_mod_names,
            setup_completed: settings.setup_completed,
            setup_step: settings.setup_step,
        }
    }
}
