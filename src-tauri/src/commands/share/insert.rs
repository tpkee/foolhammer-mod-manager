use super::{names, resolve::Resolution, source::Source};
use crate::{
    db::{
        models, parse_uuid,
        schema::{groups, mods, profiles},
    },
    dto::{
        mods::ModRequestDto,
        share::{
            file::{LoadOrderMode, ShareType},
            import::{GroupConflict, GroupImportDto, ProfileImportDto},
        },
    },
    mods::installed::Packs,
    stores::mods::{add_group_members, link_groups, mod_ids, profile_game, write_profile_mods},
    supported_games::SupportedGames,
    utils::AppError,
};
use diesel::prelude::*;
use std::collections::HashSet;
use uuid::Uuid;

pub(super) fn profile(
    conn: &mut SqliteConnection,
    game: SupportedGames,
    source: &Source,
    packs: &Packs,
    request: &ProfileImportDto,
) -> Result<Uuid, AppError> {
    source.expect(ShareType::Profile)?;
    let file = &source.file;
    let name = names::checked(&request.name)?;
    let gid = game.to_string();
    if names::profiles(conn, &gid)?.contains(&names::key(name)) {
        return Err(AppError::conflict(format!(
            "A profile named “{name}” already exists."
        )));
    }
    let resolution = Resolution::new(source, packs);

    let id = Uuid::new_v4();
    let pid = id.to_string();
    diesel::insert_into(profiles::table)
        .values(models::Profile {
            id: pid.clone(),
            game_id: gid.clone(),
            name: name.to_owned(),
            manual_mode: file.load_order == Some(LoadOrderMode::Custom),
            is_default: false,
        })
        .execute(conn)?;

    let mut existing = names::groups(conn, &gid)?;
    let mut links: Vec<Uuid> = vec![];
    for group in &file.groups {
        let group_name = names::checked(&group.name)?;
        let group_id = match existing.get(&names::key(group_name)) {
            Some(id) => id.clone(),
            None => {
                let id = create_group(conn, &gid, group_name)?;
                existing.insert(names::key(group_name), id.clone());
                id
            }
        };
        let members = resolution.kept(&group.mods, request.keep_missing);
        add_group_members(conn, &gid, &group_id, &members)?;
        let group_id = parse_uuid(&group_id)?;
        if !links.contains(&group_id) {
            links.push(group_id);
        }
    }
    link_groups(conn, &gid, &pid, &links)?;

    let mut seen = HashSet::new();
    let requests: Vec<ModRequestDto> = file
        .mods
        .iter()
        .map(|m| (m, resolution.get(&m.pack)))
        .filter(|(_, r)| request.keep_missing || r.present())
        .filter(|(_, r)| seen.insert(r.name.clone()))
        .map(|(m, r)| ModRequestDto {
            name: r.name.clone(),
            enabled: m.enabled.unwrap_or(true),
            order: m.order,
        })
        .collect();
    let kept: HashSet<String> = requests.iter().map(|r| r.name.clone()).collect();
    write_profile_mods(conn, &gid, &pid, requests)?;
    fill_custom_names(conn, &gid, source, &resolution, &kept)?;
    Ok(id)
}

pub(super) fn group(
    conn: &mut SqliteConnection,
    game: SupportedGames,
    source: &Source,
    packs: &Packs,
    request: &GroupImportDto,
) -> Result<Uuid, AppError> {
    source.expect(ShareType::Group)?;
    let name = names::checked(&request.name)?;
    let gid = game.to_string();
    let existing = names::groups(conn, &gid)?;
    let group_id = match (existing.get(&names::key(name)), request.on_conflict) {
        (Some(id), GroupConflict::Merge) => id.clone(),
        (Some(_), GroupConflict::Rename) => {
            let taken = existing.keys().cloned().collect();
            create_group(conn, &gid, &names::free(&taken, name))?
        }
        (None, _) => create_group(conn, &gid, name)?,
    };

    let resolution = Resolution::new(source, packs);
    let members = resolution.kept(
        source.file.mods.iter().map(|m| &m.pack),
        request.keep_missing,
    );
    // Custom names need the mod rows to exist.
    mod_ids(conn, &gid, &members)?;
    let kept: HashSet<String> = members.iter().cloned().collect();
    fill_custom_names(conn, &gid, source, &resolution, &kept)?;
    add_group_members(conn, &gid, &group_id, &members)?;

    let group_id = parse_uuid(&group_id)?;
    for profile_id in &request.profiles {
        let pid = profile_id.to_string();
        if profile_game(conn, &pid)? != gid {
            return Err(AppError::not_found(format!(
                "Profile {pid} doesn't belong to game {gid}"
            )));
        }
        link_groups(conn, &gid, &pid, &[group_id])?;
    }
    Ok(group_id)
}

fn create_group(conn: &mut SqliteConnection, gid: &str, name: &str) -> Result<String, AppError> {
    let id = Uuid::new_v4().to_string();
    diesel::insert_into(groups::table)
        .values(models::Group {
            id: id.clone(),
            game_id: gid.to_owned(),
            name: name.to_owned(),
        })
        .execute(conn)?;
    Ok(id)
}

fn fill_custom_names(
    conn: &mut SqliteConnection,
    gid: &str,
    source: &Source,
    resolution: &Resolution,
    kept: &HashSet<String>,
) -> Result<(), AppError> {
    for m in &source.file.mods {
        let Some(display) = m
            .display_name
            .as_deref()
            .map(str::trim)
            .filter(|d| !d.is_empty())
        else {
            continue;
        };
        let name = &resolution.get(&m.pack).name;
        if !kept.contains(name) {
            continue;
        }
        diesel::update(
            mods::table
                .filter(mods::game_id.eq(gid))
                .filter(mods::name.eq(name))
                .filter(mods::custom_name.is_null()),
        )
        .set(mods::custom_name.eq(display))
        .execute(conn)?;
    }
    Ok(())
}
