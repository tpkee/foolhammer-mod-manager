use crate::{
    db::{
        Db, found,
        models::Profile,
        schema::{group_mods, mods, profile_groups, profile_mods, profiles},
    },
    dto::{mods::ModRequestDto, profiles::ProfileRequestDto},
    mods::sort::SortMods,
    stores::mods::{ModState, link_groups, mod_ids, upsert_profile_mods},
    supported_games::SupportedGames,
    utils::AppError,
};
use diesel::{prelude::*, sql_types::Text};
use std::collections::HashSet;

#[tauri::command(async)]
pub fn get_profile(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    profile_id: uuid::Uuid,
) -> Result<ProfileResponseDto, AppError> {
    let rows = load_profile(&mut db.conn(), &profile_id.to_string())?;
    ProfileResponseDto::new(&rows, &installed.get(&rows.profile.game_id))
}

#[tauri::command(async)]
pub fn create_profile(
    db: tauri::State<'_, Db>,
    payload: ProfileRequestDto,
) -> Result<uuid::Uuid, AppError> {
    let id = payload.id.unwrap_or_else(uuid::Uuid::new_v4);
    let pid = id.to_string();
    let gid = payload.game_id.to_string();
    db.conn().immediate_transaction(|conn| {
        diesel::insert_into(profiles::table)
            .values(Profile {
                id: pid.clone(),
                game_id: gid.clone(),
                name: payload.name,
                manual_mode: payload.manual_mode.unwrap_or(false),
                is_default: false,
            })
            .execute(conn)?;
        link_groups(conn, &gid, &pid, &payload.groups)?;
        write_mods(conn, &gid, &pid, payload.mods)?;
        if payload.default == Some(true) {
            set_default(conn, &pid)?;
        }
        Ok::<_, AppError>(())
    })?;
    Ok(id)
}

#[tauri::command(async)]
pub fn rename_profile(
    db: tauri::State<'_, Db>,
    profile_id: uuid::Uuid,
    new_name: String,
) -> Result<(), AppError> {
    let updated = diesel::update(profiles::table.find(profile_id.to_string()))
        .set(profiles::name.eq(new_name))
        .execute(&mut *db.conn())?;
    found(updated)
}

#[tauri::command(async)]
pub fn rename_mod(
    db: tauri::State<'_, Db>,
    game_id: SupportedGames,
    name: String,
    custom_name: Option<String>,
) -> Result<Option<String>, AppError> {
    let custom_name = custom_name
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let conn = &mut *db.conn();
    conn.immediate_transaction(|conn| {
        let ids = mod_ids(conn, &game_id.to_string(), std::slice::from_ref(&name))?;
        diesel::update(mods::table.find(ids[&name]))
            .set(mods::custom_name.eq(&custom_name))
            .execute(conn)
    })?;
    Ok(custom_name)
}

#[tauri::command(async)]
pub fn delete_profile(db: tauri::State<'_, Db>, profile_id: uuid::Uuid) -> Result<(), AppError> {
    diesel::delete(profiles::table.find(profile_id.to_string())).execute(&mut *db.conn())?;
    Ok(())
}

#[tauri::command(async)]
pub fn toggle_manual_mode(
    db: tauri::State<'_, Db>,
    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    let pid = profile_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let manual: bool = profiles::table
            .find(&pid)
            .select(profiles::manual_mode)
            .first(conn)?;
        if !manual {
            let mut rows: Vec<(i32, String)> = profile_mods::table
                .inner_join(mods::table)
                .filter(profile_mods::profile_id.eq(&pid))
                .select((profile_mods::mod_id, mods::name))
                .load(conn)?;
            rows.sort_mods(|(_, name)| name);
            for (order, (mod_id, _)) in (1..).zip(rows) {
                diesel::update(profile_mods::table.find((&pid, mod_id)))
                    .set(profile_mods::load_order.eq(order))
                    .execute(conn)?;
            }
        }
        diesel::update(profiles::table.find(&pid))
            .set(profiles::manual_mode.eq(!manual))
            .execute(conn)?;
        Ok::<_, AppError>(())
    })
}

#[tauri::command(async)]
pub fn set_profile_mods(
    db: tauri::State<'_, Db>,
    profile_id: uuid::Uuid,
    mods: Vec<ModRequestDto>,
) -> Result<(), AppError> {
    let pid = profile_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let gid: String = profiles::table
            .find(&pid)
            .select(profiles::game_id)
            .first(conn)?;
        write_mods(conn, &gid, &pid, mods)
    })
}

fn write_mods(
    conn: &mut SqliteConnection,
    game_id: &str,
    profile_id: &str,
    mods: Vec<ModRequestDto>,
) -> Result<(), AppError> {
    let mut seen = HashSet::new();
    let mods: Vec<ModRequestDto> = mods
        .into_iter()
        .filter(|m| seen.insert(m.name.clone()))
        .collect();
    let names: Vec<String> = mods.iter().map(|m| m.name.clone()).collect();
    let ids: Vec<i32> = mod_ids(conn, game_id, &names)?.into_values().collect();

    diesel::delete(
        profile_mods::table
            .filter(profile_mods::profile_id.eq(profile_id))
            .filter(profile_mods::mod_id.ne_all(&ids)),
    )
    .execute(conn)?;

    let provided: HashSet<String> = profile_groups::table
        .inner_join(group_mods::table.on(group_mods::group_id.eq(profile_groups::group_id)))
        .inner_join(mods::table.on(mods::id.eq(group_mods::mod_id)))
        .filter(profile_groups::profile_id.eq(profile_id))
        .select(mods::name)
        .load(conn)?
        .into_iter()
        .collect();
    let states: Vec<ModState> = (1..)
        .zip(mods)
        .map(|(position, m)| ModState {
            added_by_user: !provided.contains(&m.name),
            load_order: m
                .order
                .filter(|o| *o > 0)
                .map_or(position, |o| i32::try_from(o).unwrap_or(i32::MAX)),
            enabled: m.enabled,
            name: m.name,
        })
        .collect();
    upsert_profile_mods(conn, game_id, profile_id, &states)?;
    Ok(())
}

pub(crate) fn set_default(conn: &mut SqliteConnection, profile_id: &str) -> Result<(), AppError> {
    let gid: String = profiles::table
        .find(profile_id)
        .select(profiles::game_id)
        .first(conn)?;
    diesel::update(profiles::table.filter(profiles::game_id.eq(&gid)))
        .set(profiles::is_default.eq(false))
        .execute(conn)?;
    diesel::update(profiles::table.find(profile_id))
        .set(profiles::is_default.eq(true))
        .execute(conn)?;
    Ok(())
}
