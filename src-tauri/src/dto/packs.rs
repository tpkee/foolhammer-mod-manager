use std::path::PathBuf;

use crate::mods::pack::ModPack;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct PackResponseDto {
    pub name: String,
    pub path: PathBuf,
    pub image: Option<PathBuf>,
    pub last_updated: Option<String>,
    pub from_steam_workshop: bool,
    pub dependencies: Vec<(bool, String)>,
}

impl From<&ModPack> for PackResponseDto {
    fn from(pack: &ModPack) -> Self {
        Self {
            name: pack.name.clone(),
            path: pack.path.clone(),
            image: pack.image.clone(),
            last_updated: pack.last_updated.clone(),
            from_steam_workshop: pack.from_steam_workshop,
            dependencies: pack.dependencies.clone(),
        }
    }
}
