use std::path::PathBuf;

use crate::{db::models::ModName, mods::pack::ModPack};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModResponseDto {
    pub name: String,
    pub custom_name: Option<String>,
    pub path: Option<PathBuf>,
    /// Linked groups providing this mod, `None` when there are none.
    pub groups: Option<Vec<uuid::Uuid>>,
    pub added_by_user: bool,
    pub enabled: bool,
    pub order: u32,
    pub can_enable: bool,
    pub last_updated: Option<String>,
    pub from_steam_workshop: bool,
    pub image: Option<PathBuf>,
    pub dependencies: Option<Vec<(bool, String)>>,
}

pub struct ProfileMod<'a> {
    pub pack: &'a ModName,
    pub enabled: bool,
    pub order: u32,
    pub added_by_user: bool,
}

impl ModResponseDto {
    pub fn new(entry: &ProfileMod, groups: Vec<uuid::Uuid>, mod_pack: Option<&ModPack>) -> Self {
        let can_enable = mod_pack.is_some();
        Self {
            name: entry.pack.name.clone(),
            custom_name: entry.pack.custom_name.clone(),
            path: mod_pack.map(|p| p.path.clone()),
            groups: (!groups.is_empty()).then_some(groups),
            added_by_user: entry.added_by_user,
            enabled: can_enable && entry.enabled,
            order: entry.order,
            can_enable,
            last_updated: mod_pack.and_then(|p| p.last_updated.clone()),
            from_steam_workshop: mod_pack.is_some_and(|p| p.from_steam_workshop),
            image: mod_pack.and_then(|p| p.image.clone()),
            dependencies: mod_pack.map(|p| p.dependencies.clone()),
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ModRequestDto {
    pub name: String,
    pub enabled: bool,
    pub order: Option<u32>,
}
