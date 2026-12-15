use super::{
    import,
    mods::{ModState, upsert_profile_mods},
};
use crate::{
    db::{Db, models, path_text, schema},
    defaults::games::DefaultGameInfo,
    mods::installed::InstalledPacks,
    mods::pack,
    resolve_existing_path,
    supported_games::SupportedGames,
    utils::{
        AppError,
        path::{generate_store_path, retrieve_saves_absolute_path},
        steam::SteamConfig,
    },
};
use diesel::prelude::*;
use std::path::PathBuf;
use tauri::Manager;

/// A game's detected paths and installed packs, found without touching the database.
struct Detected {
    game: models::Game,
    /// `None` for a game without defaults: it gets no Default profile.
    packs: Option<Vec<String>>,
}

fn detect_game(
    app_handle: &tauri::AppHandle,
    game_id: SupportedGames,
) -> Result<Detected, AppError> {
    let gid = game_id.to_string();
    let Some(default_game) = DefaultGameInfo::find_by_id(game_id) else {
        return Ok(Detected {
            game: models::Game {
                id: gid,
                game_path: String::new(),
                saves_path: None,
                mods_path: String::new(),
            },
            packs: None,
        });
    };
    let steam_config = SteamConfig::from_app_handle(app_handle)?;

    let game_path = default_game
        .get_game_path(&steam_config)
        .unwrap_or_default();
    log::info!("detect_game({game_id}): game_path={}", game_path.display());

    let saves_path = retrieve_saves_absolute_path(
        default_game.game_id,
        default_game.saves_path,
        &steam_config,
        &game_path,
    );
    log::info!("detect_game({game_id}): saves_path={saves_path:?}");

    let mods_path: PathBuf =
        resolve_existing_path!(&game_path, default_game.platform_mods_path(&game_path))
            .unwrap_or_default();
    log::info!("detect_game({game_id}): mods_path={}", mods_path.display());

    let workshop_path = steam_config.retrieve_steam_workshop_path(game_id);
    let packs = pack::ModPack::retrieve_mods(game_id, &mods_path, &workshop_path)
        .into_iter()
        .map(|pack| pack.name)
        .collect();

    Ok(Detected {
        game: models::Game {
            id: gid,
            game_path: path_text(&game_path)?,
            saves_path: saves_path.as_deref().map(path_text).transpose()?,
            mods_path: path_text(&mods_path)?,
        },
        packs: Some(packs),
    })
}

fn insert_detected(conn: &mut SqliteConnection, detected: Detected) -> Result<(), AppError> {
    let gid = detected.game.id.clone();
    diesel::insert_into(schema::games::table)
        .values(detected.game)
        .execute(conn)?;
    let Some(packs) = detected.packs else {
        return Ok(());
    };

    let profile_id = uuid::Uuid::new_v4().to_string();
    diesel::insert_into(schema::profiles::table)
        .values(models::Profile {
            id: profile_id.clone(),
            game_id: gid.clone(),
            name: String::from("Default"),
            manual_mode: false,
            is_default: true,
        })
        .execute(conn)?;

    let states: Vec<ModState> = (1..)
        .zip(packs)
        .map(|(load_order, name)| ModState {
            name,
            enabled: false,
            load_order,
            added_by_user: true,
        })
        .collect();
    upsert_profile_mods(conn, &gid, &profile_id, &states)?;
    Ok(())
}

pub fn ensure_game(
    app_handle: &tauri::AppHandle,
    db: &Db,
    game_id: SupportedGames,
) -> Result<(), AppError> {
    let stored = |conn: &mut SqliteConnection| -> Result<bool, AppError> {
        let count: i64 = schema::games::table
            .find(game_id.to_string())
            .count()
            .get_result(conn)?;
        Ok(count > 0)
    };
    if stored(&mut db.conn())? {
        return Ok(());
    }

    let legacy_path = generate_store_path(app_handle, &format!("{game_id}.json"));
    let legacy = import::read_file(&legacy_path)?;
    let detected = match legacy {
        Some(_) => None,
        None => Some(detect_game(app_handle, game_id)?),
    };

    let imported = db
        .conn()
        .immediate_transaction(|conn| -> Result<bool, AppError> {
            if stored(conn)? {
                return Ok(false);
            }
            match (legacy, detected) {
                (Some(game), _) => {
                    import::insert(conn, game_id, game)?;
                    log::info!("Imported {} into the database", legacy_path.display());
                    Ok(true)
                }
                (None, Some(detected)) => {
                    insert_detected(conn, detected)?;
                    Ok(false)
                }
                (None, None) => unreachable!("a game is either imported or detected"),
            }
        })?;

    if imported {
        let backup = legacy_path.with_extension("json.bak");
        if let Err(e) = std::fs::rename(&legacy_path, &backup) {
            log::error!(
                "Imported {} but could not rename it to {}: {e}",
                legacy_path.display(),
                backup.display()
            );
        }
    }
    Ok(())
}

