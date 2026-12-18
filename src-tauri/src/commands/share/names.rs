use crate::{
    db::schema::{groups, profiles},
    utils::AppError,
};
use diesel::prelude::*;
use std::collections::{HashMap, HashSet};

pub(super) fn key(name: &str) -> String {
    name.trim().to_lowercase()
}

pub(super) fn free(taken: &HashSet<String>, name: &str) -> String {
    let name = name.trim();
    let mut candidate = name.to_owned();
    let mut n = 2;
    while taken.contains(&key(&candidate)) {
        candidate = format!("{name} ({n})");
        n += 1;
    }
    candidate
}

pub(super) fn checked(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::invalid("The name can't be empty."));
    }
    Ok(name)
}

pub(super) fn profiles(conn: &mut SqliteConnection, gid: &str) -> QueryResult<HashSet<String>> {
    Ok(profiles::table
        .filter(profiles::game_id.eq(gid))
        .select(profiles::name)
        .load::<String>(conn)?
        .iter()
        .map(|n| key(n))
        .collect())
}

pub(super) fn groups(
    conn: &mut SqliteConnection,
    gid: &str,
) -> QueryResult<HashMap<String, String>> {
    Ok(groups::table
        .filter(groups::game_id.eq(gid))
        .order(groups::seq)
        .select((groups::name, groups::id))
        .load::<(String, String)>(conn)?
        .into_iter()
        .rev() // the oldest wins when two names differ only in case
        .map(|(name, id)| (key(&name), id))
        .collect())
}
