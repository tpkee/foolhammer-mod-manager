use std::path::PathBuf;

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResponseDto {
    pub name: String,
    pub path: PathBuf,
    pub last_updated: Option<String>,
    pub last_accessed: Option<String>,
}

impl SaveResponseDto {
    pub fn new(path: PathBuf) -> Option<Self> {
        let meta = match std::fs::metadata(&path) {
            Ok(meta) => meta,
            Err(e) => {
                log::warn!("Skipping save {}: {e}", path.display());
                return None;
            }
        };
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        let last_updated = meta
            .modified()
            .ok()
            .map(|t| (chrono::DateTime::<chrono::Utc>::from(t)).to_rfc3339());
        let last_accessed = meta
            .accessed()
            .ok()
            .map(|t| (chrono::DateTime::<chrono::Utc>::from(t)).to_rfc3339());

        Some(Self {
            name,
            path,
            last_updated,
            last_accessed,
        })
    }
}
