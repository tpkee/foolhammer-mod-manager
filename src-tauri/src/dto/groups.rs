use crate::{db::models::ModName, supported_games::SupportedGames};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupResponseDto {
    pub id: uuid::Uuid,
    pub name: String,
    pub mods: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupRequestDto {
    pub id: Option<uuid::Uuid>,
    pub name: String,
    pub mods: Vec<String>,
    pub game_id: SupportedGames,
}

impl GroupResponseDto {
    pub fn new(id: uuid::Uuid, name: String, members: &[&ModName]) -> Self {
        Self {
            id,
            name,
            mods: members.iter().map(|m| m.name.clone()).collect(),
        }
    }
}
