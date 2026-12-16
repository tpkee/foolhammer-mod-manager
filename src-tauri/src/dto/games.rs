use std::{collections::HashMap, path::PathBuf};

use crate::{
    db::{self, models::GameRows},
    dto::{groups::GroupResponseDto, profiles::ProfileSummaryDto},
    mods::installed::Packs,
    supported_games::SupportedGames,
    utils::AppError,
};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GameRequestDto {
    pub saves_path: Option<PathBuf>,
    pub mods_path: PathBuf,
    pub game_path: PathBuf,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GameResponseDto {
    pub profiles: Vec<ProfileSummaryDto>,
    pub groups: Vec<GroupResponseDto>,
    /// Pack name -> custom name, for every mod of the game that has one, so mods that
    /// aren't installed keep their name too.
    pub custom_names: HashMap<String, String>,
    pub default_profile: Option<uuid::Uuid>,
    pub game_id: SupportedGames,
    pub game_path: PathBuf,
    pub saves_path: Option<PathBuf>,
    pub mods_path: PathBuf,
    pub workshop_path: Option<PathBuf>,
}

impl GameResponseDto {
    pub fn new(
        rows: GameRows,
        workshop_path: Option<PathBuf>,
        packs: &Packs,
    ) -> Result<Self, AppError> {
        let game_id = SupportedGames::try_from(rows.game.id.clone())
            .map_err(|e| AppError::internal(format!("Bad game id in the database: {e}")))?;

        let mut members: HashMap<&str, Vec<&str>> = HashMap::new();
        for (group_id, name) in &rows.members {
            members.entry(group_id.as_str()).or_default().push(name);
        }
        let mut links: HashMap<&str, Vec<&str>> = HashMap::new();
        for (profile_id, group_id) in &rows.links {
            links.entry(profile_id.as_str()).or_default().push(group_id);
        }
        let mut own: HashMap<&str, Vec<(&str, bool)>> = HashMap::new();
        for (profile_id, name, enabled) in &rows.mod_rows {
            own.entry(profile_id.as_str())
                .or_default()
                .push((name, *enabled));
        }

        let profiles = rows
            .profiles
            .iter()
            .map(|p| {
                ProfileSummaryDto::new(
                    p,
                    links.get(p.id.as_str()).map_or(&[], Vec::as_slice),
                    own.get(p.id.as_str()).map_or(&[], Vec::as_slice),
                    &members,
                    packs,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let groups = rows
            .groups
            .iter()
            .map(|g| {
                Ok(GroupResponseDto {
                    id: db::parse_uuid(&g.id)?,
                    name: g.name.clone(),
                    mods: members.get(g.id.as_str()).map_or_else(Vec::new, |names| {
                        names.iter().map(|name| (*name).to_owned()).collect()
                    }),
                })
            })
            .collect::<Result<Vec<_>, AppError>>()?;
        // No stored default: the first profile stands in.
        let default_profile = match rows.profiles.iter().find(|p| p.is_default) {
            Some(p) => Some(db::parse_uuid(&p.id)?),
            None => profiles.first().map(|p| p.id),
        };

        Ok(Self {
            profiles,
            groups,
            custom_names: rows.custom_names,
            default_profile,
            game_id,
            game_path: PathBuf::from(rows.game.game_path),
            saves_path: rows.game.saves_path.map(PathBuf::from),
            mods_path: PathBuf::from(rows.game.mods_path),
            workshop_path,
        })
    }
}
