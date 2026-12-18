#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ExportTarget {
    Profile { id: uuid::Uuid },
    Group { id: uuid::Uuid },
}

/// Groups only use `names` and `packs`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportOptions {
    pub order: bool,
    pub disabled: bool,
    pub groups: bool,
    pub names: bool,
    pub packs: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportPreviewDto {
    pub file_name: String,
    pub contents: String,
    /// Listed even when `packs` is off.
    pub local_packs: Vec<String>,
}
