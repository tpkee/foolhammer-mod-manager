use crate::{
    db::{
        Db, found,
        models::{Group, GroupMod},
        schema::{group_mods, groups, profile_groups, profile_mods},
    },
    dto::groups::GroupRequestDto,
    stores::mods::{link_groups, mod_ids, profile_game, prune_unprovided},
    utils::AppError,
};
use diesel::prelude::*;

#[tauri::command(async)]
pub fn create_group(
    db: tauri::State<'_, Db>,
    payload: GroupRequestDto,
) -> Result<uuid::Uuid, AppError> {
    let id = payload.id.unwrap_or_else(uuid::Uuid::new_v4);
    let gid = payload.game_id.to_string();
    db.conn().immediate_transaction(|conn| {
        diesel::insert_into(groups::table)
            .values(Group {
                id: id.to_string(),
                game_id: gid.clone(),
                name: payload.name,
            })
            .execute(conn)?;
        add_members(conn, &gid, &id.to_string(), &payload.mods)?;
        for profile_id in &payload.profiles {
            let pid = profile_id.to_string();
            if profile_game(conn, &pid)? != gid {
                return Err(AppError::not_found(format!(
                    "Profile {pid} doesn't belong to game {gid}"
                )));
            }
            link_groups(conn, &gid, &pid, &[id])?;
        }
        Ok::<_, AppError>(())
    })?;
    Ok(id)
}

#[tauri::command(async)]
pub fn rename_group(
    db: tauri::State<'_, Db>,
    group_id: uuid::Uuid,
    new_name: String,
) -> Result<(), AppError> {
    let updated = diesel::update(groups::table.find(group_id.to_string()))
        .set(groups::name.eq(new_name))
        .execute(&mut *db.conn())?;
    found(updated)
}

#[tauri::command(async)]
pub fn delete_group(db: tauri::State<'_, Db>, group_id: uuid::Uuid) -> Result<(), AppError> {
    db.conn().immediate_transaction(|conn| {
        let gid = game_of(conn, group_id)?;
        diesel::delete(groups::table.find(group_id.to_string())).execute(conn)?;
        prune_unprovided(conn, &gid)?;
        Ok(())
    })
}

#[tauri::command(async)]
pub fn set_group_mods(
    db: tauri::State<'_, Db>,
    group_id: uuid::Uuid,
    mods: Vec<String>,
) -> Result<(), AppError> {
    let id = group_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let gid = game_of(conn, group_id)?;
        let ids: Vec<i32> = mod_ids(conn, &gid, &mods)?.into_values().collect();
        diesel::delete(
            group_mods::table
                .filter(group_mods::group_id.eq(&id))
                .filter(group_mods::mod_id.ne_all(&ids)),
        )
        .execute(conn)?;
        add_members(conn, &gid, &id, &mods)?;
        prune_unprovided(conn, &gid)?;
        Ok(())
    })
}

#[tauri::command(async)]
pub fn add_group_profile(
    db: tauri::State<'_, Db>,
    group_id: uuid::Uuid,
    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    let pid = profile_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let gid = profile_game(conn, &pid)?;
        link_groups(conn, &gid, &pid, &[group_id])
    })
}

#[tauri::command(async)]
pub fn remove_group_profile(
    db: tauri::State<'_, Db>,
    group_id: uuid::Uuid,
    profile_id: uuid::Uuid,
    keep_mods: bool,
) -> Result<(), AppError> {
    let pid = profile_id.to_string();
    let group = group_id.to_string();
    db.conn().immediate_transaction(|conn| {
        let gid = game_of(conn, group_id)?;
        // Kept mods become the profile's own, so the prune below leaves them in place.
        if keep_mods {
            diesel::update(
                profile_mods::table
                    .filter(profile_mods::profile_id.eq(&pid))
                    .filter(
                        profile_mods::mod_id.eq_any(
                            group_mods::table
                                .filter(group_mods::group_id.eq(&group))
                                .select(group_mods::mod_id),
                        ),
                    ),
            )
            .set(profile_mods::added_by_user.eq(true))
            .execute(conn)?;
        }
        diesel::delete(profile_groups::table.find((pid, group)))
            .execute(conn)?;
        prune_unprovided(conn, &gid)?;
        Ok(())
    })
}

fn game_of(conn: &mut SqliteConnection, group_id: uuid::Uuid) -> Result<String, AppError> {
    Ok(groups::table
        .find(group_id.to_string())
        .select(groups::game_id)
        .first(conn)?)
}

fn add_members(
    conn: &mut SqliteConnection,
    game_id: &str,
    group_id: &str,
    names: &[String],
) -> Result<(), AppError> {
    let ids = mod_ids(conn, game_id, names)?;
    let rows: Vec<GroupMod> = names
        .iter()
        .map(|name| GroupMod {
            group_id: group_id.to_owned(),
            mod_id: ids[name],
        })
        .collect();
    diesel::insert_or_ignore_into(group_mods::table)
        .values(&rows)
        .execute(conn)?;
    Ok(())
}
