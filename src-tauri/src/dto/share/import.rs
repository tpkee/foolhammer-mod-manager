use super::file::ShareType;
use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ImportSource {
    Text(String),
    Path(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ImportModStatus {
    Installed,
    /// In the `.zip`; importing installs it.
    Bundled,
    NotSubscribed,
    LocalMissing,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreviewDto {
    #[serde(rename = "type")]
    pub share_type: ShareType,
    pub name: String,
    /// Case-insensitive.
    pub name_taken: bool,
    pub alt_name: String,
    /// Profiles only.
    pub custom_order: bool,
    pub contents: String,
    pub mods: Vec<ImportModDto>,
    pub groups: Vec<ImportGroupDto>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportModDto {
    /// The installed pack's name when one matches by Workshop id.
    pub name: String,
    pub pack: String,
    pub display_name: Option<String>,
    pub workshop_id: Option<String>,
    pub enabled: bool,
    pub order: Option<u32>,
    pub groups: Vec<String>,
    pub status: ImportModStatus,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ImportGroupDto {
    pub name: String,
    pub mods: Vec<String>,
    /// Case-insensitive.
    pub exists: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProfileImportDto {
    pub source: ImportSource,
    pub name: String,
    pub keep_missing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum GroupConflict {
    Merge,
    Rename,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct GroupImportDto {
    pub source: ImportSource,
    pub name: String,
    pub on_conflict: GroupConflict,
    pub keep_missing: bool,
    #[serde(default)]
    pub profiles: Vec<uuid::Uuid>,
}
