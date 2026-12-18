use crate::{join_path, supported_games::SupportedGames};
use rpfm_lib::{
    files::pack::Pack,
    games::{GameInfo, manifest},
    utils::files_from_subdir,
};
use std::{
    collections::{HashMap, HashSet},
    path::PathBuf,
    sync::{LazyLock, Mutex, PoisonError},
    time::SystemTime,
};

/// Dependencies read from each pack, reused while the file's size and modification time
/// stay the same. Opening every pack is the expensive part of a mod scan, and scans run on
/// every refresh.
static DEPENDENCY_CACHE: LazyLock<Mutex<HashMap<PathBuf, CachedDependencies>>> =
    LazyLock::new(Default::default);

struct CachedDependencies {
    modified: Option<SystemTime>,
    len: u64,
    dependencies: Vec<(bool, String)>,
}

#[derive(Debug, Clone)]
pub struct ModPack {
    pub name: String,
    pub path: PathBuf,
    pub image: Option<PathBuf>,
    pub last_updated: Option<String>,
    pub from_steam_workshop: bool,
    pub dependencies: Vec<(bool, String)>,
}

impl ModPack {
    pub fn new(
        game_id: SupportedGames,
        path: &PathBuf,
        image: Option<&PathBuf>,
        from_steam_workshop: bool,
    ) -> Option<Self> {
        let name = path.file_stem()?.to_string_lossy().to_string();
        let metadata = match std::fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(e) => {
                log::warn!("Skipping mod pack {}: {e}", path.display());
                return None;
            }
        };
        let last_updated: Option<String> = metadata
            .modified()
            .ok()
            .map(|t| (chrono::DateTime::<chrono::Utc>::from(t)).to_rfc3339());

        // read dependencies now (silent failure returns empty vec)
        let dependencies = Self::cached_dependencies(game_id, path, &metadata);

