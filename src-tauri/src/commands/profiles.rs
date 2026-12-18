use crate::{
    db::{
        Db, found,
        models::Profile,
        schema::{mods, profile_groups, profile_mods, profiles},
    },
    dto::profiles::{ProfileRequestDto, ProfileResponseDto, ProfileSaveDto},
    mods::installed::InstalledPacks,
    stores::{
        games::load_profile,
        mods::{link_groups, mod_ids, profile_game, prune_unprovided, write_profile_mods},
    },
    supported_games::SupportedGames,
    utils::AppError,
};
use diesel::{prelude::*, sql_types::Text};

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
    installed: tauri::State<'_, InstalledPacks>,
    payload: ProfileRequestDto,
) -> Result<ProfileResponseDto, AppError> {
    let pid = payload.id.unwrap_or_else(uuid::Uuid::new_v4).to_string();
    let gid = payload.game_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let source = payload.copy_from.map(|id| id.to_string());
        // The source must be a profile of the same game: mod ids are per game.
        let source_manual: Option<bool> = source
            .as_ref()
            .map(|source| {
                profiles::table
                    .find(source)
                    .filter(profiles::game_id.eq(&gid))
                    .select(profiles::manual_mode)
                    .first(conn)
            })
            .transpose()?;
        let manual_mode = payload.manual_mode.or(source_manual).unwrap_or(false);
        diesel::insert_into(profiles::table)
            .values(Profile {
                id: pid.clone(),
                game_id: gid.clone(),
                name: payload.name,
                manual_mode,
                is_default: false,
            })
            .execute(conn)?;
        match source {
            Some(source) => copy_profile(conn, &source, &pid)?,
            None => {
                link_groups(conn, &gid, &pid, &payload.groups)?;
                write_profile_mods(conn, &gid, &pid, payload.mods)?;
            }
        }
        if payload.default == Some(true) {
            set_default(conn, &pid)?;
        }
        ProfileResponseDto::new(&load_profile(conn, &pid)?, &installed.get(&gid))
    })
}

#[tauri::command(async)]
pub fn save_profile(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    profile_id: uuid::Uuid,
    payload: ProfileSaveDto,
) -> Result<ProfileResponseDto, AppError> {
    let pid = profile_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let gid = profile_game(conn, &pid)?;
        if let Some(groups) = &payload.groups {
            diesel::delete(profile_groups::table.filter(profile_groups::profile_id.eq(&pid)))
                .execute(conn)?;
            link_groups(conn, &gid, &pid, groups)?;
            prune_unprovided(conn, &gid)?;
        }
        if let Some(manual) = payload.manual_mode {
            diesel::update(profiles::table.find(&pid))
                .set(profiles::manual_mode.eq(manual))
                .execute(conn)?;
        }
        write_profile_mods(conn, &gid, &pid, payload.mods)?;
        ProfileResponseDto::new(&load_profile(conn, &pid)?, &installed.get(&gid))
    })
}

fn copy_profile(conn: &mut SqliteConnection, from: &str, to: &str) -> Result<(), AppError> {
    diesel::insert_into(profile_mods::table)
        .values(
            profile_mods::table
                .filter(profile_mods::profile_id.eq(from))
                .select((
                    to.into_sql::<Text>(),
                    profile_mods::mod_id,
                    profile_mods::enabled,
                    profile_mods::load_order,
                    profile_mods::added_by_user,
                )),
        )
        .into_columns((
            profile_mods::profile_id,
            profile_mods::mod_id,
            profile_mods::enabled,
            profile_mods::load_order,
            profile_mods::added_by_user,
        ))
        .execute(conn)?;
    // One row at a time in `seq` order, so the copy's links keep the source's order.
    diesel::insert_into(profile_groups::table)
        .values(
            profile_groups::table
                .filter(profile_groups::profile_id.eq(from))
                .order(profile_groups::seq)
                .select((to.into_sql::<Text>(), profile_groups::group_id)),
        )
        .into_columns((profile_groups::profile_id, profile_groups::group_id))
        .execute(conn)?;
    Ok(())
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
