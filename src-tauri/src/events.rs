//! Events the backend sends to the frontend. Each one is typed through `tauri_specta`, so
//! the frontend bindings know its name and payload.

use crate::supported_games::SupportedGames;

/// The user settings changed: the frontend reloads them.
#[derive(
    Debug, Clone, Copy, serde::Serialize, serde::Deserialize, specta::Type, tauri_specta::Event,
)]
#[tauri_specta(event_name = "update_user_settings")]
pub struct UpdateUserSettings;

/// Files of a game changed on disk (or were looked up): the frontend reloads what the
/// flags say.
#[derive(
    Debug, Clone, Copy, serde::Serialize, serde::Deserialize, specta::Type, tauri_specta::Event,
)]
#[serde(rename_all = "camelCase")]
#[tauri_specta(event_name = "game_changed")]
pub struct GameChanged {
    pub game_id: SupportedGames,
    pub packs: bool,
    pub saves: bool,
}
