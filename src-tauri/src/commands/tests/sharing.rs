use super::{
    G_UNITS, GAME, P_MAIN, app, db, game, import, install, installed, legacy, linked_game, pack,
    request, save, shown,
};
use crate::{
    commands::{
        profiles as profile_cmds,
        share::{export as export_cmds, import as import_cmds},
    },
    db::schema::games,
    dto::share::{
        export::{ExportOptions, ExportTarget},
        import::{
            GroupConflict, GroupImportDto, ImportModStatus, ImportPreviewDto, ImportSource,
            ProfileImportDto,
        },
    },
    mods::pack::ModPack,
    utils::{AppError, ErrorCode},
};
use diesel::prelude::*;
use serde_json::{Value, json};
use std::{io::Write, path::PathBuf};
use tauri::test::MockRuntime;
use uuid::Uuid;

type App = tauri::App<MockRuntime>;

const ALL: ExportOptions = ExportOptions {
    order: true,
    disabled: true,
    groups: true,
    names: true,
    packs: false,
};

const NONE: ExportOptions = ExportOptions {
    order: false,
    disabled: false,
    groups: false,
    names: false,
    packs: false,
};

fn export(app: &App, target: ExportTarget, options: ExportOptions) -> (String, Value) {
    let preview = export_cmds::preview_export(db(app), installed(app), target, options).unwrap();
    let value = serde_json::from_str(&preview.contents).unwrap();
    (preview.file_name, value)
}

fn read(app: &App, source: ImportSource) -> Result<ImportPreviewDto, AppError> {
    import_cmds::read_import(db(app), installed(app), GAME, source)
}

fn import_profile(
    app: &App,
    source: ImportSource,
    name: &str,
    keep_missing: bool,
) -> Result<crate::dto::profiles::ProfileResponseDto, AppError> {
    import_cmds::import_profile(
        db(app),
        installed(app),
        GAME,
        ProfileImportDto {
            source,
            name: name.into(),
            keep_missing,
        },
    )
}

fn import_group(
    app: &App,
    source: ImportSource,
    name: &str,
    on_conflict: GroupConflict,
    profiles: Vec<Uuid>,
) -> Result<Uuid, AppError> {
    import_cmds::import_group(
        db(app),
        installed(app),
        GAME,
        GroupImportDto {
            source,
            name: name.into(),
            on_conflict,
            keep_missing: true,
            profiles,
        },
    )
}

fn text(value: &Value) -> ImportSource {
    ImportSource::Text(value.to_string())
}

fn share_file(share_type: &str, name: &str, mods: Value) -> Value {
    json!({
        "format": "foolhammer",
        "version": 1,
        "type": share_type,
        "game": GAME.to_string(),
        "exportedAt": "2026-12-17T00:00:00Z",
        "name": name,
        "mods": mods,
    })
}

fn code<T: std::fmt::Debug>(result: Result<T, AppError>) -> ErrorCode {
    result.unwrap_err().code
}

fn empty_game(app: &App) {
    import(app, legacy(json!([]), json!([])));
}

fn group_names(app: &App) -> Vec<(String, Vec<String>)> {
    game(app)
        .groups
        .into_iter()
        .map(|g| (g.name, g.mods))
        .collect()
}

#[test]
fn a_profile_round_trips_through_its_export() {
    let app = app();
    linked_game(&app);
    install(&app, &["own", "a", "b"]);
    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some("Alpha".into())).unwrap();
    save(
        &app,
        P_MAIN,
        Some(true),
        None,
        vec![
            request("b", true),
            request("own", false),
            request("a", true),
        ],
    )
    .unwrap();

    let (file_name, mut value) = export(&app, ExportTarget::Profile { id: P_MAIN }, ALL);
    assert_eq!(file_name, "main.json");
    assert_eq!(value["type"], "profile");
    assert_eq!(value["loadOrder"], "custom");
    assert_eq!(
        value["mods"],
        json!([
            { "pack": "b.pack", "local": true, "enabled": true, "order": 1 },
            { "pack": "own.pack", "local": true, "enabled": false, "order": 2 },
            { "pack": "a.pack", "local": true, "enabled": true, "order": 3, "displayName": "Alpha" },
        ])
    );
    // Members keep the group's order, which the legacy import fixture leaves arbitrary.
    let mut members: Vec<String> =
        serde_json::from_value(value["groups"][0]["mods"].clone()).unwrap();
    members.sort();
    assert_eq!(value["groups"][0]["name"], "units");
    assert_eq!(value["groups"].as_array().unwrap().len(), 1);
    assert_eq!(members, ["a.pack", "b.pack"]);

    value["groups"][0]["name"] = "UNITS".into();
    let taken = import_profile(&app, text(&value), "main", true);
    assert_eq!(code(taken), ErrorCode::Conflict);
    let copy = import_profile(&app, text(&value), "  Copy ", true).unwrap();
    assert_eq!(copy.name, "Copy");
    assert!(copy.manual_mode);
    assert_eq!(copy.groups, [G_UNITS]);
    assert_eq!(group_names(&app).len(), 1);
    assert_eq!(
        shown(&app, copy.id, &["own", "a", "b"]),
        shown(&app, P_MAIN, &["own", "a", "b"])
    );
}

