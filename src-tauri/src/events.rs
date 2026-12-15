pub enum AppEvent {
    UpdateUserSettings,
    GameChanged,
    GameStatus,
}

impl From<AppEvent> for &'static str {
    fn from(event: AppEvent) -> Self {
        match event {
            AppEvent::UpdateUserSettings => "update_user_settings",
            AppEvent::GameChanged => "game_changed",
            AppEvent::GameStatus => "game_status",
        }
    }
}

#[derive(Debug, Clone, Copy, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameChanged {
    pub game_id: crate::supported_games::SupportedGames,
    pub packs: bool,
    pub saves: bool,
}
