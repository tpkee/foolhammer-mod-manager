//! One-time import of a legacy per-game JSON store (`<config>/foolhammer-mod-manager/<app id>.json`).
//!
//! The file is read in the shape the app wrote it. States the schema forbids are fixed on
//! the way in: repeated ids, pack names and links are dropped (the first wins), repeated
//! names get ` (2)`, ` (3)`…, links to unknown groups and a dangling default are dropped.
//! The caller keeps the original as `<app id>.json.bak`.

use super::mods::{ModState, mod_ids, prune_unprovided, upsert_profile_mods};
use crate::db::{
    models, path_text,
    schema::{games, group_mods, groups, mods, profile_groups, profiles},
};
use crate::{supported_games::SupportedGames, utils::AppError};
use diesel::prelude::*;
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyGame {
    pub game_path: PathBuf,
    pub saves_path: Option<PathBuf>,
    pub mods_path: PathBuf,
    pub profiles: Vec<LegacyProfile>,
    pub groups: Vec<LegacyGroup>,
    pub default_profile: Option<Uuid>,
    /// Missing in files written before v0.1.5.
    #[serde(default)]
    pub mod_custom_names: HashMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyGroup {
    pub id: Uuid,
    pub name: String,
    pub mods: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyProfile {
    pub id: Uuid,
    pub name: String,
    pub mods: Vec<LegacyMod>,
    pub manual_mode: bool,
    pub groups: Vec<Uuid>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LegacyMod {
    pub name: String,
    pub enabled: bool,
    /// The groups that brought the mod in; `null` when the user added it.
    pub groups: Option<Vec<Uuid>>,
    pub order: u32,
}

/// Read the legacy file, `None` when there is none. A file that exists but can't be read or
/// parsed is an error: detecting defaults instead would store the game and the file would
/// never be imported.
pub fn read_file(path: &Path) -> Result<Option<LegacyGame>, AppError> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => {
            return Err(AppError::internal(format!(
                "Could not read {}: {e}",
                path.display()
            )));
        }
    };
    serde_json::from_str(&text).map(Some).map_err(|e| {
        AppError::internal(format!(
            "Could not import {} (the file is left as is; fix or remove it to continue): {e}",
            path.display()
        ))
    })
}

/// Store a legacy game. Run it in a transaction.
pub fn insert(
    conn: &mut SqliteConnection,
    game_id: SupportedGames,
    game: LegacyGame,
) -> Result<(), AppError> {
    let gid = game_id.to_string();
    diesel::insert_into(games::table)
        .values(models::Game {
            id: gid.clone(),
            game_path: path_text(&game.game_path)?,
            saves_path: game.saves_path.as_deref().map(path_text).transpose()?,
            mods_path: path_text(&game.mods_path)?,
        })
        .execute(conn)?;

    let mut group_ids = HashSet::new();
    let mut group_names = HashSet::new();
    for group in game.groups {
        if !group_ids.insert(group.id) {
            continue;
        }
        let id = group.id.to_string();
        diesel::insert_into(groups::table)
            .values(models::Group {
                id: id.clone(),
                game_id: gid.clone(),
                name: unique_name(&mut group_names, group.name),
            })
            .execute(conn)?;
        let members: Vec<models::GroupMod> = mod_ids(conn, &gid, &group.mods)?
            .into_values()
            .map(|mod_id| models::GroupMod {
                group_id: id.clone(),
                mod_id,
            })
            .collect();
        diesel::insert_or_ignore_into(group_mods::table)
            .values(&members)
            .execute(conn)?;
    }

    let mut profile_ids = HashSet::new();
    let mut profile_names = HashSet::new();
    for profile in game.profiles {
        if !profile_ids.insert(profile.id) {
            continue;
        }
        let id = profile.id.to_string();
        diesel::insert_into(profiles::table)
            .values(models::Profile {
                id: id.clone(),
                game_id: gid.clone(),
                name: unique_name(&mut profile_names, profile.name),
                manual_mode: profile.manual_mode,
                is_default: game.default_profile == Some(profile.id),
            })
            .execute(conn)?;

        let links: Vec<models::ProfileGroup> = profile
            .groups
            .iter()
            .filter(|g| group_ids.contains(g))
            .map(|g| models::ProfileGroup {
                profile_id: id.clone(),
                group_id: g.to_string(),
            })
            .collect();
        diesel::insert_or_ignore_into(profile_groups::table)
            .values(&links)
            .execute(conn)?;

        let mut seen = HashSet::new();
        let states: Vec<ModState> = profile
            .mods
            .into_iter()
            .filter(|m| seen.insert(m.name.clone()))
            .map(|m| ModState {
                added_by_user: m.groups.is_none_or(|g| g.is_empty()),
                load_order: i32::try_from(m.order).unwrap_or(i32::MAX),
                enabled: m.enabled,
                name: m.name,
            })
            .collect();
        upsert_profile_mods(conn, &gid, &id, &states)?;
    }

    let (names, customs): (Vec<String>, Vec<String>) = game.mod_custom_names.into_iter().unzip();
    let ids = mod_ids(conn, &gid, &names)?;
    for (name, custom) in names.iter().zip(customs) {
        diesel::update(mods::table.find(ids[name]))
            .set(mods::custom_name.eq(custom))
            .execute(conn)?;
    }

    // Mods brought in by a group that is gone or no longer lists them.
    prune_unprovided(conn, &gid)?;
    Ok(())
}

/// `name`, or `name (2)`, `name (3)`… if it is taken.
fn unique_name(taken: &mut HashSet<String>, name: String) -> String {
    let mut candidate = name.clone();
    let mut n = 2;
    while !taken.insert(candidate.clone()) {
        candidate = format!("{name} ({n})");
        n += 1;
    }
    candidate
}
