use super::pack::ModPack;
use std::{
    collections::HashMap,
    sync::{Arc, PoisonError, RwLock},
};

#[derive(Debug, Default)]
pub struct Packs(HashMap<String, ModPack>);

impl Packs {
    pub fn new(packs: Vec<ModPack>) -> Self {
        Self(packs.into_iter().map(|p| (p.name.clone(), p)).collect())
    }

    pub fn get(&self, name: &str) -> Option<&ModPack> {
        self.0.get(name)
    }

    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    /// Every pack, by name.
    pub fn sorted(&self) -> Vec<&ModPack> {
        let mut packs: Vec<_> = self.0.values().collect();
        packs.sort_by(|a, b| a.name.cmp(&b.name));
        packs
    }
}

#[derive(Default)]
pub struct InstalledPacks(RwLock<HashMap<String, Arc<Packs>>>);

impl InstalledPacks {
    pub fn get(&self, game_id: &str) -> Arc<Packs> {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(game_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn is_scanned(&self, game_id: &str) -> bool {
        self.0
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .contains_key(game_id)
    }

    pub fn set(&self, game_id: &str, packs: Vec<ModPack>) {
        self.0
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(game_id.to_owned(), Arc::new(Packs::new(packs)));
    }
}
