use crate::{
    commands::helpers::get_game_response_from_store,
    defaults::games::{DefaultGameInfo, SUPPORTED_GAMES},
    dto::games::{GameRequestDto, GameResponseDto},
    join_path,
    launchers::{self, GameManager},
    mods,
    state::{AppState, GameStatus, State},
    stores::games::GameStore,
    supported_games::SupportedGames,
    utils::AppError,
};

use std::path::PathBuf;
use std::time::{Duration, Instant};

use tauri::{Manager, async_runtime::Mutex};

/// How often the status watcher checks the game process.
const STATUS_POLL: Duration = Duration::from_secs(2);
/// How long the game may take to show up as a process before we give up on it.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

#[tauri::command]

pub fn check_path_exists(path: &str) -> bool {
    let exists = std::path::Path::new(path).exists();

    log::trace!("check_path_exists('{}') = {}", path, exists);

    exists
}

#[tauri::command]

pub fn get_supported_games() -> Vec<SupportedGames> {
    SUPPORTED_GAMES.iter().map(|game| game.game_id).collect()
}

#[tauri::command]
pub fn get_installed_games(app_handle: tauri::AppHandle) -> Result<Vec<SupportedGames>, AppError> {
    let steam_config = crate::utils::steam::SteamConfig::from_app_handle(&app_handle)?;

    Ok(SUPPORTED_GAMES
        .iter()
        .filter(|game| {
            game.get_game_path(&steam_config)
                .is_some_and(|path| path.exists())
        })
        .map(|game| game.game_id)
        .collect())
}

#[tauri::command]

pub fn get_saves(game_id: SupportedGames) -> Result<Vec<String>, AppError> {
    let game_info = DefaultGameInfo::find_by_id(game_id)
        .ok_or_else(|| AppError::not_found(format!("Unsupported game {game_id}")))?;

    let saves_path = PathBuf::from(&game_info.saves_path);

    if !saves_path.exists() {
        log::warn!(
            "get_saves: path does not exist for game {:?}: {}",
            game_id,
            saves_path.display()
        );

        return Err(AppError::not_found(format!(
            "Saves folder not found: {}",
            saves_path.display()
        )));
    }

    let entries = std::fs::read_dir(&saves_path)
        .map_err(|e| {
            AppError::internal(format!(
                "Failed to read saves directory {}: {e}",
                saves_path.display()
            ))
        })?
        .filter_map(|entry| {
            entry.ok().and_then(|e| {
                if e.path().is_file() {
                    e.file_name().into_string().ok()
                } else {
                    None
                }
            })
        })
        .collect();

    Ok(entries)
}

#[tauri::command]

pub async fn stop_game<'a>(
    app_handler: tauri::AppHandle,
    state: AppState<'a>,
) -> Result<(), AppError> {
    log::info!("stop_game requested");

    let mut local_state = state.lock().await;
    local_state.run_id += 1;
    local_state.set_game_status(&app_handler, GameStatus::Idle);

    let Some(mut runner) = local_state.game_runner.take() else {
        return Err(AppError::internal("stop_game: no game runner active"));
    };

    runner
        .kill_game()
        .map_err(|e| AppError::internal(format!("Failed to stop the game: {e}")))?;

    log::info!("stop_game: game process stopped");

    Ok(())
}

#[tauri::command]

pub async fn start_game<'a>(
    app_handler: tauri::AppHandle,

    state: AppState<'a>,

    game_id: SupportedGames,

    profile_id: uuid::Uuid,

    save_name: Option<String>,
) -> Result<(), AppError> {
    log::info!(
        "start_game: game={:?}, profile={}, save_name={:?}",
        game_id,
        profile_id,
        save_name
    );

    // Scanning mods, writing used_mods.txt, setting up the launcher (which may download
    // umu-launcher) and starting Steam all block, so they run off the async runtime.
    let app = app_handler.clone();
    let runner = tauri::async_runtime::spawn_blocking(move || {
        prepare_and_launch(&app, game_id, profile_id, save_name.as_deref())
    })
    .await
    .map_err(|e| AppError::internal(format!("start_game task failed: {e}")))??;

    let mut state = state.lock().await;

    state.game_runner = Some(runner);
    state.run_id += 1;
    state.set_game_status(&app_handler, GameStatus::Starting);
    watch_game_status(app_handler.clone(), state.run_id);

    log::info!("start_game: game launched successfully");

    Ok(())
}

fn prepare_and_launch(
    app_handler: &tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
    save_name: Option<&str>,
) -> Result<Box<dyn GameManager>, AppError> {
    let game_store = get_game_response_from_store(app_handler, game_id)?;

    let profile = game_store
        .profiles
        .iter()
        .find(|p| p.id == profile_id)
        .ok_or_else(|| AppError::not_found(format!("Profile {profile_id} not found")))?;

    let GameResponseDto {
        game_path,
        saves_path,
        mods_path,
        workshop_path,
        game_id,
        ..
    } = &game_store;

    log::info!("start_game paths: game_path={}", game_path.display());
    log::info!("start_game paths: mods_path={}", mods_path.display());
    log::info!("start_game paths: workshop_path={:?}", workshop_path);
    log::info!("start_game paths: saves_path={:?}", saves_path);

    let savegame_path = save_name
        .zip(saves_path.as_ref())
        .map(|(name, saves)| saves.join(name))
        .filter(|path| {
            if !path.exists() {
                log::warn!(
                    "Save game '{}' not found in saves directory. Ignoring save name.",
                    path.display()
                );
            }

            path.exists()
        });

    log::info!("start_game: resolved savegame_path={:?}", savegame_path);

    let txt_path = join_path!(game_path, "used_mods.txt");

    if !game_path.exists() {
        return Err(AppError::internal(format!(
            "The game folder doesn't exist: {}",
            game_path.display()
        )));
    }

    let mod_writer =
        mods::writer::ModWriter::new(*game_id, &profile.mods, mods_path, workshop_path);

    let mut runner = launchers::create(app_handler, *game_id, game_path)
        .map_err(|e| AppError::internal(format!("Couldn't set up the launcher: {e}")))?;

    if runner.uses_mods_file() {
        log::info!("start_game: writing mods to {}", txt_path.display());

        mod_writer.write(txt_path.clone()).map_err(|e| {
            AppError::internal(format!(
                "Couldn't write the mod list to {}: {e}",
                txt_path.display()
            ))
        })?;
    }

    runner
        .launch_game(
            *game_id,
            game_path,
            savegame_path.as_ref(),
            mod_writer.mods(),
        )
        .map_err(|e| AppError::internal(format!("Failed to launch the game: {e}")))?;

    Ok(runner)
}

