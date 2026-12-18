//! Command behaviour on an in-memory database with the real migration. Games are set up
//! through the legacy import, which doubles as its test fixture.

use super::{groups as group_cmds, profiles as profile_cmds};
use crate::{
    db::{Db, schema::mods},
    dto::{
        games::GameResponseDto,
        mods::ModRequestDto,
        profiles::{ProfileRequestDto, ProfileSaveDto},
    },
    mods::{installed::InstalledPacks, pack::ModPack},
    stores::{
        games::{load_game, load_profile},
        import,
    },
    supported_games::SupportedGames,
    utils::{AppError, ErrorCode},
};
use diesel::prelude::*;
use serde_json::{Value, json};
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
    app.manage(InstalledPacks::default());
    app
}

fn db(app: &tauri::App<MockRuntime>) -> tauri::State<'_, Db> {
    app.state::<Db>()
}

fn installed(app: &tauri::App<MockRuntime>) -> tauri::State<'_, InstalledPacks> {
    app.state::<InstalledPacks>()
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

/// Mark exactly these packs as installed, as a folder scan would.
fn install(app: &tauri::App<MockRuntime>, names: &[&str]) {
    let packs: Vec<ModPack> = names.iter().map(|n| pack(n)).collect();
    installed(app).set(&GAME.to_string(), packs);
}

/// What the profile shows: `(name, enabled, added_by_user, providing groups)`, with every
/// pack in `installed` on disk.
fn shown(
    app: &tauri::App<MockRuntime>,
    id: Uuid,
    installed: &[&str],
) -> Vec<(String, bool, bool, usize)> {
    install(app, installed);
    profile_cmds::get_profile(db(app), self::installed(app), id)
        .unwrap()
        .mods
        .into_iter()
        .map(|m| {
            let groups = m.groups.map_or(0, |g| g.len());
            (m.name, m.enabled, m.added_by_user, groups)
        })
        .collect()
}

fn game(app: &tauri::App<MockRuntime>) -> GameResponseDto {
    let packs = installed(app).get(&GAME.to_string());
    GameResponseDto::new(load_game(&mut db(app).conn(), GAME).unwrap(), None, &packs).unwrap()
}

fn custom_name(app: &tauri::App<MockRuntime>, name: &str) -> Option<String> {
    mods::table
        .filter(mods::name.eq(name))
        .select(mods::custom_name)
        .first(&mut *db(app).conn())
        .unwrap()
}

fn save(
    app: &tauri::App<MockRuntime>,
    id: Uuid,
    manual_mode: Option<bool>,
    groups: Option<Vec<Uuid>>,
    mods: Vec<ModRequestDto>,
) -> Result<(), AppError> {
    profile_cmds::save_profile(
        db(app),
        installed(app),
        id,
        ProfileSaveDto {
            manual_mode,
            groups,
            mods,
        },
    )
    .map(|_| ())
}

fn set_profile_mods(
    app: &tauri::App<MockRuntime>,
    id: Uuid,
    mods: Vec<ModRequestDto>,
) -> Result<(), AppError> {
    save(app, id, None, None, mods)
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
    assert_eq!(custom_name(&app, "gone").as_deref(), Some("Uninstalled"));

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
    set_profile_mods(&app, P_MAIN, vec![request("a", true), request("own", true)]).unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"])[0],
        ("a".into(), true, false, 1)
    );

    group_cmds::remove_group_profile(db(&app), G_UNITS, P_MAIN, false).unwrap();
    assert_eq!(names(&shown(&app, P_MAIN, &["a", "own"])), ["own"]);

    group_cmds::add_group_profile(db(&app), G_UNITS, P_MAIN).unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"])[0],
        ("a".into(), false, false, 1),
        "state isn't kept across an unlink"
    );
}

#[test]
fn unlinking_can_keep_the_group_mods_as_the_profiles_own() {
    let app = app();
    linked_game(&app);
    set_profile_mods(&app, P_MAIN, vec![request("a", true), request("own", true)]).unwrap();

    group_cmds::remove_group_profile(db(&app), G_UNITS, P_MAIN, true).unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"]),
        [("a".into(), true, true, 0), ("own".into(), true, true, 0)],
        "a stays, keeps its state and is now added by the user"
    );
}

#[test]
fn removing_members_or_the_group_prunes_only_what_it_provided() {
    let app = app();
    linked_game(&app);
    set_profile_mods(
        &app,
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
    set_profile_mods(&app, P_MAIN, vec![request("a", true), request("new", true)]).unwrap();
    assert_eq!(
        shown(&app, P_MAIN, &["a", "new", "own"]),
        [("a".into(), true, false, 1), ("new".into(), true, true, 0)],
        "own was left out, new is the user's, a is the group's"
    );

    // The draft drops what the unlinked group provided before saving.
    save(&app, P_MAIN, None, Some(vec![]), vec![request("new", true)]).unwrap();
    assert_eq!(names(&shown(&app, P_MAIN, &["a", "new"])), ["new"]);
}

#[test]
fn custom_names_are_shared_by_profiles_and_groups() {
    let app = app();
    linked_game(&app);
    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some("  Alpha ".into())).unwrap();
    profile_cmds::rename_mod(db(&app), GAME, "own".into(), Some("Mine".into())).unwrap();

    let rows = load_profile(&mut db(&app).conn(), &P_MAIN.to_string()).unwrap();
    let member = rows.members.iter().find(|(_, p)| p.name == "a").unwrap();
    assert_eq!(member.1.custom_name.as_deref(), Some("Alpha"));
    assert_eq!(rows.mod_rows[0].pack.custom_name.as_deref(), Some("Mine"));

    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some(" ".into())).unwrap();
    assert_eq!(custom_name(&app, "a"), None, "a blank name clears it");
}

