//! Rows as Diesel reads and writes them, one struct per table plus the joined shapes the
//! commands read.

use super::schema::{games, group_mods, groups, mods, profile_groups, profile_mods, profiles};
use diesel::prelude::*;

#[derive(Queryable, Selectable, Insertable, AsChangeset, Debug, Clone)]
#[diesel(table_name = games, check_for_backend(diesel::sqlite::Sqlite))]
pub struct Game {
    pub id: String,
    pub game_path: String,
    pub saves_path: Option<String>,
    pub mods_path: String,
}

#[derive(Queryable, Selectable, Insertable, Debug, Clone)]
#[diesel(table_name = profiles, check_for_backend(diesel::sqlite::Sqlite))]
pub struct Profile {
    pub id: String,
    pub game_id: String,
    pub name: String,
    pub manual_mode: bool,
    pub is_default: bool,
}

#[derive(Queryable, Selectable, Insertable, Debug, Clone)]
#[diesel(table_name = groups, check_for_backend(diesel::sqlite::Sqlite))]
pub struct Group {
    pub id: String,
    pub game_id: String,
    pub name: String,
}

#[derive(Insertable)]
#[diesel(table_name = group_mods)]
pub struct GroupMod {
    pub group_id: String,
    pub mod_id: i32,
}

#[derive(Insertable)]
#[diesel(table_name = profile_groups)]
pub struct ProfileGroup {
    pub profile_id: String,
    pub group_id: String,
}

#[derive(Insertable)]
#[diesel(table_name = profile_mods)]
pub struct ProfileMod {
    pub profile_id: String,
    pub mod_id: i32,
    pub enabled: bool,
    pub load_order: i32,
    pub added_by_user: bool,
}

/// A pack's file name and display name.
#[derive(Queryable, Selectable, Debug, Clone, PartialEq)]
#[diesel(table_name = mods, check_for_backend(diesel::sqlite::Sqlite))]
pub struct ModName {
    pub name: String,
    pub custom_name: Option<String>,
}

/// A profile's own row for a mod, with the mod's names (`profile_mods ⋈ mods`).
#[derive(Queryable, Selectable, Debug, Clone)]
#[diesel(table_name = profile_mods, check_for_backend(diesel::sqlite::Sqlite))]
pub struct ProfileModRow {
    pub profile_id: String,
    #[diesel(embed)]
    pub pack: ModName,
    pub enabled: bool,
    pub load_order: i32,
    pub added_by_user: bool,
}

/// Everything the game screen shows, as read (see `commands::games::load_game`).
pub struct GameRows {
    pub game: Game,
    pub profiles: Vec<Profile>,
    pub mod_rows: Vec<ProfileModRow>,
    /// `(profile_id, group_id)`, in link order.
    pub links: Vec<(String, String)>,
    pub groups: Vec<Group>,
    /// `(group_id, pack)`, in member order.
    pub members: Vec<(String, ModName)>,
    /// Pack name -> custom name, for every pack of the game that has one.
    pub custom_names: std::collections::HashMap<String, String>,
}