        Some(Self {
            name,
            path: path.clone(),
            image: image.cloned(),
            last_updated,
            from_steam_workshop,
            dependencies,
        })
    }

    /// The numeric folder a Workshop pack sits in.
    pub fn workshop_id(&self) -> Option<String> {
        if !self.from_steam_workshop {
            return None;
        }
        self.path
            .parent()
            .and_then(|dir| dir.file_name())
            .and_then(|dir| dir.to_str())
            .filter(|dir| !dir.is_empty() && dir.bytes().all(|b| b.is_ascii_digit()))
            .map(str::to_owned)
    }

    fn cached_dependencies(
        game_id: SupportedGames,
        path: &PathBuf,
        metadata: &std::fs::Metadata,
    ) -> Vec<(bool, String)> {
        let modified = metadata.modified().ok();
        let len = metadata.len();

        if let Some(cached) = DEPENDENCY_CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(path)
            && cached.modified == modified
            && cached.len == len
        {
            return cached.dependencies.clone();
        }

        // Parse without holding the lock, so scans don't wait on each other.
        let dependencies = Self::get_dependencies(game_id, path);
        DEPENDENCY_CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(
                path.clone(),
                CachedDependencies {
                    modified,
                    len,
                    dependencies: dependencies.clone(),
                },
            );
        dependencies
    }

    fn get_dependencies(game_id: SupportedGames, path: &PathBuf) -> Vec<(bool, String)> {
        let Ok(game_info) = GameInfo::game_by_steam_id(game_id.into()) else {
            log::warn!(
                "Failed to find game info for mod pack at path {:?}: game not found",
                path
            );
            return vec![];
        };

        let Ok(pack_file) =
            Pack::read_and_merge(std::slice::from_ref(path), &game_info, true, true, false)
        else {
            log::warn!(
                "Failed to read mod pack file at path {:?}: file is not a valid pack",
                path
            );
            return vec![];
        };
        pack_file.dependencies().to_vec()
    }

    pub fn retrieve_loose_mods(
        game_id: SupportedGames,
        game_mods_path: &PathBuf,
    ) -> Result<Vec<ModPack>, rpfm_lib::error::RLibError> {
        let files = match files_from_subdir(game_mods_path, false) {
            Ok(files) => files,
            Err(e) => {
                log::warn!(
                    "Failed to read mods from game mods path {:?}: {:?}",
                    game_mods_path,
                    e
                );
                return Err(e);
            }
        };

        let mut mods: HashSet<PathBuf> = HashSet::from_iter(files);

        // The manifest lists the vanilla packs, which aren't mods. Without it we can't
        // tell them apart, but the real mods are still there, so list everything.
        let manifest_path = join_path!(game_mods_path, "manifest.txt");
        match manifest::Manifest::read(&manifest_path) {
            Ok(manifest) => {
                for entry in manifest.0.iter() {
                    mods.remove(&join_path!(game_mods_path, entry.relative_path()));
                }
            }
            Err(e) => log::warn!(
                "Couldn't read {}, vanilla packs won't be filtered out: {:?}",
                manifest_path.display(),
                e
            ),
        }

        Ok(mods
            .iter()
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("pack"))
            .filter_map(|path| ModPack::new(game_id, path, None, false))
            .collect())
    }

    pub fn retrieve_workshop_mods(
        steam_workshop_folder: &PathBuf,
        game_id: SupportedGames, // TODO: we should be the one to actually build the path... somewhere!
    ) -> Result<Vec<ModPack>, rpfm_lib::error::RLibError> {
        let workshop_files: Vec<PathBuf> = match files_from_subdir(steam_workshop_folder, true) {
            Ok(files) => files,
            Err(e) => {
                log::warn!(
                    "Failed to read workshop mods from path {:?}: {:?}",
                    steam_workshop_folder,
                    e
                );
                return Err(e);
            }
        };

        // Pair each pack with the image of the same name in the same workshop item
        // folder. Keying on the folder too keeps items whose files share a name apart.
        type Key<'a> = (Option<&'a std::path::Path>, &'a std::ffi::OsStr);
        let mut map: HashMap<Key<'_>, (Option<&PathBuf>, Option<&PathBuf>)> = HashMap::new(); // (pack_path, image_path)

        for file in &workshop_files {
            let Some(stem) = file.file_stem() else {
                continue;
            };
            let ext = file
                .extension()
                .map(|ext| ext.to_string_lossy().to_lowercase())
                .unwrap_or_default();

            let entry = map.entry((file.parent(), stem)).or_default();
            match ext.as_str() {
                "pack" => entry.0 = Some(file),
                "png" | "jpg" | "jpeg" => entry.1 = Some(file),
                _ => {}
            }
        }

        Ok(map
            .into_values()
            .filter_map(|(pack_path, image_path)| {
                ModPack::new(game_id, pack_path?, image_path, true)
            })
            .collect())
    }

    /// Lightweight scan of the workshop folder: returns `(pack_name, workshop_id)`
    /// for every `.pack` file, where `workshop_id` is the numeric parent directory
    /// (the published file id). Unlike [`retrieve_workshop_mods`], this does not
    /// parse pack contents, so it is cheap to run on every load.
    pub fn scan_workshop_ids(steam_workshop_folder: &PathBuf) -> Vec<(String, u64)> {
        let files = match files_from_subdir(steam_workshop_folder, true) {
            Ok(files) => files,
            Err(e) => {
                log::warn!(
                    "Failed to scan workshop folder {:?}: {:?}",
                    steam_workshop_folder,
                    e
                );
                return vec![];
            }
        };

        files
            .iter()
            .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("pack"))
            .filter_map(|path| {
                let name = path.file_stem()?.to_string_lossy().to_string();
                let workshop_id = path
                    .parent()
                    .and_then(|dir| dir.file_name())
                    .and_then(|dir| dir.to_str())
                    .and_then(|dir| dir.parse::<u64>().ok())?;
                Some((name, workshop_id))
            })
            .collect()
    }

    pub fn retrieve_mods(
        game_id: SupportedGames,
        game_mods_path: &PathBuf,
        steam_workshop_path: &Option<PathBuf>,
    ) -> Vec<ModPack> {
        // merge the workshop and loose mods
        let loose_mods = Self::retrieve_loose_mods(game_id, game_mods_path).ok();
        let workshop_mods = match steam_workshop_path {
            Some(path) => Self::retrieve_workshop_mods(path, game_id).ok(), // TODO: we should be the one to actually build the path... somewhere!
            None => Some(vec![]),
        };

        let mut mods = vec![];

        if let Some(data_mods) = loose_mods {
            mods.extend(data_mods);
        }

        if let Some(workshop_mods) = workshop_mods {
            mods.extend(workshop_mods);
        }

        // Forget packs that are gone, so the cache doesn't grow with every removed mod.
        let current: HashSet<&PathBuf> = mods.iter().map(|m| &m.path).collect();
        DEPENDENCY_CACHE
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|path, _| current.contains(path));

        mods
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loose_mods_survive_a_missing_manifest() {
        let root = std::env::temp_dir().join(format!("loose-no-manifest-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("my_mod.pack"), "").unwrap();
        std::fs::write(root.join("notes.txt"), "").unwrap();

        let mods = ModPack::retrieve_loose_mods(SupportedGames::Warhammer3, &root).unwrap();

        assert_eq!(mods.len(), 1);
        assert_eq!(mods[0].name, "my_mod");
        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn vanished_pack_is_skipped() {
        let path = std::env::temp_dir().join("definitely-not-here-1234.pack");
        assert!(ModPack::new(SupportedGames::Warhammer3, &path, None, false).is_none());
    }

    #[test]
    fn workshop_images_pair_within_their_own_item() {
        let root = std::env::temp_dir().join(format!("workshop-pairing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (one, two) = (root.join("111"), root.join("222"));
        for dir in [&one, &two] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join("shared.pack"), "").unwrap();
        }
        std::fs::write(one.join("shared.png"), "").unwrap();
        std::fs::write(two.join("shared.JPG"), "").unwrap();
        std::fs::write(two.join("other.png"), "").unwrap();

        let mut mods = ModPack::retrieve_workshop_mods(&root, SupportedGames::Warhammer3).unwrap();
        mods.sort_by(|a, b| a.path.cmp(&b.path));

        assert_eq!(mods.len(), 2);
        assert_eq!(
            mods[0].image.as_deref(),
            Some(one.join("shared.png").as_path())
        );
        assert_eq!(
            mods[1].image.as_deref(),
            Some(two.join("shared.JPG").as_path())
        );
        std::fs::remove_dir_all(&root).unwrap();
    }
}
