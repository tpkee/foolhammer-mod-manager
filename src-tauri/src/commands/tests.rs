//! Command behaviour on an in-memory database with the real migration. Games are set up
//! through the legacy import, which doubles as its test fixture.

use super::{games::load_game, groups as group_cmds, profiles as profile_cmds};
use crate::{
    db::Db,
    dto::{mods::ModRequestDto, profiles::ProfileRequestDto},
    mods::pack::ModPack,
    stores::import,
    supported_games::SupportedGames,
    utils::{AppError, ErrorCode},
};
use serde_json::{Value, json};
use std::collections::HashMap;
use tauri::{Manager, test::MockRuntime};
use uuid::Uuid;

const GAME: SupportedGames = SupportedGames::Warhammer3;
const P_MAIN: Uuid = Uuid::from_u128(0xB1);
const P_ALT: Uuid = Uuid::from_u128(0xB2);
const G_UNITS: Uuid = Uuid::from_u128(0xA1);
const G_MAPS: Uuid = Uuid::from_u128(0xA2);

fn app() -> tauri::App<MockRuntime> {
    let app = tauri::test::mock_app();
    app.manage(Db::open(":memory:").unwrap());
    app
}

fn db(app: &tauri::App<MockRuntime>) -> tauri::State<'_, Db> {
    app.state::<Db>()
}

fn legacy(profiles: Value, groups: Value) -> Value {
    json!({
        "gameId": "1142710",
        "gamePath": "/g",
        "savesPath": null,
        "modsPath": "/g/data",
        "profiles": profiles,
        "groups": groups,
        "defaultProfile": P_MAIN,
        "modCustomNames": {}
    })
}

fn m(name: &str, enabled: bool, order: u32, groups: Option<&[Uuid]>) -> Value {
    json!({ "name": name, "enabled": enabled, "order": order, "groups": groups })
}

fn profile(id: Uuid, name: &str, groups: &[Uuid], mods: Value) -> Value {
    json!({ "id": id, "name": name, "manualMode": false, "groups": groups, "mods": mods })
}

fn group(id: Uuid, name: &str, mods: &[&str]) -> Value {
    json!({ "id": id, "name": name, "mods": mods })
}

fn import(app: &tauri::App<MockRuntime>, store: Value) {
    let game = serde_json::from_value(store).unwrap();
    db(app)
        .conn()
        .immediate_transaction(|conn| import::insert(conn, GAME, game))
        .unwrap();
}

/// A game with one profile linked to `units`, which holds `a` and `b`.
fn linked_game(app: &tauri::App<MockRuntime>) {
    import(
        app,
        legacy(
            json!([profile(
                P_MAIN,
                "Main",
                &[G_UNITS],
                json!([m("own", true, 1, None)])
            )]),
            json!([group(G_UNITS, "units", &["a", "b"])]),
        ),
    );
}

fn pack(name: &str) -> ModPack {
    ModPack {
        name: name.into(),
        path: format!("/g/data/{name}.pack").into(),
        image: None,
        last_updated: None,
        from_steam_workshop: false,
        dependencies: vec![],
    }
}

/// What the profile shows: `(name, enabled, added_by_user, providing groups)`, with every
/// pack in `installed` on disk.
fn shown(
    app: &tauri::App<MockRuntime>,
    id: Uuid,
    installed: &[&str],
) -> Vec<(String, bool, bool, usize)> {
    let rows = load_game(&mut db(app).conn(), GAME).unwrap();
    let id = id.to_string();
    let packs: Vec<ModPack> = installed.iter().map(|n| pack(n)).collect();
    let members = rows.members.iter().fold(HashMap::new(), |mut acc, (g, p)| {
        acc.entry(g.as_str()).or_insert_with(Vec::new).push(p);
        acc
    });
    let own: Vec<_> = rows
        .mod_rows
        .iter()
        .filter(|r| r.profile_id == id)
        .collect();
    let links: Vec<&str> = rows
        .links
        .iter()
        .filter(|(p, _)| *p == id)
        .map(|(_, g)| g.as_str())
        .collect();
    let dto = crate::dto::profiles::ProfileResponseDto::new(
        rows.profiles.iter().find(|p| p.id == id).unwrap(),
        &own,
        &links,
        &members,
        &packs,
    )
    .unwrap();
    dto.mods
        .into_iter()
        .map(|m| {
            let groups = m.groups.map_or(0, |g| g.len());
            (m.name, m.enabled, m.added_by_user, groups)
        })
        .collect()
}

