use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

use crate::{
    db::{
        self,
        models::{GameRows, ModName, ProfileModRow},
    },
    dto::{
        groups::GroupResponseDto, packs::PackResponseDto, profiles::ProfileResponseDto,
        saves::SaveResponseDto,
    },
    mods::pack,
    resolve_existing_path,
    supported_games::SupportedGames,
    utils::{ErrorCode, steam::SteamConfig},
};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameRequestDto {
    pub saves_path: Option<PathBuf>,
    pub mods_path: PathBuf,
    pub game_path: PathBuf,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameResponseDto {
    pub mods: Vec<PackResponseDto>, // populated at runtime
    pub profiles: Vec<ProfileResponseDto>,
    pub groups: Vec<GroupResponseDto>,
    pub saves: Vec<SaveResponseDto>,
    pub default_profile: Option<uuid::Uuid>,
    pub game_id: SupportedGames,
    pub game_path: PathBuf,
    pub saves_path: Option<PathBuf>,
    pub mods_path: PathBuf,
    pub workshop_path: Option<PathBuf>,
}

impl GameResponseDto {
    pub fn new(rows: GameRows, steam_config: &SteamConfig) -> Result<Self, ErrorCode> {
        let game_id = SupportedGames::try_from(rows.game.id.clone()).map_err(|e| {
            log::error!("{e}");
            ErrorCode::InternalError
        })?;
        let game_path = PathBuf::from(rows.game.game_path);
        let saves_path = rows.game.saves_path.map(PathBuf::from);
        let mods_path = PathBuf::from(rows.game.mods_path);
        let workshop_path = steam_config.retrieve_steam_workshop_path(game_id);

        let packs = match resolve_existing_path!(&mods_path) {
            Some(path) => {
                let packs = pack::ModPack::retrieve_mods(game_id, &path, &workshop_path);
                log::info!("Loaded {} mod(s) for game {:?}", packs.len(), game_id);
                packs
            }
            None => {
                log::warn!(
                    "Mods path not resolved for game {:?}: {}",
                    game_id,
                    mods_path.display()
                );
                vec![]
            }
        };

        let mut members: HashMap<&str, Vec<&ModName>> = HashMap::new();
        for (group_id, pack) in &rows.members {
            members.entry(group_id.as_str()).or_default().push(pack);
        }
        let mut mod_rows: HashMap<&str, Vec<&ProfileModRow>> = HashMap::new();
        for row in &rows.mod_rows {
            mod_rows
                .entry(row.profile_id.as_str())
                .or_default()
                .push(row);
        }
        let mut links: HashMap<&str, Vec<&str>> = HashMap::new();
        for (profile_id, group_id) in &rows.links {
            links.entry(profile_id.as_str()).or_default().push(group_id);
        }

        let profiles = rows
            .profiles
            .iter()
            .map(|p| {
                ProfileResponseDto::new(
                    p,
                    mod_rows.get(p.id.as_str()).map_or(&[], Vec::as_slice),
                    links.get(p.id.as_str()).map_or(&[], Vec::as_slice),
                    &members,
                    &packs,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let groups = rows
            .groups
            .iter()
            .map(|g| {
                Ok(GroupResponseDto::new(
                    db::parse_uuid(&g.id)?,
                    g.name.clone(),
                    members.get(g.id.as_str()).map_or(&[], Vec::as_slice),
                ))
            })
            .collect::<Result<Vec<_>, ErrorCode>>()?;
        let default_profile = match rows.profiles.iter().find(|p| p.is_default) {
            Some(p) => Some(db::parse_uuid(&p.id)?),
            None => profiles.first().map(|p| p.id),
        };

        let saves = match &saves_path {
            Some(path) => Self::get_saves(path),
            None => {
                log::debug!("No saves_path configured for game {:?}", game_id);
                vec![]
            }
        };

        Ok(Self {
            mods: Self::mods_to_dto(&packs, &rows.custom_names),
            profiles,
            groups,
            saves,
            default_profile,
            game_id,
            game_path,
            saves_path,
            mods_path,
            workshop_path,
        })
    }

    fn get_saves(folder_path: &Path) -> Vec<SaveResponseDto> {
        let Ok(paths) = std::fs::read_dir(folder_path) else {
            log::warn!("Failed to read saves directory: {}", folder_path.display());
            return vec![];
        };

        let saves: Vec<SaveResponseDto> = paths
            .filter_map(|entry| entry.ok())
            .filter_map(|entry| SaveResponseDto::new(entry.path()))
            .collect();
        log::debug!("Found {} save(s) in {}", saves.len(), folder_path.display());
        saves
    }

    fn mods_to_dto(
        mods: &[pack::ModPack],
        custom_names: &HashMap<String, String>,
    ) -> Vec<PackResponseDto> {
        mods.iter()
            .map(|pack| {
                let pack = pack.clone();
                PackResponseDto {
                    custom_name: custom_names.get(&pack.name).cloned(),
                    name: pack.name,
                    path: pack.path,
                    image: pack.image,
                    last_updated: pack.last_updated,
                    from_steam_workshop: pack.from_steam_workshop,
                }
            })
            .collect()
    }
}
