use super::{pack_name, source::Source};
use crate::{dto::share::import::ImportModStatus, mods::installed::Packs};
use std::collections::{HashMap, HashSet};

pub(super) struct Resolved {
    /// The name to store: the installed pack's when one matches.
    pub name: String,
    pub status: ImportModStatus,
}

impl Resolved {
    pub fn present(&self) -> bool {
        matches!(
            self.status,
            ImportModStatus::Installed | ImportModStatus::Bundled
        )
    }
}

pub(super) struct Resolution(HashMap<String, Resolved>);

impl Resolution {
    pub fn new(source: &Source, packs: &Packs) -> Self {
        let by_workshop: HashMap<String, &str> = packs
            .sorted()
            .into_iter()
            .filter_map(|p| p.workshop_id().map(|id| (id, p.name.as_str())))
            .collect();
        let one = |file: &str, workshop_id: Option<&str>| {
            let name = pack_name(file);
            let installed = if packs.contains(name) {
                Some(name)
            } else {
                workshop_id.and_then(|id| by_workshop.get(id).copied())
            };
            let status = if installed.is_some() {
                ImportModStatus::Installed
            } else if source.bundled.contains(name) {
                ImportModStatus::Bundled
            } else if workshop_id.is_some() {
                ImportModStatus::NotSubscribed
            } else {
                ImportModStatus::LocalMissing
            };
            Resolved {
                name: installed.unwrap_or(name).to_owned(),
                status,
            }
        };

        let mut resolved = HashMap::new();
        for m in &source.file.mods {
            resolved
                .entry(m.pack.clone())
                .or_insert_with(|| one(&m.pack, m.workshop_id.as_deref()));
        }
        for member in source.file.groups.iter().flat_map(|g| &g.mods) {
            resolved
                .entry(member.clone())
                .or_insert_with(|| one(member, None));
        }
        Self(resolved)
    }

    pub fn get(&self, file: &str) -> &Resolved {
        &self.0[file]
    }

    pub fn kept<'a>(
        &self,
        files: impl IntoIterator<Item = &'a String>,
        keep_missing: bool,
    ) -> Vec<String> {
        let mut seen = HashSet::new();
        files
            .into_iter()
            .map(|f| self.get(f))
            .filter(|r| keep_missing || r.present())
            .filter(|r| seen.insert(r.name.clone()))
            .map(|r| r.name.clone())
            .collect()
    }
}
