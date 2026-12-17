use crate::{
    db::{
        self,
        models::{ModName, ProfileRows},
    },
    dto::mods::{ModRequestDto, ModResponseDto, ProfileMod},
    mods::{installed::Packs, sort::SortMods},
    supported_games::SupportedGames,
    utils::AppError,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProfileRequestDto {
    pub id: Option<uuid::Uuid>,
    pub game_id: SupportedGames,
    pub name: String,
    pub default: Option<bool>,
    pub manual_mode: Option<bool>,
    #[serde(default)]
    pub groups: Vec<uuid::Uuid>,
    #[serde(default)]
    pub mods: Vec<ModRequestDto>,
    pub copy_from: Option<uuid::Uuid>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSaveDto {
    pub manual_mode: Option<bool>,
    pub groups: Option<Vec<uuid::Uuid>>,
    pub mods: Vec<ModRequestDto>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProfileResponseDto {
    pub id: uuid::Uuid,
    pub name: String, // name must be unique across profiles, but not necessarily across games
    pub mods: Vec<ModResponseDto>,
    pub manual_mode: bool,
    pub groups: Vec<uuid::Uuid>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, specta::Type)]
#[serde(rename_all = "camelCase")]
pub struct ProfileSummaryDto {
    pub id: uuid::Uuid,
    pub name: String,
    pub manual_mode: bool,
    pub groups: Vec<uuid::Uuid>,
    pub mods: Vec<String>,
    #[specta(type = u32)]
    pub enabled_count: usize,
}

impl ProfileSummaryDto {
    pub fn new(
        profile: &db::models::Profile,
        links: &[&str],
        own: &[(&str, bool)],
        members: &HashMap<&str, Vec<&str>>,
        packs: &Packs,
    ) -> Result<Self, AppError> {
        let own_names: HashSet<&str> = own.iter().map(|(name, _)| *name).collect();
        let names = own
            .iter()
            .map(|(name, _)| *name)
            .chain(group_extras(links, members, |name| name, &own_names, packs))
            .map(str::to_owned)
            .collect();
        let enabled_count = own
            .iter()
            .filter(|(name, enabled)| *enabled && packs.contains(name))
            .count();
        Ok(Self {
            id: db::parse_uuid(&profile.id)?,
            name: profile.name.clone(),
            manual_mode: profile.manual_mode,
            groups: links
                .iter()
                .map(|id| db::parse_uuid(id))
                .collect::<Result<_, _>>()?,
            mods: names,
            enabled_count,
        })
    }
}

impl ProfileResponseDto {
    pub fn new(rows: &ProfileRows, packs: &Packs) -> Result<Self, AppError> {
        let profile = &rows.profile;
        let groups = rows
            .links
            .iter()
            .map(|id| db::parse_uuid(id))
            .collect::<Result<Vec<_>, _>>()?;

        let mut members: HashMap<&str, Vec<&ModName>> = HashMap::new();
        for (group_id, pack) in &rows.members {
            members.entry(group_id.as_str()).or_default().push(pack);
        }

        // Which linked groups provide each mod, own mods included.
        let mut providing: HashMap<&str, Vec<uuid::Uuid>> = HashMap::new();
        for (link, group) in rows.links.iter().zip(&groups) {
            for pack in members.get(link.as_str()).into_iter().flatten() {
                providing
                    .entry(pack.name.as_str())
                    .or_default()
                    .push(*group);
            }
        }

        let own: HashSet<&str> = rows.mod_rows.iter().map(|r| r.pack.name.as_str()).collect();
        let links: Vec<&str> = rows.links.iter().map(String::as_str).collect();
        let mut next_order = rows
            .mod_rows
            .iter()
            .map(|r| r.load_order)
            .max()
            .unwrap_or(0);
        let mut entries: Vec<ProfileMod> = rows
            .mod_rows
            .iter()
            .map(|r| ProfileMod {
                pack: &r.pack,
                enabled: r.enabled,
                order: u32::try_from(r.load_order).unwrap_or(0),
                added_by_user: r.added_by_user,
            })
            .collect();
        for pack in group_extras(&links, &members, |pack| pack.name.as_str(), &own, packs) {
            next_order = next_order.saturating_add(1);
            entries.push(ProfileMod {
                pack,
                enabled: false,
                order: u32::try_from(next_order).unwrap_or(0),
                added_by_user: false,
            });
        }

        if profile.manual_mode {
            entries.sort_by_key(|m| m.order);
        } else {
            entries.sort_mods(|m| &m.pack.name);
            for (i, m) in entries.iter_mut().enumerate() {
                m.order = u32::try_from(i + 1).unwrap_or(u32::MAX);
            }
        }

        let mods = entries
            .iter()
            .map(|m| {
                ModResponseDto::new(
                    m,
                    providing
                        .get(m.pack.name.as_str())
                        .cloned()
                        .unwrap_or_default(),
                    packs.get(&m.pack.name),
                )
            })
            .collect();

        Ok(Self {
            id: db::parse_uuid(&profile.id)?,
            name: profile.name.clone(),
            manual_mode: profile.manual_mode,
            mods,
            groups,
        })
    }
}

fn group_extras<'a, T: Copy + 'a>(
    links: &[&str],
    members: &HashMap<&str, Vec<T>>,
    name: impl Fn(T) -> &'a str,
    own: &HashSet<&str>,
    packs: &Packs,
) -> Vec<T> {
    let mut seen: HashSet<&str> = HashSet::new();
    links
        .iter()
        .flat_map(|link| members.get(*link).into_iter().flatten().copied())
        .filter(|&member| {
            let n = name(member);
            !own.contains(n) && packs.contains(n) && seen.insert(n)
        })
        .collect()
}
