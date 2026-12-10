pub mod games;
pub mod import;
pub mod mods;
pub mod settings;

use crate::utils::AppError;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};
use std::collections::HashMap;
use tauri::Wry;

type PluginStore = tauri_plugin_store::Store<Wry>;

/// A struct persisted in a tauri-plugin-store file, one top-level key per field.
pub(crate) trait StoreDocument: Serialize + DeserializeOwned {
    /// The struct's fields as top-level store entries.
    fn to_map(&self) -> Result<HashMap<String, Value>, serde_json::Error> {
        match serde_json::to_value(self)? {
            Value::Object(map) => Ok(map.into_iter().collect()),
            _ => Err(serde::ser::Error::custom(
                "a store document must serialize to an object",
            )),
        }
    }

    /// Read the struct from the store's current entries.
    fn read(store: &PluginStore) -> Result<Self, AppError> {
        Self::from_map(&store.entries().into_iter().collect())
    }

    /// Deserialize from entries, borrowing them instead of consuming them.
    fn from_map(entries: &Map<String, Value>) -> Result<Self, AppError> {
        Self::deserialize(entries)
            .map_err(|e| AppError::internal(format!("Failed to read store document: {e}")))
    }

    /// Write back only the top-level entries that differ from `before`.
    /// Returns whether anything changed.
    fn write_changes(
        &self,
        store: &PluginStore,
        before: &Map<String, Value>,
    ) -> Result<bool, AppError> {
        let mut changed = false;
        let entries = self
            .to_map()
            .map_err(|e| AppError::internal(format!("Failed to serialize store document: {e}")))?;
        for (key, value) in entries {
            if before.get(&key) != Some(&value) {
                store.set(key, value);
                changed = true;
            }
        }
        Ok(changed)
    }
}

#[cfg(test)]
mod tests {
    use super::StoreDocument;
    use crate::stores::settings::SettingsStore;
    use serde_json::{Map, Value};

    #[test]
    fn round_trips_through_top_level_entries() {
        let settings = SettingsStore {
            steam_path: Some("/steam".into()),
            invert_mod_names: true,
            ..SettingsStore::default()
        };
        let map = settings.to_map().unwrap();
        assert!(map.contains_key("steam_path") && map.contains_key("default_game"));

        let entries: Map<String, Value> = map.into_iter().collect();
        let read = SettingsStore::from_map(&entries).unwrap();
        assert_eq!(read.steam_path, settings.steam_path);
        assert!(read.invert_mod_names);
    }
}