fn names(shown: &[(String, bool, bool, usize)]) -> Vec<&str> {
    shown.iter().map(|m| m.0.as_str()).collect()
}

fn request(name: &str, enabled: bool) -> ModRequestDto {
    ModRequestDto {
        name: name.into(),
        enabled,
        order: None,
    }
}

#[test]
fn import_repairs_what_the_schema_forbids() {
    let app = app();
    let mut store = legacy(
        json!([
            profile(
                P_MAIN,
                "Main",
                &[G_UNITS, G_UNITS, Uuid::from_u128(0xDEAD)],
                json!([
                    m("a", true, 1, Some(&[G_UNITS])),
                    m("own", true, 2, None),
                    m("own", false, 3, None)
                ])
            ),
            profile(P_ALT, "Main", &[], json!([])),
            profile(P_ALT, "Repeated id", &[], json!([])),
        ]),
        json!([
            group(G_UNITS, "units", &["a", "a"]),
            group(G_MAPS, "units", &[])
        ]),
    );
    store["modCustomNames"] = json!({ "a": "Alpha", "gone": "Uninstalled" });
    import(&app, store);

    let rows = load_game(&mut db(&app).conn(), GAME).unwrap();
    let profile_names: Vec<_> = rows.profiles.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(profile_names, ["Main", "Main (2)"]);
    let group_names: Vec<_> = rows.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(group_names, ["units", "units (2)"]);
    assert_eq!(rows.links.len(), 1, "repeated and unknown links dropped");
    assert_eq!(rows.members.len(), 1, "repeated member dropped");
    assert!(rows.profiles[0].is_default);
    assert_eq!(rows.custom_names["gone"], "Uninstalled");

    let main = shown(&app, P_MAIN, &["a", "own"]);
    assert_eq!(
        main,
        [("a".into(), true, false, 1), ("own".into(), true, true, 0)],
        "first copy of a repeated mod wins; groups: null means added by the user"
    );
}

#[test]
fn import_drops_group_mods_no_linked_group_provides() {
    let app = app();
    import(
        &app,
        legacy(
            json!([profile(
                P_MAIN,
                "Main",
                &[],
                json!([
                    m("stale", true, 1, Some(&[G_UNITS])),
                    m("empty", true, 2, Some(&[]))
                ])
            )]),
            json!([group(G_UNITS, "units", &["stale"])]),
        ),
    );
    assert_eq!(names(&shown(&app, P_MAIN, &["stale", "empty"])), ["empty"]);
}

#[test]
fn linking_shows_installed_group_mods_off_and_unlinking_prunes_them() {
    let app = app();
    linked_game(&app);
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"]),
        [("a".into(), false, false, 1), ("own".into(), true, true, 0)],
        "b isn't installed"
    );

    // Saving the list stores `a`'s state as a provided row.
    profile_cmds::set_profile_mods(
        db(&app),
        P_MAIN,
        vec![request("a", true), request("own", true)],
    )
    .unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"])[0],
        ("a".into(), true, false, 1)
    );

    group_cmds::remove_group_profile(db(&app), G_UNITS, P_MAIN).unwrap();
    assert_eq!(names(&shown(&app, P_MAIN, &["a", "own"])), ["own"]);

    group_cmds::add_group_profile(db(&app), G_UNITS, P_MAIN).unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"])[0],
        ("a".into(), false, false, 1),
        "state isn't kept across an unlink"
    );
}

#[test]
fn removing_members_or_the_group_prunes_only_what_it_provided() {
    let app = app();
    linked_game(&app);
    profile_cmds::set_profile_mods(
        db(&app),
        P_MAIN,
        vec![request("a", true), request("b", true), request("own", true)],
    )
    .unwrap();

    group_cmds::set_group_mods(db(&app), G_UNITS, vec!["b".into(), "own".into()]).unwrap();
    assert_eq!(
        names(&shown(&app, P_MAIN, &["a", "b", "own"])),
        ["b", "own"]
    );

    group_cmds::delete_group(db(&app), G_UNITS).unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "b", "own"]),
        [("own".into(), true, true, 0)],
        "the user-added mod stays though the group listed it"
    );
}

