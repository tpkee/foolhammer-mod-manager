use crate::{
    defaults::games::DefaultGameInfo,
    dto::{groups::GroupRequestDto, mods::ModRequestDto, profiles::ProfileRequestDto},
    mods::pack,
    resolve_existing_path,
    stores::StoreDocument,
    supported_games::SupportedGames,
    utils::{self, AppError, path::retrieve_saves_absolute_path, steam::SteamConfig},
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};
use tauri::{Wry, async_runtime::Mutex};
use tauri_plugin_store::StoreExt;

impl StoreDocument for GameStore {}

pub(crate) trait Store<T: 'static>: 'static {
    fn id(item: &T) -> uuid::Uuid;
    fn collection_mut(game: &mut GameStore) -> &mut Vec<T>;

    async fn get_all<F, R>(
        app_handle: &tauri::AppHandle,
        game_id: SupportedGames,
        f: F,
    ) -> Result<R, AppError>
    where
        F: FnOnce(&mut Vec<T>) -> Result<R, AppError> + Send + 'static,
        R: Send + 'static,
    {
        GameStore::get(app_handle, game_id, move |game| {
            f(Self::collection_mut(game))
        })
        .await
    }

    async fn get<F, R>(
        app_handle: &tauri::AppHandle,
        game_id: SupportedGames,
        lookup_id: uuid::Uuid,
        f: F,
    ) -> Result<R, AppError>
    where
        F: FnOnce(&mut T) -> Result<R, AppError> + Send + 'static,
        R: Send + 'static,
    {
        Self::get_all(app_handle, game_id, move |items| {
            let item = items
                .iter_mut()
                .find(|item| Self::id(item) == lookup_id)
                .ok_or_else(|| AppError::not_found(format!("No item with id {lookup_id}")))?;
            f(item)
        })
        .await
    }
}