#[test]
fn export_options_leave_out_what_is_turned_off() {
    let app = app();
    linked_game(&app);
    install(&app, &["own", "a", "b"]);
    profile_cmds::rename_mod(db(&app), GAME, "a".into(), Some("Alpha".into())).unwrap();
    save(
        &app,
        P_MAIN,
        None,
        None,
        vec![request("own", false), request("a", true)],
    )
    .unwrap();

    let (_, value) = export(&app, ExportTarget::Profile { id: P_MAIN }, NONE);
    assert_eq!(value["loadOrder"], "automatic");
    assert!(value.get("groups").is_none());
    assert_eq!(
        value["mods"],
        json!([{ "pack": "a.pack", "local": true, "enabled": true }])
    );

    let imported = import_profile(&app, text(&value), "Plain", true).unwrap();
    assert!(!imported.manual_mode);
    assert!(imported.groups.is_empty());
}

#[test]
fn a_group_exports_its_members_and_imports_merged_or_renamed() {
    let app = app();
    linked_game(&app);
    install(&app, &["a", "b"]);
    let (file_name, value) = export(&app, ExportTarget::Group { id: G_UNITS }, ALL);
    assert_eq!(file_name, "units.json");
    assert_eq!(value["type"], "group");
    assert!(value.get("loadOrder").is_none());
    let mut members: Vec<Value> = serde_json::from_value(value["mods"].clone()).unwrap();
    members.sort_by_key(|m| m["pack"].to_string());
    assert_eq!(
        members,
        [
            json!({ "pack": "a.pack", "local": true }),
            json!({ "pack": "b.pack", "local": true })
        ]
    );

    let file = share_file("group", "Units", json!([{ "pack": "c.pack" }]));
    let preview = read(&app, text(&file)).unwrap();
    assert!(preview.name_taken);
    assert_eq!(preview.alt_name, "Units (2)");
    assert_eq!(preview.mods[0].status, ImportModStatus::LocalMissing);

    let merged = import_group(&app, text(&file), "Units", GroupConflict::Merge, vec![]).unwrap();
    assert_eq!(merged, G_UNITS);
    let renamed = import_group(
        &app,
        text(&file),
        "Units",
        GroupConflict::Rename,
        vec![P_MAIN],
    )
    .unwrap();
    assert_ne!(renamed, G_UNITS);
    let mut groups = group_names(&app);
    groups[0].1.sort();
    assert_eq!(
        groups,
        [
            ("units".into(), vec!["a".into(), "b".into(), "c".into()]),
            ("Units (2)".into(), vec!["c".into()]),
        ]
    );
    assert_eq!(game(&app).profiles[0].groups, [G_UNITS, renamed]);

    let unknown = import_group(
        &app,
        text(&file),
        "Other",
        GroupConflict::Merge,
        vec![Uuid::from_u128(0xFFFF)],
    );
    assert_eq!(code(unknown), ErrorCode::NotFound);
    assert_eq!(group_names(&app).len(), 2);
}

#[test]
fn imports_match_workshop_ids_and_can_leave_missing_mods_out() {
    let app = app();
    empty_game(&app);
    let shop = ModPack {
        path: "/ws/123/shop_renamed.pack".into(),
        from_steam_workshop: true,
        ..pack("shop_renamed")
    };
    installed(&app).set(&GAME.to_string(), vec![pack("own"), shop]);
    let file = share_file(
        "profile",
        "Shared",
        json!([
            { "pack": "own.pack", "local": true },
            { "pack": "shop.pack", "workshopId": "123", "displayName": "Shop" },
            { "pack": "gone.pack", "workshopId": "456" },
            { "pack": "mine.pack", "local": true },
        ]),
    );

    let preview = read(&app, text(&file)).unwrap();
    let rows: Vec<(&str, ImportModStatus)> = preview
        .mods
        .iter()
        .map(|m| (m.name.as_str(), m.status))
        .collect();
    assert_eq!(
        rows,
        [
            ("own", ImportModStatus::Installed),
            ("shop_renamed", ImportModStatus::Installed),
            ("gone", ImportModStatus::NotSubscribed),
            ("mine", ImportModStatus::LocalMissing),
        ]
    );

    let kept = import_profile(&app, text(&file), "Shared", false).unwrap();
    let names: Vec<_> = kept.mods.iter().map(|m| m.name.as_str()).collect();
    assert_eq!(names, ["own", "shop_renamed"]);
    assert_eq!(kept.mods[1].custom_name.as_deref(), Some("Shop"));

    let all = import_profile(&app, text(&file), "Everything", true).unwrap();
    assert_eq!(all.mods.len(), 4);
}

