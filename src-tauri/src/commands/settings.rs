use crate::dto::settings::{UpdateUserSettingsDto, UserSettingsResponseDto};
use crate::events::AppEvent;
use crate::stores::StoreDocument;
use crate::stores::settings::{SettingsKey, SettingsStore};
use crate::supported_games::SupportedGames;
use crate::utils::AppError;
use tauri::Emitter;
use tauri::Manager;

#[tauri::command]
pub async fn get_user_settings(
    app_handle: tauri::AppHandle,
) -> Result<UserSettingsResponseDto, AppError> {
    let store = SettingsStore::get_store(&app_handle)?;
    let settings = SettingsStore::read(&store)?;
    Ok(UserSettingsResponseDto::from(&settings))
}

#[tauri::command]
pub async fn set_default_game(
    app_handle: tauri::AppHandle,
    game_id: SupportedGames,
) -> Result<(), AppError> {
    let store = SettingsStore::get_store(&app_handle)?;

    store.set(SettingsKey::DefaultGame, serde_json::json!(game_id));
    store
        .save()
        .map_err(|e| AppError::internal(format!("Failed to save settings: {e}")))?;

    notify_settings_changed(&app_handle);

    Ok(())
}

#[tauri::command]
pub async fn set_invert_mod_names(
    app_handle: tauri::AppHandle,
    invert: bool,
) -> Result<(), AppError> {
    let store = SettingsStore::get_store(&app_handle)?;

    store.set(SettingsKey::InvertModNames, serde_json::json!(invert));
    store
        .save()
        .map_err(|e| AppError::internal(format!("Failed to save settings: {e}")))?;

    notify_settings_changed(&app_handle);

    Ok(())
}

#[tauri::command]
pub async fn set_setup_step(app_handle: tauri::AppHandle, step: u8) -> Result<(), AppError> {
    let store = SettingsStore::get_store(&app_handle)?;

    store.set(SettingsKey::SetupStep, serde_json::json!(step));
    store
        .save()
        .map_err(|e| AppError::internal(format!("Failed to save settings: {e}")))?;

    Ok(())
}

#[tauri::command]
pub async fn complete_setup(app_handle: tauri::AppHandle) -> Result<(), AppError> {
    let store = SettingsStore::get_store(&app_handle)?;

    store.set(SettingsKey::SetupCompleted, serde_json::json!(true));
    store
        .save()
        .map_err(|e| AppError::internal(format!("Failed to save settings: {e}")))?;

    app_handle
        .emit(AppEvent::UpdateUserSettings.into(), ())
        .expect("Failed to emit update_user_settings event");

    Ok(())
}

#[tauri::command]
pub async fn update_settings(
    app_handle: tauri::AppHandle,
    payload: UpdateUserSettingsDto,
) -> Result<(), AppError> {
    log::info!(
        "update_settings: steam_path={:?}, steam_library_path={:?}",
        payload.steam_path,
        payload.steam_library_path
    );

    let store = SettingsStore::get_store(&app_handle)?;

    store.set(
        SettingsKey::SteamPath,
        serde_json::to_value(payload.steam_path)
            .map_err(|e| AppError::internal(format!("Invalid Steam path: {e}")))?,
    );
    store.set(
        SettingsKey::SteamLibraryPath,
        serde_json::to_value(payload.steam_library_path)
            .map_err(|e| AppError::internal(format!("Invalid Steam library path: {e}")))?,
    );
    store
        .save()
        .map_err(|e| AppError::internal(format!("Failed to save settings: {e}")))?;

    notify_settings_changed(&app_handle);

    Ok(())
}

#[tauri::command]
pub fn get_log_directory(app: tauri::AppHandle) -> Result<String, String> {
    app.path()
        .app_log_dir()
        .map(|p| p.display().to_string())
        .map_err(|e| e.to_string())
}

/// Tell the frontend to reload the settings. The change is already saved, so a failed
/// emit is only logged.
fn notify_settings_changed(app_handle: &tauri::AppHandle) {
    if let Err(e) = app_handle.emit(AppEvent::UpdateUserSettings.into(), ()) {
        log::error!("Failed to emit update_user_settings: {e}");
    }
}
