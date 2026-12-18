use super::{archive, io_error, pack_file, pack_name};
use crate::{
    db::{
        Db, models,
        schema::{group_mods, groups, mods},
    },
    dto::{
        profiles::ProfileResponseDto,
        share::{
            export::{ExportOptions, ExportPreviewDto, ExportTarget},
            file::{
                LoadOrderMode, SHARE_FORMAT, SHARE_VERSION, ShareFile, ShareGroup, ShareMod,
                ShareType,
            },
        },
    },
    mods::{
        installed::{InstalledPacks, Packs},
        pack::ModPack,
    },
    stores::{games::load_profile, mods::profile_game},
    supported_games::SupportedGames,
    utils::AppError,
};
use diesel::prelude::*;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[tauri::command(async)]
pub fn preview_export(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    target: ExportTarget,
    options: ExportOptions,
) -> Result<ExportPreviewDto, AppError> {
    let export = build(&db, &installed, &target, &options)?;
    Ok(ExportPreviewDto {
        file_name: export.file_name(&options),
        contents: export.contents()?,
        local_packs: export.local_packs.iter().map(|p| p.name.clone()).collect(),
    })
}

#[tauri::command(async)]
pub fn save_export(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    target: ExportTarget,
    options: ExportOptions,
    path: PathBuf,
) -> Result<(), AppError> {
    // Built first, so the database isn't held while packs are copied.
    let export = build(&db, &installed, &target, &options)?;
    export.write(&path, &options)
}

struct Export {
    file: ShareFile,
    local_packs: Vec<ModPack>,
}

impl Export {
    fn is_zip(&self, options: &ExportOptions) -> bool {
        options.packs && !self.local_packs.is_empty()
    }

    fn file_name(&self, options: &ExportOptions) -> String {
        let slug = slug(&self.file.name);
        let stem = if slug.is_empty() {
            self.file.share_type.as_str()
        } else {
            &slug
        };
        let ext = if self.is_zip(options) { "zip" } else { "json" };
        format!("{stem}.{ext}")
    }

    fn contents(&self) -> Result<String, AppError> {
        serde_json::to_string_pretty(&self.file)
            .map_err(|e| AppError::internal(format!("Could not write the file: {e}")))
    }

    fn write(&self, path: &Path, options: &ExportOptions) -> Result<(), AppError> {
        let contents = self.contents()?;
        if self.is_zip(options) {
            archive::write(path, &contents, &self.local_packs)
        } else {
            std::fs::write(path, contents)
                .map_err(io_error(format!("Could not save {}", path.display())))
        }
    }
}

