use crate::supported_games::SupportedGames;

pub const SHARE_FORMAT: &str = "foolhammer";
/// Newest version this build reads; the one it writes.
pub const SHARE_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub enum ShareType {
    Profile,
    Group,
}

impl ShareType {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Profile => "profile",
            Self::Group => "group",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LoadOrderMode {
    /// Imports in manual mode.
    Custom,
    Automatic,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareFile {
    pub format: String,
    pub version: u32,
    #[serde(rename = "type")]
    pub share_type: ShareType,
    pub game: SupportedGames,
    pub exported_at: String,
    pub name: String,
    /// Profiles only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub load_order: Option<LoadOrderMode>,
    pub mods: Vec<ShareMod>,
    /// Profiles only: the linked groups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub groups: Vec<ShareGroup>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareMod {
    /// The pack's file name, `.pack` included.
    pub pack: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub workshop_id: Option<String>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub local: bool,
    /// Profiles only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShareGroup {
    pub name: String,
    pub mods: Vec<String>,
}
