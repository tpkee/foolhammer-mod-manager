use crate::{
    db::{
        models,
        schema::{groups, mods, profile_groups, profile_mods, profiles},
    },
    utils::AppError,
};
use diesel::{prelude::*, upsert::excluded};
use std::collections::{HashMap, HashSet};

pub fn mod_ids(
    conn: &mut SqliteConnection,
    game_id: &str,
    names: &[String],
) -> QueryResult<HashMap<String, i32>> {
    if names.is_empty() {
        return Ok(HashMap::new());
    }
    let rows: Vec<_> = names
        .iter()
        .map(|name| (mods::game_id.eq(game_id), mods::name.eq(name)))
        .collect();
    diesel::insert_or_ignore_into(mods::table)
        .values(&rows)
        .execute(conn)?;
    Ok(mods::table
        .filter(mods::game_id.eq(game_id))
        .filter(mods::name.eq_any(names))
        .select((mods::name, mods::id))
        .load(conn)?
        .into_iter()
        .collect())
}

pub struct ModState {
    pub name: String,
    pub enabled: bool,
    pub load_order: i32,
    pub added_by_user: bool,
}

pub fn upsert_profile_mods(
    conn: &mut SqliteConnection,
    game_id: &str,
    profile_id: &str,
    states: &[ModState],
) -> QueryResult<()> {
    let names: Vec<String> = states.iter().map(|m| m.name.clone()).collect();
    let ids = mod_ids(conn, game_id, &names)?;
    let rows: Vec<models::ProfileMod> = states
        .iter()
        .map(|m| models::ProfileMod {
            profile_id: profile_id.to_owned(),
            mod_id: ids[&m.name],
            enabled: m.enabled,
            load_order: m.load_order,
            added_by_user: m.added_by_user,
        })
        .collect();
    for row in rows {
        diesel::insert_into(profile_mods::table)
            .values(&row)
            .on_conflict((profile_mods::profile_id, profile_mods::mod_id))
            .do_update()
            .set((
                profile_mods::enabled.eq(excluded(profile_mods::enabled)),
                profile_mods::load_order.eq(excluded(profile_mods::load_order)),
            ))
            .execute(conn)?;
    }
    Ok(())
}

/// Delete the profile rows of this game that no longer belong: not added by the user and
/// not provided by any linked group. Run it after anything that removes a link or a group
/// member.
pub fn prune_unprovided(conn: &mut SqliteConnection, game_id: &str) -> QueryResult<usize> {
    diesel::sql_query(
        "DELETE FROM profile_mods
         WHERE NOT added_by_user
           AND profile_id IN (SELECT id FROM profiles WHERE game_id = ?)
           AND NOT EXISTS (
             SELECT 1 FROM profile_groups pg
             JOIN group_mods gm ON gm.group_id = pg.group_id
             WHERE pg.profile_id = profile_mods.profile_id AND gm.mod_id = profile_mods.mod_id)",
    )
    .bind::<diesel::sql_types::Text, _>(game_id)
    .execute(conn)
}

/// The game a profile belongs to (`NotFound` when there is no such profile).
pub fn profile_game(conn: &mut SqliteConnection, profile_id: &str) -> Result<String, AppError> {
    Ok(profiles::table
        .find(profile_id)
        .select(profiles::game_id)
        .first(conn)?)
}

/// Link a profile to groups, all of which must belong to the profile's game (`NotFound`
/// otherwise, and nothing is linked). Already linked groups are left as they are.
pub fn link_groups(
    conn: &mut SqliteConnection,
    game_id: &str,
    profile_id: &str,
    group_ids: &[uuid::Uuid],
) -> Result<(), AppError> {
    let wanted: HashSet<String> = group_ids.iter().map(uuid::Uuid::to_string).collect();
    if wanted.is_empty() {
        return Ok(());
    }
    let in_game: i64 = groups::table
        .filter(groups::game_id.eq(game_id))
        .filter(groups::id.eq_any(&wanted))
        .count()
        .get_result(conn)?;
    if usize::try_from(in_game).ok() != Some(wanted.len()) {
        return Err(AppError::not_found(format!(
            "Refusing to link profile {profile_id} to a group outside game {game_id}"
        )));
    }
    let links: Vec<models::ProfileGroup> = group_ids
        .iter()
        .map(|g| models::ProfileGroup {
            profile_id: profile_id.to_owned(),
            group_id: g.to_string(),
        })
        .collect();
    diesel::insert_or_ignore_into(profile_groups::table)
        .values(&links)
        .execute(conn)?;
    Ok(())
}
