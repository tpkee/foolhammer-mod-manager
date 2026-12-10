use super::{
    import,
    mods::{ModState, upsert_profile_mods},
};
use crate::{
    db::{Db, models, path_text, schema},
    defaults::games::DefaultGameInfo,
    mods::pack,
    resolve_existing_path,
    supported_games::SupportedGames,
    utils::{
        ErrorCode,
        path::{generate_store_path, retrieve_saves_absolute_path},
        steam::SteamConfig,
    },
};
use diesel::prelude::*;
use std::path::PathBuf;

/// A game's detected paths and installed packs, found without touching the database.
struct Detected {
    game: models::Game,
    /// `None` for a game without defaults: it gets no Default profile.
    packs: Option<Vec<String>>,
}

fn detect_game(
    app_handle: &tauri::AppHandle,
    game_id: SupportedGames,
) -> Result<Detected, ErrorCode> {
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
    let steam_config = SteamConfig::from_app_handle(app_handle).map_err(|e| e.code)?;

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

fn insert_detected(conn: &mut SqliteConnection, detected: Detected) -> Result<(), ErrorCode> {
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
) -> Result<(), ErrorCode> {
    let stored = |conn: &mut SqliteConnection| -> Result<bool, ErrorCode> {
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
        .immediate_transaction(|conn| -> Result<bool, ErrorCode> {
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