#[test]
fn one_default_profile_per_game() {
    let app = app();
    linked_game(&app);
    let alt = profile_cmds::create_profile(
        db(&app),
        installed(&app),
        ProfileRequestDto {
            id: Some(P_ALT),
            game_id: GAME,
            name: "Alt".into(),
            default: Some(true),
            manual_mode: None,
            groups: vec![G_UNITS],
            mods: vec![request("x", true)],
            copy_from: None,
        },
    )
    .unwrap();
    assert_eq!(alt.id, P_ALT);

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
fn manual_mode_keeps_the_saved_order_and_automatic_sorts_by_name() {
    let app = app();
    linked_game(&app);
    let mods = || {
        vec![
            request("zeta", true),
            request("Alpha", true),
            request("mid", true),
        ]
    };

    save(&app, P_MAIN, Some(true), None, mods()).unwrap();
    assert_eq!(
        names(&shown(&app, P_MAIN, &["zeta", "Alpha", "mid"])),
        ["zeta", "Alpha", "mid"]
    );

    save(&app, P_MAIN, Some(false), None, mods()).unwrap();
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
            profiles: vec![],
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
    let before = shown(&app, P_MAIN, &["a", "own"]);
    assert!(matches!(
        save(
            &app,
            P_MAIN,
            Some(true),
            Some(vec![G_UNITS, unknown]),
            vec![request("own", false)]
        ),
        Err(AppError {
            code: ErrorCode::NotFound,
            ..
        })
    ));
    assert_eq!(
        shown(&app, P_MAIN, &["a", "own"]),
        before,
        "a failed save changes nothing"
    );
}

#[test]
fn installed_packs_follow_the_last_scan_and_keep_names() {
    let app = app();
    linked_game(&app);
    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some("Alpha".into())).unwrap();
    install(&app, &["a", "own"]);
    let packs = |app: &tauri::App<MockRuntime>| -> Vec<String> {
        super::games::get_packs(installed(app), GAME)
            .into_iter()
            .map(|p| p.name)
            .collect()
    };
    assert_eq!(packs(&app), ["a", "own"]);

    install(&app, &["own"]);
    assert_eq!(packs(&app), ["own"]);
    assert_eq!(custom_name(&app, "a").as_deref(), Some("Alpha"));
    assert_eq!(
        shown(&app, P_MAIN, &["own"]),
        [("own".into(), true, true, 0)],
        "an uninstalled group mod without a row isn't shown"
    );
}

#[test]
fn summaries_count_what_each_profile_shows() {
    let app = app();
    linked_game(&app);
    install(&app, &["a", "own"]);
    let main = game(&app).profiles.remove(0);
    assert_eq!(
        main.mods.len(),
        2,
        "own, and a provided by units; b isn't installed"
    );
    assert_eq!(main.enabled_count, 1);

    set_profile_mods(&app, P_MAIN, vec![request("a", true), request("own", true)]).unwrap();
    install(&app, &["a"]);
    let main = game(&app).profiles.remove(0);
    assert_eq!(main.enabled_count, 1, "own is on but no longer installed");
}

#[test]
fn creating_a_profile_can_copy_another() {
    let app = app();
    linked_game(&app);
    set_profile_mods(
        &app,
        P_MAIN,
        vec![request("a", true), request("own", false)],
    )
    .unwrap();
    let copy = profile_cmds::create_profile(
        db(&app),
        installed(&app),
        ProfileRequestDto {
            id: Some(P_ALT),
            game_id: GAME,
            name: "Copy".into(),
            default: None,
            manual_mode: None,
            groups: vec![],
            mods: vec![],
            copy_from: Some(P_MAIN),
        },
    )
    .unwrap();
    assert_eq!(copy.groups, [G_UNITS]);
    assert_eq!(
        shown(&app, P_ALT, &["a", "own"]),
        shown(&app, P_MAIN, &["a", "own"])
    );
}

#[test]
fn a_new_group_links_the_given_profiles() {
    let app = app();
    linked_game(&app);
    let group = group_cmds::create_group(
        db(&app),
        crate::dto::groups::GroupRequestDto {
            id: Some(G_MAPS),
            name: "maps".into(),
            mods: vec!["map".into()],
            game_id: GAME,
            profiles: vec![P_MAIN],
        },
    )
    .unwrap();
    assert_eq!(group, G_MAPS);
    assert_eq!(game(&app).profiles[0].groups, [G_UNITS, G_MAPS]);
}

mod sharing;