#[test]
fn files_that_are_not_share_files_of_this_game_are_refused() {
    let app = app();
    linked_game(&app);
    let invalid = |value: Value| code(read(&app, text(&value))) == ErrorCode::InvalidInput;
    let good = share_file("profile", "P", json!([]));
    assert!(read(&app, text(&good)).is_ok());
    assert_eq!(
        code(read(&app, ImportSource::Text("{ nope".into()))),
        ErrorCode::InvalidInput
    );
    for (key, bad) in [
        ("format", json!("something-else")),
        ("version", json!(2)),
        ("version", json!(null)),
        ("type", json!("deck")),
        ("game", json!("999")),
        ("mods", json!("not a list")),
    ] {
        let mut file = good.clone();
        file[key] = bad.clone();
        assert!(invalid(file), "{key} = {bad}");
    }

    let group = share_file("group", "G", json!([]));
    assert_eq!(
        code(import_profile(&app, text(&group), "G", true)),
        ErrorCode::InvalidInput
    );
    assert_eq!(
        code(import_group(
            &app,
            text(&good),
            "P",
            GroupConflict::Merge,
            vec![]
        )),
        ErrorCode::InvalidInput
    );
    assert_eq!(
        code(import_profile(&app, text(&good), "   ", true)),
        ErrorCode::InvalidInput
    );
}

struct TempDir(PathBuf);

impl TempDir {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("fh-share-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("data")).unwrap();
        Self(dir)
    }

    fn data(&self) -> PathBuf {
        self.0.join("data")
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Point the game at `dir`'s mods folder, with `own.pack` in it and installed.
fn game_in(app: &App, dir: &TempDir) {
    linked_game(app);
    diesel::update(games::table)
        .set(games::mods_path.eq(dir.data().to_str().unwrap()))
        .execute(&mut *db(app).conn())
        .unwrap();
    let own = dir.data().join("own.pack");
    std::fs::write(&own, "OWN").unwrap();
    installed(app).set(
        &GAME.to_string(),
        vec![ModPack {
            path: own,
            ..pack("own")
        }],
    );
}

#[test]
fn a_zip_bundles_local_packs_and_installs_them_without_overwriting() {
    let app = app();
    let dir = TempDir::new("zip");
    game_in(&app, &dir);
    let options = ExportOptions { packs: true, ..ALL };
    let target = ExportTarget::Profile { id: P_MAIN };
    let preview =
        export_cmds::preview_export(db(&app), installed(&app), target.clone(), options.clone())
            .unwrap();
    assert_eq!(preview.file_name, "main.zip");
    assert_eq!(preview.local_packs, ["own"]);
    let zip = dir.0.join(&preview.file_name);
    export_cmds::save_export(db(&app), installed(&app), target, options, zip.clone()).unwrap();

    std::fs::remove_file(dir.data().join("own.pack")).unwrap();
    installed(&app).set(&GAME.to_string(), vec![]);
    let source = ImportSource::Path(zip.clone());
    let preview = read(&app, source.clone()).unwrap();
    assert_eq!(preview.mods[0].status, ImportModStatus::Bundled);
    assert_eq!(
        serde_json::from_str::<Value>(&preview.contents).unwrap()["name"],
        "Main"
    );

    let imported = import_profile(&app, source.clone(), "Unpacked", false).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.data().join("own.pack")).unwrap(),
        "OWN"
    );
    assert!(
        imported
            .mods
            .iter()
            .any(|m| m.name == "own" && m.can_enable)
    );

    // An existing file is never overwritten.
    std::fs::write(dir.data().join("own.pack"), "MINE").unwrap();
    installed(&app).set(&GAME.to_string(), vec![]);
    import_profile(&app, source, "Again", false).unwrap();
    assert_eq!(
        std::fs::read_to_string(dir.data().join("own.pack")).unwrap(),
        "MINE"
    );
}

#[test]
fn zip_entries_outside_the_packs_folder_are_never_installed() {
    let app = app();
    let dir = TempDir::new("traversal");
    game_in(&app, &dir);
    let zip_path = dir.0.join("evil.zip");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&zip_path).unwrap());
    let options = zip::write::SimpleFileOptions::default();
    let manifest = share_file(
        "profile",
        "Evil",
        json!([{ "pack": "../evil.pack" }, { "pack": "sub/x.pack" }]),
    );
    zip.start_file("manifest.json", options).unwrap();
    zip.write_all(manifest.to_string().as_bytes()).unwrap();
    for entry in [
        "packs/../evil.pack",
        "packs/sub/x.pack",
        "packs/.hidden.pack",
    ] {
        zip.start_file(entry, options).unwrap();
        zip.write_all(b"EVIL").unwrap();
    }
    zip.finish().unwrap();

    let source = ImportSource::Path(zip_path);
    let preview = read(&app, source.clone()).unwrap();
    assert!(
        preview
            .mods
            .iter()
            .all(|m| m.status != ImportModStatus::Bundled)
    );
    import_profile(&app, source, "Evil", true).unwrap();
    assert!(!dir.0.join("evil.pack").exists());
    assert!(!dir.data().join("sub").exists());
    assert!(!dir.data().join(".hidden.pack").exists());
}