fn slug(name: &str) -> String {
    let mut slug = String::new();
    for c in name.trim().chars() {
        if c.is_alphanumeric() {
            slug.extend(c.to_lowercase());
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
    }
    slug.trim_end_matches('-').to_owned()
}

fn build(
    db: &Db,
    installed: &InstalledPacks,
    target: &ExportTarget,
    options: &ExportOptions,
) -> Result<Export, AppError> {
    let conn = &mut *db.conn();
    match target {
        ExportTarget::Profile { id } => {
            let pid = id.to_string();
            let packs = installed.get(&profile_game(conn, &pid)?);
            build_profile(conn, &pid, &packs, options)
        }
        ExportTarget::Group { id } => {
            let group_id = id.to_string();
            let gid: String = groups::table
                .find(&group_id)
                .select(groups::game_id)
                .first(conn)?;
            build_group(conn, &group_id, &installed.get(&gid), options)
        }
    }
}

/// Same mods and order as the profile view, group mods included.
fn build_profile(
    conn: &mut SqliteConnection,
    profile_id: &str,
    packs: &Packs,
    options: &ExportOptions,
) -> Result<Export, AppError> {
    let rows = load_profile(conn, profile_id)?;
    let shown = ProfileResponseDto::new(&rows, packs)?;
    // The view shows uninstalled packs as off; export the saved flag.
    let saved: HashMap<&str, bool> = rows
        .mod_rows
        .iter()
        .map(|r| (r.pack.name.as_str(), r.enabled))
        .collect();
    let mods: Vec<ShareMod> = shown
        .mods
        .iter()
        .map(|m| (m, saved.get(m.name.as_str()).copied().unwrap_or(false)))
        .filter(|(_, enabled)| options.disabled || *enabled)
        .zip(1u32..)
        .map(|((m, enabled), position)| ShareMod {
            enabled: Some(enabled),
            order: options.order.then_some(position),
            ..share_mod(&m.name, m.custom_name.as_deref(), packs, options)
        })
        .collect();

    let groups = if options.groups {
        let names: HashMap<String, String> = groups::table
            .filter(groups::id.eq_any(&rows.links))
            .select((groups::id, groups::name))
            .load(conn)?
            .into_iter()
            .collect();
        rows.links
            .iter()
            .filter_map(|link| {
                Some(ShareGroup {
                    name: names.get(link)?.clone(),
                    mods: rows
                        .members
                        .iter()
                        .filter(|(group, _)| group == link)
                        .map(|(_, pack)| pack_file(&pack.name))
                        .collect(),
                })
            })
            .collect()
    } else {
        vec![]
    };

    let load_order = if options.order && rows.profile.manual_mode {
        LoadOrderMode::Custom
    } else {
        LoadOrderMode::Automatic
    };
    let file = ShareFile {
        load_order: Some(load_order),
        groups,
        ..share_file(
            ShareType::Profile,
            &rows.profile.game_id,
            rows.profile.name.clone(),
            mods,
        )?
    };
    Ok(Export {
        local_packs: local_packs(&file.mods, packs),
        file,
    })
}

fn build_group(
    conn: &mut SqliteConnection,
    group_id: &str,
    packs: &Packs,
    options: &ExportOptions,
) -> Result<Export, AppError> {
    let group = groups::table
        .find(group_id)
        .select(models::Group::as_select())
        .first(conn)?;
    let members: Vec<models::ModName> = group_mods::table
        .inner_join(mods::table)
        .filter(group_mods::group_id.eq(group_id))
        .order(group_mods::seq)
        .select(models::ModName::as_select())
        .load(conn)?;
    let mods = members
        .iter()
        .map(|m| share_mod(&m.name, m.custom_name.as_deref(), packs, options))
        .collect();
    let file = share_file(ShareType::Group, &group.game_id, group.name, mods)?;
    Ok(Export {
        local_packs: local_packs(&file.mods, packs),
        file,
    })
}

fn share_file(
    share_type: ShareType,
    game_id: &str,
    name: String,
    mods: Vec<ShareMod>,
) -> Result<ShareFile, AppError> {
    let game = SupportedGames::try_from(game_id.to_owned())
        .map_err(|e| AppError::internal(format!("Bad game id in the database: {e}")))?;
    Ok(ShareFile {
        format: SHARE_FORMAT.into(),
        version: SHARE_VERSION,
        share_type,
        game,
        exported_at: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        name,
        load_order: None,
        mods,
        groups: vec![],
    })
}

fn share_mod(
    name: &str,
    custom_name: Option<&str>,
    packs: &Packs,
    options: &ExportOptions,
) -> ShareMod {
    let installed = packs.get(name);
    ShareMod {
        pack: pack_file(name),
        workshop_id: installed.and_then(ModPack::workshop_id),
        local: installed.is_some_and(|p| !p.from_steam_workshop),
        enabled: None,
        order: None,
        display_name: custom_name
            .filter(|_| options.names)
            .filter(|n| !n.trim().is_empty())
            .map(str::to_owned),
    }
}

fn local_packs(mods: &[ShareMod], packs: &Packs) -> Vec<ModPack> {
    mods.iter()
        .filter(|m| m.local)
        .filter_map(|m| packs.get(pack_name(&m.pack)).cloned())
        .collect()
}