#[test]
fn set_profile_mods_keeps_existing_flags_and_derives_new_ones() {
    let app = app();
    linked_game(&app);
    profile_cmds::set_profile_mods(
        db(&app),
        P_MAIN,
        vec![request("a", true), request("new", true)],
    )
    .unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "new", "own"]),
        [("a".into(), true, false, 1), ("new".into(), true, true, 0)],
        "own was left out, new is the user's, a is the group's"
    );

    group_cmds::set_groups_profile(db(&app), P_MAIN, vec![]).unwrap();
    assert_eq!(names(&shown(&app, P_MAIN, &["a", "new"])), ["new"]);
}

#[test]
fn custom_names_are_shared_by_profiles_and_groups() {
    let app = app();
    linked_game(&app);
    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some("  Alpha ".into())).unwrap();
    profile_cmds::rename_mod(db(&app), GAME, "own".into(), Some("Mine".into())).unwrap();

    let rows = load_game(&mut db(&app).conn(), GAME).unwrap();
    let member = rows.members.iter().find(|(_, p)| p.name == "a").unwrap();
    assert_eq!(member.1.custom_name.as_deref(), Some("Alpha"));
    assert_eq!(rows.mod_rows[0].pack.custom_name.as_deref(), Some("Mine"));

    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some(" ".into())).unwrap();
    let rows = load_game(&mut db(&app).conn(), GAME).unwrap();
    assert!(
        !rows.custom_names.contains_key("a"),
        "a blank name clears it"
    );
}

#[test]
fn one_default_profile_per_game() {
    let app = app();
    linked_game(&app);
    let alt = profile_cmds::create_profile(
        db(&app),
        ProfileRequestDto {
            id: Some(P_ALT),
            game_id: GAME,
            name: "Alt".into(),
            default: Some(true),
            manual_mode: None,
            groups: vec![G_UNITS],
            mods: vec![request("x", true)],
        },
    )
    .unwrap();
    assert_eq!(alt, P_ALT);

    let defaults = |app: &tauri::App<MockRuntime>| -> Vec<String> {
        let rows = load_game(&mut db(app).conn(), GAME).unwrap();
        rows.profiles
            .into_iter()
            .filter(|p| p.is_default)
            .map(|p| p.name)
            .collect()
    };
    assert_eq!(defaults(&app), ["Alt"]);

    super::games::set_default_profile(db(&app), P_MAIN).unwrap();
    assert_eq!(defaults(&app), ["Main"]);

    profile_cmds::delete_profile(db(&app), P_MAIN).unwrap();
    assert!(defaults(&app).is_empty());
}

#[test]
fn going_manual_stores_the_automatic_order() {
    let app = app();
    linked_game(&app);
    profile_cmds::set_profile_mods(
        db(&app),
        P_MAIN,
        vec![
            request("zeta", true),
            request("Alpha", true),
            request("mid", true),
        ],
    )
    .unwrap();

    profile_cmds::toggle_manual_mode(db(&app), P_MAIN).unwrap();
    assert_eq!(
        names(&shown(&app, P_MAIN, &["zeta", "Alpha", "mid"])),
        ["Alpha", "mid", "zeta"]
    );
}

#[test]
fn taken_names_conflict_and_missing_rows_are_not_found() {
    let app = app();
    linked_game(&app);
    let taken = group_cmds::create_group(
        db(&app),
        crate::dto::groups::GroupRequestDto {
            id: None,
            name: "units".into(),
            mods: vec![],
            game_id: GAME,
        },
    );
    assert!(matches!(
        taken,
        Err(AppError {
            code: ErrorCode::Conflict,
            ..
        })
    ));
    assert!(matches!(
        profile_cmds::rename_profile(db(&app), P_ALT, "x".into()),
        Err(AppError {
            code: ErrorCode::NotFound,
            ..
        })
    ));
    assert!(matches!(
        group_cmds::delete_group(db(&app), G_MAPS),
        Err(AppError {
            code: ErrorCode::NotFound,
            ..
        })
    ));
}

#[test]
fn linking_a_group_outside_the_profiles_game_is_not_found() {
    let app = app();
    linked_game(&app);
    let unknown = Uuid::from_u128(0xFF);
    assert!(matches!(
        group_cmds::add_group_profile(db(&app), unknown, P_MAIN),
        Err(AppError {
            code: ErrorCode::NotFound,
            ..
        })
    ));
    assert!(matches!(
        group_cmds::set_groups_profile(db(&app), P_MAIN, vec![G_UNITS, unknown]),
        Err(AppError {
            code: ErrorCode::NotFound,
            ..
        })
    ));
}