pub fn refresh_packs(
    app_handle: &tauri::AppHandle,
    db: &Db,
    game_id: SupportedGames,
) -> Result<(), AppError> {
    let gid = game_id.to_string();
    let mods_path: String = schema::games::table
        .find(&gid)
        .select(schema::games::mods_path)
        .first(&mut *db.conn())?;
    let workshop_path =
        SteamConfig::from_app_handle(app_handle)?.retrieve_steam_workshop_path(game_id);
    let packs = match resolve_existing_path!(&PathBuf::from(&mods_path)) {
        Some(path) => pack::ModPack::retrieve_mods(game_id, &path, &workshop_path),
        None => {
            log::warn!("Mods path not resolved for game {game_id:?}: {mods_path}");
            vec![]
        }
    };
    log::info!("Loaded {} mod(s) for game {:?}", packs.len(), game_id);
    app_handle.state::<InstalledPacks>().set(&gid, packs);
    Ok(())
}

pub fn load_game(
    conn: &mut SqliteConnection,
    game_id: SupportedGames,
) -> Result<models::GameRows, AppError> {
    use schema::{games, group_mods, groups, mods, profile_groups, profile_mods, profiles};
    let gid = game_id.to_string();
    let game = games::table
        .find(&gid)
        .select(models::Game::as_select())
        .first(conn)?;

    Ok(models::GameRows {
        game,
        profiles: profiles::table
            .filter(profiles::game_id.eq(&gid))
            .order(profiles::seq)
            .select(models::Profile::as_select())
            .load(conn)?,
        links: profile_groups::table
            .inner_join(profiles::table)
            .filter(profiles::game_id.eq(&gid))
            .order(profile_groups::seq)
            .select((profile_groups::profile_id, profile_groups::group_id))
            .load(conn)?,
        groups: groups::table
            .filter(groups::game_id.eq(&gid))
            .order(groups::seq)
            .select(models::Group::as_select())
            .load(conn)?,
        members: group_mods::table
            .inner_join(mods::table)
            .filter(mods::game_id.eq(&gid))
            .order(group_mods::seq)
            .select((group_mods::group_id, mods::name))
            .load(conn)?,
        mod_rows: profile_mods::table
            .inner_join(mods::table)
            .filter(mods::game_id.eq(&gid))
            .select((profile_mods::profile_id, mods::name, profile_mods::enabled))
            .load(conn)?,
        custom_names: mods::table
            .filter(mods::game_id.eq(&gid))
            .filter(mods::custom_name.is_not_null())
            .select((mods::name, mods::custom_name.assume_not_null()))
            .load::<(String, String)>(conn)?
            .into_iter()
            .collect(),
    })
}

pub fn load_profile(
    conn: &mut SqliteConnection,
    profile_id: &str,
) -> Result<models::ProfileRows, AppError> {
    use schema::{group_mods, mods, profile_groups, profile_mods, profiles};
    let profile = profiles::table
        .find(profile_id)
        .select(models::Profile::as_select())
        .first(conn)?;
    Ok(models::ProfileRows {
        profile,
        mod_rows: profile_mods::table
            .inner_join(mods::table)
            .filter(profile_mods::profile_id.eq(profile_id))
            .select(models::ProfileModRow::as_select())
            .load(conn)?,
        links: profile_groups::table
            .filter(profile_groups::profile_id.eq(profile_id))
            .order(profile_groups::seq)
            .select(profile_groups::group_id)
            .load(conn)?,
        members: group_mods::table
            .inner_join(mods::table)
            .inner_join(profile_groups::table.on(profile_groups::group_id.eq(group_mods::group_id)))
            .filter(profile_groups::profile_id.eq(profile_id))
            .order(group_mods::seq)
            .select((group_mods::group_id, models::ModName::as_select()))
            .load(conn)?,
    })
}