/// One lock per game, held for the whole read-modify-write of its store so concurrent
/// commands (and background tasks) can't overwrite each other's changes.
fn game_lock(game_id: SupportedGames) -> Arc<Mutex<()>> {
    static LOCKS: LazyLock<std::sync::Mutex<HashMap<u32, Arc<Mutex<()>>>>> =
        LazyLock::new(Default::default);

    LOCKS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .entry(game_id.into())
        .or_default()
        .clone()
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct GameStore {
    pub game_id: SupportedGames,
    pub game_path: PathBuf,
    pub saves_path: Option<PathBuf>,
    pub mods_path: PathBuf,
    pub profiles: Vec<Profile>,
    pub groups: Vec<Group>,
    pub default_profile: Option<uuid::Uuid>,
    pub mod_custom_names: HashMap<String, String>, // pack name -> custom name, shared across all profiles of this game
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: uuid::Uuid,
    pub name: String,
    pub mods: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    pub id: uuid::Uuid,
    pub name: String,
    pub mods: Vec<ProfileModInfo>,
    pub manual_mode: bool,
    pub groups: Vec<uuid::Uuid>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileModInfo {
    pub name: String,
    pub enabled: bool,
    pub groups: Option<Vec<uuid::Uuid>>, // if a mod belongs to a group we need to keep a reference in the profile itself
    pub order: u32,                      // TODO: this should be an option
}

impl From<ModRequestDto> for ProfileModInfo {
    fn from(dto: ModRequestDto) -> Self {
        Self {
            name: dto.name,
            enabled: dto.enabled,
            groups: dto.groups,
            order: dto.order.unwrap_or(0),
        }
    }
}

impl From<ProfileRequestDto> for Profile {
    fn from(dto: ProfileRequestDto) -> Self {
        Self {
            id: dto.id.unwrap_or_else(uuid::Uuid::new_v4),
            name: dto.name,
            mods: dto
                .mods
                .into_iter()
                .map(|m| ProfileModInfo {
                    name: m.name,
                    enabled: m.enabled,
                    groups: m.groups,
                    order: m.order.unwrap_or(0),
                })
                .collect(),
            manual_mode: dto.manual_mode.unwrap_or(false),
            groups: dto.groups,
        }
    }
}

impl From<GroupRequestDto> for Group {
    fn from(dto: GroupRequestDto) -> Self {
        Self {
            id: dto.id.unwrap_or_else(uuid::Uuid::new_v4),
            name: dto.name,
            mods: dto.mods,
        }
    }
}

impl Store<Group> for Group {
    fn id(item: &Group) -> uuid::Uuid {
        item.id
    }

    fn collection_mut(game: &mut GameStore) -> &mut Vec<Group> {
        &mut game.groups
    }
}

impl Store<Profile> for Profile {
    fn id(item: &Profile) -> uuid::Uuid {
        item.id
    }

    fn collection_mut(game: &mut GameStore) -> &mut Vec<Profile> {
        &mut game.profiles
    }
}

impl GameStore {
    pub fn get_store(
        app_handle: &tauri::AppHandle,
        game_id: SupportedGames,
    ) -> Result<Arc<tauri_plugin_store::Store<Wry>>, AppError> {
        let game_conf_path =
            utils::path::generate_store_path(app_handle, &format!("{}.json", game_id));

        // Already loaded this session: the plugin keeps it in memory.
        if let Some(store) = app_handle.get_store(&game_conf_path) {
            return Ok(store);
        }

        // Defaults only fill keys the file doesn't have, so the full default game (Steam
        // lookup, mod scan, pack parsing) is only worth building when there's no usable file.
        let defaults = if Self::is_complete_store_file(&game_conf_path) {
            Self::blank(game_id)
        } else {
            log::info!("No usable store for game {}, detecting defaults", game_id);
            let steam_config = SteamConfig::from_app_handle(app_handle)?;
            Self::new_game(game_id, &steam_config).unwrap_or_else(|| Self::blank(game_id))
        };
        let defaults = defaults
            .to_map()
            .map_err(|e| AppError::internal(format!("Failed to serialize game defaults: {e}")))?;

        log::debug!(
            "Game store path for {}: {}",
            game_id,
            game_conf_path.display()
        );

        tauri_plugin_store::StoreBuilder::new(app_handle, game_conf_path)
            .defaults(defaults)
            .build()
            .map_err(|e| {
                AppError::internal(format!("Failed to open the store for game {game_id}: {e}"))
            })
    }

    /// Whether the store file exists and has every field, so defaults would never show.
    fn is_complete_store_file(path: &Path) -> bool {
        std::fs::read(path)
            .ok()
            .is_some_and(|bytes| serde_json::from_slice::<GameStore>(&bytes).is_ok())
    }

    fn blank(game_id: SupportedGames) -> Self {
        Self {
            game_id,
            game_path: PathBuf::new(),
            saves_path: None,
            mods_path: PathBuf::new(),
            profiles: vec![],
            groups: vec![],
            default_profile: None,
            mod_custom_names: HashMap::new(),
        }
    }

    fn new_game(game_id: SupportedGames, steam_config: &SteamConfig) -> Option<Self> {
        let default_game = DefaultGameInfo::find_by_id(game_id)?;

        let game_path = default_game.get_game_path(steam_config).unwrap_or_default();
        log::info!("new_game({}): game_path={}", game_id, game_path.display());

        let saves_path = retrieve_saves_absolute_path(
            default_game.game_id,
            default_game.saves_path,
            steam_config,
            &game_path,
        );
        log::info!("new_game({}): saves_path={:?}", game_id, saves_path);

        let mods_path =
            resolve_existing_path!(&game_path, default_game.platform_mods_path(&game_path))
                .unwrap_or_default();
        log::info!("new_game({}): mods_path={}", game_id, mods_path.display());

        let default_profile =
            Self::build_default_profile(default_game, &mods_path, game_id, steam_config);

        Some(Self {
            game_id: default_game.game_id,
            game_path,
            saves_path,
            mods_path,
            default_profile: Some(default_profile.id),
            profiles: vec![default_profile],
            groups: vec![],
            mod_custom_names: HashMap::new(),
        })
    }

    fn build_default_profile(
        default_game: &DefaultGameInfo,
        mods_path: &PathBuf,
        game_id: SupportedGames,
        steam_config: &SteamConfig,
    ) -> Profile {
        let workshop_path = steam_config.retrieve_steam_workshop_path(default_game.game_id);
        let mods: Vec<ModRequestDto> =
            pack::ModPack::retrieve_mods(game_id, mods_path, &workshop_path)
                .iter()
                .map(|mod_pack| ModRequestDto {
                    order: None,
                    enabled: false,
                    groups: None,
                    name: mod_pack.name.clone(),
                })
                .collect();

        Profile::from(ProfileRequestDto {
            id: None,
            game_id: default_game.game_id,
            name: String::from("Default"),
            default: Some(true),
            manual_mode: Some(false),
            groups: vec![],
            mods,
        })
    }

    /// Read, modify and save the game's store. Holds the game's lock throughout and runs
    /// the work on a blocking thread.
    pub async fn get<F, R>(
        app_handle: &tauri::AppHandle,
        game_id: SupportedGames,
        f: F,
    ) -> Result<R, AppError>
    where
        F: FnOnce(&mut GameStore) -> Result<R, AppError> + Send + 'static,
        R: Send + 'static,
    {
        let lock = game_lock(game_id);
        let _guard = lock.lock().await;

        let app_handle = app_handle.clone();
        tauri::async_runtime::spawn_blocking(move || Self::modify(&app_handle, game_id, f))
            .await
            .map_err(|e| AppError::internal(format!("Game store task failed: {e}")))?
    }

    /// [`GameStore::get`] for code that already runs on a blocking thread.
    pub fn get_blocking<F, R>(
        app_handle: &tauri::AppHandle,
        game_id: SupportedGames,
        f: F,
    ) -> Result<R, AppError>
    where
        F: FnOnce(&mut GameStore) -> Result<R, AppError>,
    {
        let lock = game_lock(game_id);
        let _guard = lock.blocking_lock();
        Self::modify(app_handle, game_id, f)
    }

    fn modify<F, R>(
        app_handle: &tauri::AppHandle,
        game_id: SupportedGames,
        f: F,
    ) -> Result<R, AppError>
    where
        F: FnOnce(&mut GameStore) -> Result<R, AppError>,
    {
        let store = GameStore::get_store(app_handle, game_id)?;
        let before: serde_json::Map<String, Value> = store.entries().into_iter().collect();
        let mut game = GameStore::from_map(&before)?;

        let result = f(&mut game)?;

        if !game.write_changes(&store, &before)? {
            return Ok(result);
        }

        store.save().map_err(|e| {
            AppError::internal(format!("Failed to save game store for {game_id}: {e}"))
        })?;

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_complete_store_file_skips_detection() {
        let dir = std::env::temp_dir().join(format!("game-store-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("1142710.json");

        assert!(!GameStore::is_complete_store_file(&path), "missing file");

        let game = GameStore::blank(SupportedGames::Warhammer3);
        std::fs::write(&path, serde_json::to_vec(&game).unwrap()).unwrap();
        assert!(GameStore::is_complete_store_file(&path), "complete file");

        let mut partial = serde_json::to_value(&game).unwrap();
        partial.as_object_mut().unwrap().remove("profiles");
        std::fs::write(&path, serde_json::to_vec(&partial).unwrap()).unwrap();
        assert!(!GameStore::is_complete_store_file(&path), "missing a field");

        std::fs::write(&path, b"{ not json").unwrap();
        assert!(!GameStore::is_complete_store_file(&path), "corrupt file");

        std::fs::remove_dir_all(&dir).unwrap();
    }
}