#[tauri::command]
pub async fn get_game_status<'a>(state: AppState<'a>) -> Result<GameStatus, AppError> {
    Ok(state.lock().await.game_status)
}

/// Follows the launched game's process: `starting` until it shows up, `running` while it
/// lives, then `idle` once it exits (or never appeared within `STARTUP_TIMEOUT`).
fn watch_game_status(app_handle: tauri::AppHandle, run_id: u64) {
    std::thread::spawn(move || {
        let started = Instant::now();
        let mut seen = false;

        loop {
            std::thread::sleep(STATUS_POLL);

            let state = app_handle.state::<Mutex<State>>();
            let mut state = state.blocking_lock();
            if state.run_id != run_id {
                return;
            }

            let running = state
                .game_runner
                .as_ref()
                .is_some_and(|runner| runner.is_running());

            if running && !seen {
                seen = true;
                state.set_game_status(&app_handle, GameStatus::Running);
            } else if !running && (seen || started.elapsed() > STARTUP_TIMEOUT) {
                log::info!("Game process gone, marking the game as stopped");
                state.game_runner = None;
                state.set_game_status(&app_handle, GameStatus::Idle);
                return;
            }
        }
    });
}

/// Getting a game also (re)starts its folder watchers.
#[tauri::command]
pub async fn get_game(
    app_handle: tauri::AppHandle,
    app_state: AppState<'_>,
    game_id: SupportedGames,
) -> Result<GameResponseDto, AppError> {
    log::debug!("get_game: {:?}", game_id);

    // Best-effort: fill in real Workshop titles for unnamed workshop mods in the
    // background. We don't await it because it may need to cold-start Steam and wait
    // for its API to come up; blocking here would freeze the mod list. When names are
    // fetched it persists them and emits `refresh_game`, prompting the UI to reload.
    let enrich_handle = app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::utils::steam::enrich_missing_workshop_names(&enrich_handle, game_id);
    });

    // Scans mods and saves: blocking work.
    let response_handle = app_handle.clone();
    let game_response = tauri::async_runtime::spawn_blocking(move || {
        get_game_response_from_store(&response_handle, game_id)
    })
    .await
    .map_err(|e| AppError::internal(format!("get_game task failed: {e}")))??;

    start_game_watchers(
        app_state,
        game_response.mods_path.clone(),
        &game_response.workshop_path,
        &game_response.saves_path,
    )
    .await;

    Ok(game_response)
}

#[tauri::command]

pub async fn update_game(
    app_handle: tauri::AppHandle,

    app_state: AppState<'_>,

    game_id: SupportedGames,

    payload: GameRequestDto,
) -> Result<(), AppError> {
    log::debug!(
        "update_game: {:?}, game_path={}, mods_path={}",
        game_id,
        payload.game_path.display(),
        payload.mods_path.display()
    );

    let steam_config = crate::utils::steam::SteamConfig::from_app_handle(&app_handle)?;

    let g = GameStore::get(&app_handle, game_id, move |game| {
        game.saves_path = payload.saves_path;

        game.mods_path = payload.mods_path;

        game.game_path = payload.game_path;

        Ok(GameResponseDto::from_store(game.clone(), &steam_config))
    })
    .await?;

    start_game_watchers(app_state, g.mods_path, &g.workshop_path, &g.saves_path).await;

    Ok(())
}

async fn start_game_watchers(
    app_state: AppState<'_>,

    mods_folder: PathBuf,

    workshop_folder: &Option<PathBuf>,

    saves_folder: &Option<PathBuf>,
) {
    log::info!(
        "start_game_watchers: mods={}, workshop={:?}, saves={:?}",
        mods_folder.display(),
        workshop_folder,
        saves_folder
    );

    let mut folders = vec![mods_folder];

    if let Some(saves) = saves_folder {
        folders.push(saves.clone());
    }

    if let Some(workshop) = workshop_folder {
        folders.push(workshop.clone());
    }

    let mut state = app_state.lock().await;

    state.folder_watcher.set_watchers(&folders);
}

#[tauri::command]

pub async fn set_default_profile(
    app_handle: tauri::AppHandle,

    game_id: SupportedGames,

    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    GameStore::get(&app_handle, game_id, move |game| {
        if game.default_profile == Some(profile_id) {
            return Ok(());
        }

        if !game.profiles.iter().any(|p| p.id == profile_id) {
            return Err(AppError::not_found(format!(
                "Profile {profile_id} not found"
            )));
        }

        game.default_profile = Some(profile_id);

        Ok(())
    })
    .await
}
