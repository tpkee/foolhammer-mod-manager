use super::{archive, io_error};
use crate::{
    dto::share::{
        file::{SHARE_FORMAT, SHARE_VERSION, ShareFile, ShareType},
        import::ImportSource,
    },
    supported_games::SupportedGames,
    utils::AppError,
};
use serde_json::Value;
use std::{collections::HashSet, path::PathBuf};

pub(super) struct Source {
    pub file: ShareFile,
    pub contents: String,
    pub zip: Option<PathBuf>,
    pub bundled: HashSet<String>,
}

impl Source {
    pub fn read(source: &ImportSource, game: SupportedGames) -> Result<Self, AppError> {
        let path = match source {
            ImportSource::Text(text) => return Self::parse(text, game, None, HashSet::new()),
            ImportSource::Path(path) => path,
        };
        if archive::is_zip(path)? {
            let (manifest, bundled) = archive::read(path)?;
            return Self::parse(&manifest, game, Some(path.clone()), bundled);
        }
        let text = std::fs::read(path)
            .map_err(io_error(format!("Could not read {}", path.display())))
            .and_then(|bytes| {
                String::from_utf8(bytes).map_err(|_| {
                    AppError::invalid("This file isn't a Foolhammer profile or group.")
                })
            })?;
        Self::parse(&text, game, None, HashSet::new())
    }

    pub fn expect(&self, wanted: ShareType) -> Result<(), AppError> {
        if self.file.share_type == wanted {
            return Ok(());
        }
        Err(AppError::invalid(format!(
            "This file holds a {}, not a {}.",
            self.file.share_type.as_str(),
            wanted.as_str()
        )))
    }

    fn parse(
        text: &str,
        game: SupportedGames,
        zip: Option<PathBuf>,
        bundled: HashSet<String>,
    ) -> Result<Self, AppError> {
        let value: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .map_err(|_| AppError::invalid("Not valid JSON. Paste the whole file contents."))?;
        check_header(&value, game)?;
        let contents = serde_json::to_string_pretty(&value)
            .map_err(|e| AppError::internal(format!("Could not show the file: {e}")))?;
        let file = serde_json::from_value(value)
            .map_err(|e| AppError::invalid(format!("This file is damaged: {e}")))?;
        Ok(Self {
            file,
            contents,
            zip,
            bundled,
        })
    }
}

/// Checked before the full parse so the error names the actual problem.
fn check_header(value: &Value, game: SupportedGames) -> Result<(), AppError> {
    if value.get("format").and_then(Value::as_str) != Some(SHARE_FORMAT) {
        return Err(AppError::invalid(
            "This JSON isn't a Foolhammer profile or group.",
        ));
    }
    match value.get("version").and_then(Value::as_u64) {
        Some(v) if v > u64::from(SHARE_VERSION) => {
            return Err(AppError::invalid(
                "This file was made by a newer version of Foolhammer. Update to import it.",
            ));
        }
        Some(v) if v >= 1 => {}
        _ => return Err(AppError::invalid("This file has no valid version.")),
    }
    match value.get("type").and_then(Value::as_str) {
        Some("profile" | "group") => {}
        Some(other) => {
            return Err(AppError::invalid(format!(
                "Unsupported file type “{other}”: expected a profile or a group."
            )));
        }
        None => return Err(AppError::invalid("This file has no type.")),
    }
    let file_game = value.get("game").map(|g| match g {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    });
    if file_game != Some(game.to_string()) {
        return Err(AppError::invalid("This file is for another game."));
    }
    Ok(())
}
