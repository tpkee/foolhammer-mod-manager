use super::{
    import,
    mods::{ModState, upsert_profile_mods},
};
use crate::{
    db::{models, path_text, schema},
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

pub fn detect_game(
    app_handle: &tauri::AppHandle,
    conn: &mut SqliteConnection,
    game_id: SupportedGames,
) -> Result<(), ErrorCode> {
    let gid = game_id.to_string();
    let Some(default_game) = DefaultGameInfo::find_by_id(game_id) else {
        diesel::insert_into(schema::games::table)
            .values(models::Game {
                id: gid,
                game_path: String::new(),
                saves_path: None,
                mods_path: String::new(),
            })
            .execute(conn)?;
        return Ok(());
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

    diesel::insert_into(schema::games::table)
        .values(models::Game {
            id: gid.clone(),
            game_path: path_text(&game_path)?,
            saves_path: saves_path.as_deref().map(path_text).transpose()?,
            mods_path: path_text(&mods_path)?,
        })
        .execute(conn)?;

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

    let workshop_path = steam_config.retrieve_steam_workshop_path(game_id);
    let states: Vec<ModState> = pack::ModPack::retrieve_mods(game_id, &mods_path, &workshop_path)
        .into_iter()
        .enumerate()
        .map(|(i, pack)| ModState {
            name: pack.name,
            enabled: false,
            load_order: i32::try_from(i + 1).unwrap_or(i32::MAX),
            added_by_user: true,
        })
        .collect();
    upsert_profile_mods(conn, &gid, &profile_id, &states)?;
    Ok(())
}

pub fn ensure_game(
    app_handle: &tauri::AppHandle,
    conn: &mut SqliteConnection,
    game_id: SupportedGames,
) -> Result<(), ErrorCode> {
    let legacy_path = generate_store_path(app_handle, &format!("{game_id}.json"));
    let imported = conn.immediate_transaction(|conn| {
        let stored: i64 = schema::games::table
            .find(game_id.to_string())
            .count()
            .get_result(conn)?;
        if stored > 0 {
            return Ok(false);
        }
        if import::import_file(conn, game_id, &legacy_path)? {
            return Ok(true);
        }
        detect_game(app_handle, conn, game_id)?;
        Ok::<_, ErrorCode>(false)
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
