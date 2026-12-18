use tauri::{Manager, async_runtime::Mutex};
use tauri_plugin_log::{Target, TargetKind};

pub mod commands;
pub mod db;
pub mod defaults;
pub mod dto;
pub mod events;
pub mod launchers;
pub mod mods;
pub mod state;
pub mod stores;
pub mod supported_games;
pub mod utils;

/// The commands and events the frontend can use, with their TypeScript bindings.
fn specta_builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::<tauri::Wry>::new()
        // One type per DTO: requests and responses never differ in shape
        .disable_serde_phases()
        .commands(tauri_specta::collect_commands![
            commands::games::start_game,
            commands::games::stop_game,
            commands::games::get_game_status,
            commands::games::update_game,
            commands::games::get_supported_games,
            commands::games::get_installed_games,
            commands::games::open_game,
            commands::games::get_game,
            commands::games::get_packs,
            commands::games::get_saves,
            commands::games::set_default_profile,
            commands::profiles::create_profile,
            commands::profiles::rename_profile,
            commands::profiles::rename_mod,
            commands::profiles::delete_profile,
            commands::profiles::get_profile,
            commands::profiles::save_profile,
            commands::settings::get_user_settings,
            commands::settings::set_default_game,
            commands::settings::set_invert_mod_names,
            commands::settings::set_setup_step,
            commands::settings::complete_setup,
            commands::settings::update_settings,
            commands::settings::get_log_directory,
            commands::groups::create_group,
            commands::groups::rename_group,
            commands::groups::delete_group,
            commands::groups::set_group_mods,
            commands::groups::add_group_profile,
            commands::groups::remove_group_profile,
            commands::share::export::preview_export,
            commands::share::export::save_export,
            commands::share::import::read_import,
            commands::share::import::import_profile,
            commands::share::import::import_group,
        ])
        .events(tauri_specta::collect_events![
            events::UpdateUserSettings,
            events::GameChanged,
            state::GameStatus,
        ])
}

/// Writes the frontend bindings to `src/api/generated/bindings.ts`.
pub fn export_bindings() -> Result<(), String> {
    specta_builder()
        .export(
            specta_typescript::Typescript::default(),
            concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../src/api/generated/bindings.ts"
            ),
        )
        .map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let log_level = if cfg!(debug_assertions) {
        log::LevelFilter::Debug
    } else {
        log::LevelFilter::Info
    };

    let builder = specta_builder();
    let invoke_handler = builder.invoke_handler();

    #[cfg(debug_assertions)]
    if let Err(e) = export_bindings() {
        log::error!("Failed to export the TypeScript bindings: {e}");
    }

    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .targets([
                    Target::new(TargetKind::Stdout),
                    Target::new(TargetKind::LogDir {
                        file_name: Some("foolhammer.log".into()),
                    }),
                ])
                .level(log_level)
                .max_file_size(2_000_000)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepAll)
                .timezone_strategy(tauri_plugin_log::TimezoneStrategy::UseLocal)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_store::Builder::default().build())
        .setup(move |app| {
            builder.mount_events(app)?;
            let app_handle = app.handle();

            log::info!("Foolhammer {} starting", app.package_info().version);
            log::info!("OS: {} {}", std::env::consts::OS, std::env::consts::ARCH);
            log::info!(
                "Steam directory: {:?}",
                defaults::system::STEAMDIR_INSTANCE
                    .as_ref()
                    .map(|d| d.path().display().to_string())
            );
            log::info!("Config dir: {:?}", app.path().config_dir());
            log::info!("Log dir: {:?}", app.path().app_log_dir());

            let default_state = state::State::new(app_handle.clone());

            if let Err(e) = stores::settings::SettingsStore::migrate_setup_completed(app_handle) {
                log::error!("Failed to migrate the setup flag: {:?}", e);
            }

            stores::settings::SettingsStore::get_store(app_handle)
                .expect("Failed to build settings store");

            app.manage(Mutex::new(default_state));
            app.manage(mods::installed::InstalledPacks::default());
            match db::Db::open_for_app(app_handle) {
                Ok(db) => {
                    app.manage(db);
                }
                Err(_) => {
                    use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
                    let path = utils::path::generate_store_path(app_handle, "foolhammer.db");
                    let exit_handle = app_handle.clone();
                    app.dialog()
                        .message(format!(
                            "Foolhammer could not open its database at\n{}\n\nCheck that the folder is writable, or move the file aside to start fresh. Details are in the log.",
                            path.display()
                        ))
                        .title("Database error")
                        .kind(MessageDialogKind::Error)
                        .show(move |_| exit_handle.exit(1));
                }
            }

            Ok(())
        })
        .invoke_handler(invoke_handler)
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod bindings {
    /// `cargo test export_bindings` regenerates the frontend bindings.
    #[test]
    fn export_bindings() {
        super::export_bindings().expect("Failed to export the TypeScript bindings");
    }
}
