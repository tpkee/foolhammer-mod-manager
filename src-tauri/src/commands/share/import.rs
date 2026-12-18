use super::{archive, insert, names, resolve::Resolution, source::Source};
use crate::{
    db::{Db, schema::games},
    dto::{
        profiles::ProfileResponseDto,
        share::{
            file::{LoadOrderMode, ShareType},
            import::{
                GroupImportDto, ImportGroupDto, ImportModDto, ImportPreviewDto, ImportSource,
                ProfileImportDto,
            },
        },
    },
    mods::installed::{InstalledPacks, Packs},
    stores::games::load_profile,
    supported_games::SupportedGames,
    utils::AppError,
};
use diesel::prelude::*;
use std::{collections::HashSet, path::Path};

#[tauri::command(async)]
pub fn read_import(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    game_id: SupportedGames,
    source: ImportSource,
) -> Result<ImportPreviewDto, AppError> {
    let source = Source::read(&source, game_id)?;
    let packs = installed.get(&game_id.to_string());
    review(&mut db.conn(), game_id, &source, &packs)
}

#[tauri::command(async)]
pub fn import_profile(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    game_id: SupportedGames,
    payload: ProfileImportDto,
) -> Result<ProfileResponseDto, AppError> {
    let source = Source::read(&payload.source, game_id)?;
    let gid = game_id.to_string();
    let packs = installed.get(&gid);
    let id = db
        .conn()
        .immediate_transaction(|conn| insert::profile(conn, game_id, &source, &packs, &payload))?;
    install_bundled(&db, &installed, game_id, &source)?;
    let rows = load_profile(&mut db.conn(), &id.to_string())?;
    ProfileResponseDto::new(&rows, &installed.get(&gid))
}

#[tauri::command(async)]
pub fn import_group(
    db: tauri::State<'_, Db>,
    installed: tauri::State<'_, InstalledPacks>,
    game_id: SupportedGames,
    payload: GroupImportDto,
) -> Result<uuid::Uuid, AppError> {
    let source = Source::read(&payload.source, game_id)?;
    let packs = installed.get(&game_id.to_string());
    let id = db
        .conn()
        .immediate_transaction(|conn| insert::group(conn, game_id, &source, &packs, &payload))?;
    install_bundled(&db, &installed, game_id, &source)?;
    Ok(id)
}

fn review(
    conn: &mut SqliteConnection,
    game: SupportedGames,
    source: &Source,
    packs: &Packs,
) -> Result<ImportPreviewDto, AppError> {
    let gid = game.to_string();
    let file = &source.file;
    let resolution = Resolution::new(source, packs);
    let existing_groups = names::groups(conn, &gid)?;
    let taken: HashSet<String> = match file.share_type {
        ShareType::Profile => names::profiles(conn, &gid)?,
        ShareType::Group => existing_groups.keys().cloned().collect(),
    };

    let mods = file
        .mods
        .iter()
        .map(|m| {
            let resolved = resolution.get(&m.pack);
            ImportModDto {
                name: resolved.name.clone(),
                pack: m.pack.clone(),
                display_name: m.display_name.clone(),
                workshop_id: m.workshop_id.clone(),
                enabled: m.enabled.unwrap_or(true),
                order: m.order,
                groups: file
                    .groups
                    .iter()
                    .filter(|g| g.mods.contains(&m.pack))
                    .map(|g| g.name.clone())
                    .collect(),
                status: resolved.status,
            }
        })
        .collect();
    let groups = file
        .groups
        .iter()
        .map(|g| ImportGroupDto {
            name: g.name.clone(),
            mods: g
                .mods
                .iter()
                .map(|p| resolution.get(p).name.clone())
                .collect(),
            exists: existing_groups.contains_key(&names::key(&g.name)),
        })
        .collect();

    Ok(ImportPreviewDto {
        share_type: file.share_type,
        name: file.name.clone(),
        name_taken: taken.contains(&names::key(&file.name)),
        alt_name: names::free(&taken, &file.name),
        custom_order: file.load_order == Some(LoadOrderMode::Custom),
        contents: source.contents.clone(),
        mods,
        groups,
    })
}

fn install_bundled(
    db: &Db,
    installed: &InstalledPacks,
    game_id: SupportedGames,
    source: &Source,
) -> Result<(), AppError> {
    let Some(zip) = &source.zip else {
        return Ok(());
    };
    let gid = game_id.to_string();
    let packs = installed.get(&gid);
    let mut wanted: Vec<&String> = source
        .bundled
        .iter()
        .filter(|name| !packs.contains(name))
        .collect();
    if wanted.is_empty() {
        return Ok(());
    }
    wanted.sort();

    let mods_path: String = games::table
        .find(&gid)
        .select(games::mods_path)
        .first(&mut *db.conn())?;
    let written = archive::extract(zip, &wanted, Path::new(&mods_path), game_id).map_err(|e| {
        AppError::new(
            e.code,
            format!(
                "Imported, but the bundled packs couldn't be installed: {}",
                e.message
            ),
        )
    })?;
    if !written.is_empty() {
        let mut all: Vec<_> = packs.sorted().into_iter().cloned().collect();
        all.extend(written);
        installed.set(&gid, all);
    }
    Ok(())
}
