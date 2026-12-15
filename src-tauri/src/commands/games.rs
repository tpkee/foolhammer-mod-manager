use crate::{
    db::{
        self, Db,
        models::Game,
        schema::games,
    },
    defaults::games::SUPPORTED_GAMES,
    dto::{
        games::{GameRequestDto, GameResponseDto},
        packs::PackResponseDto,
        profiles::ProfileResponseDto,
        saves::SaveResponseDto,
    },
    join_path,
    launchers::{self, GameManager},
    mods::installed::InstalledPacks,
    state::{AppState, GameStatus, State, WatchedGame},
    stores,
    supported_games::SupportedGames,
    utils::{AppError, steam::SteamConfig},
};
use diesel::prelude::*;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tauri::{Manager, async_runtime::Mutex};

/// How often the status watcher checks the game process.
const STATUS_POLL: Duration = Duration::from_secs(2);
/// How long the game may take to show up as a process before we give up on it.
const STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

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

pub async fn stop_game<'a>(
    app_handler: tauri::AppHandle,
    state: AppState<'a>,
) -> Result<(), AppError> {
    log::info!("stop_game requested");

    let mut local_state = state.lock().await;

    let Some(runner) = local_state.game_runner.as_mut() else {
        return Err(AppError::conflict(
            if local_state.game_status == GameStatus::Starting {
                "The game is still being set up, try again in a moment"
            } else {
                "No game is running"
            },
        ));
    };

    // Nothing left to kill (it exited and the status watcher hasn't noticed yet).
    if runner.is_running() || runner.is_launching() {
        // Keep the runner and status if this fails, so the UI still shows the game and
        // Stop can be retried.
        runner
            .kill_game()
            .map_err(|e| AppError::internal(format!("Failed to stop the game: {e}")))?;
    }

    local_state.game_runner = None;
    local_state.run_id += 1;
    local_state.set_game_status(&app_handler, GameStatus::Idle);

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

    // Claim the launch before the slow part, so a second click can't start (and orphan)
    // another instance.
    let run_id = {
        let mut state = state.lock().await;
        if state.game_status != GameStatus::Idle || state.game_runner.is_some() {
            return Err(AppError::conflict(
                "The game is already starting or running",
            ));
        }
        state.run_id += 1;
        state.set_game_status(&app_handler, GameStatus::Starting);
        state.run_id
    };

    // Scanning mods, writing used_mods.txt, setting up the launcher (which may download
    // umu-launcher) and starting Steam all block, so they run off the async runtime.
    let app = app_handler.clone();
    let launched = tauri::async_runtime::spawn_blocking(move || {
        prepare_and_launch(&app, game_id, profile_id, save_name.as_deref())
    })
    .await
    .map_err(|e| AppError::internal(format!("start_game task failed: {e}")))
    .and_then(|result| result);

    let mut state = state.lock().await;

    let runner = match launched {
        Ok(runner) => runner,
        Err(e) => {
            if state.run_id == run_id {
                state.set_game_status(&app_handler, GameStatus::Idle);
            }
            return Err(e);
        }
    };

    state.game_runner = Some(runner);
    watch_game_status(app_handler.clone(), run_id);

    log::info!("start_game: game launched successfully");

    Ok(())
}

fn prepare_and_launch(
    app_handler: &tauri::AppHandle,
    game_id: SupportedGames,
    profile_id: uuid::Uuid,
    save_name: Option<&str>,
) -> Result<Box<dyn GameManager>, AppError> {
    let (game, profile) = {
        let db = app_handler.state::<Db>();
        let mut conn = db.conn();
        let game: Game = games::table
            .find(game_id.to_string())
            .select(Game::as_select())
            .first(&mut *conn)?;
        let rows = stores::games::load_profile(&mut conn, &profile_id.to_string())?;
        if rows.profile.game_id != game.id {
            return Err(AppError::not_found(format!(
                "Profile {profile_id} doesn't belong to game {game_id}"
            )));
        }
        let installed = app_handler.state::<InstalledPacks>();
        if !installed.is_scanned(&game.id) {
            drop(conn);
            stores::games::refresh_packs(app_handler, &db, game_id)?;
        }
        (
            game,
            ProfileResponseDto::new(&rows, &installed.get(&rows.profile.game_id))?,
        )
    };

    let game_path = PathBuf::from(game.game_path);
    let saves_path = game.saves_path.map(PathBuf::from);
    let mods_path = PathBuf::from(game.mods_path);
    let workshop_path =
        SteamConfig::from_app_handle(app_handler)?.retrieve_steam_workshop_path(game_id);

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

    let txt_path = join_path!(&game_path, "used_mods.txt");

    if !game_path.exists() {
        return Err(AppError::internal(format!(
            "The game folder doesn't exist: {}",
            game_path.display()
        )));
    }

    let mod_writer =
        crate::mods::writer::ModWriter::new(game_id, &profile.mods, &mods_path, &workshop_path);

    let mut runner = launchers::create(app_handler, game_id, &game_path)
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
            game_id,
            &game_path,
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
/// lives, then `idle` once it exits. If it never appears, it's given up on once the
/// launcher process is done and `STARTUP_TIMEOUT` has passed.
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

            let Some(runner) = state.game_runner.as_ref() else {
                return;
            };
            let running = runner.is_running();
            // umu-run's first start downloads the Steam runtime, which can take far
            // longer than the timeout; the game may still come up while it works.
            let launching = !running && runner.is_launching();

            if running && !seen {
                seen = true;
                state.set_game_status(&app_handle, GameStatus::Running);
            } else if !running && (seen || (!launching && started.elapsed() > STARTUP_TIMEOUT)) {
                log::info!("Game process gone, marking the game as stopped");
                state.game_runner = None;
                state.set_game_status(&app_handle, GameStatus::Idle);
                return;
            }
        }
    });
}

/// Opening a game stores it on first access, scans its mod folders, (re)starts its folder
/// watchers and looks up missing Workshop names in the background. Call it when the game is
/// selected; `get_game` reads it again afterwards.
#[tauri::command]
pub async fn open_game(
    app_handle: tauri::AppHandle,
    app_state: AppState<'_>,
    game_id: SupportedGames,
) -> Result<GameResponseDto, AppError> {
    log::debug!("open_game: {:?}", game_id);

    // Detecting a new game and scanning its mods: blocking work.
    let handle = app_handle.clone();
    let game = tauri::async_runtime::spawn_blocking(move || {
        let db = handle.state::<Db>();
        stores::games::ensure_game(&handle, &db, game_id)?;
        stores::games::refresh_packs(&handle, &db, game_id)?;
        read_game(&handle, &db, game_id)
    })
    .await
    .map_err(|e| AppError::internal(format!("open_game task failed: {e}")))??;

    // Best-effort: fill in real Workshop titles for unnamed workshop mods in the
    // background, now that the game is stored. We don't wait for it because it may need
    // to cold-start Steam and wait for its API to come up; blocking here would freeze the
    // mod list. When names are fetched it persists them and emits `game_changed`.
    let enrich_handle = app_handle.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::utils::steam::enrich_missing_workshop_names(&enrich_handle, game_id);
    });

    start_game_watchers(app_state, &game).await;

    Ok(game)
}

#[tauri::command(async)]
pub fn get_game(
    app_handle: tauri::AppHandle,
    db: tauri::State<'_, Db>,
    game_id: SupportedGames,
) -> Result<GameResponseDto, AppError> {
    read_game(&app_handle, &db, game_id)
}

#[tauri::command(async)]
pub fn get_packs(
    installed: tauri::State<'_, InstalledPacks>,
    game_id: SupportedGames,
) -> Vec<PackResponseDto> {
    installed
        .get(&game_id.to_string())
        .sorted()
        .into_iter()
        .map(PackResponseDto::from)
        .collect()
}

#[tauri::command(async)]
pub fn get_saves(
    db: tauri::State<'_, Db>,
    game_id: SupportedGames,
) -> Result<Vec<SaveResponseDto>, AppError> {
    let saves_path: Option<String> = games::table
        .find(game_id.to_string())
        .select(games::saves_path)
        .first(&mut *db.conn())?;
    Ok(saves_path
        .map(|path| SaveResponseDto::list(&PathBuf::from(path)))
        .unwrap_or_default())
}

#[tauri::command]
pub async fn update_game(
    app_handle: tauri::AppHandle,
    app_state: AppState<'_>,
    game_id: SupportedGames,
    payload: GameRequestDto,
) -> Result<GameResponseDto, AppError> {
    log::debug!(
        "update_game: {:?}, game_path={}, mods_path={}",
        game_id,
        payload.game_path.display(),
        payload.mods_path.display()
    );

    let handle = app_handle.clone();
    let game = tauri::async_runtime::spawn_blocking(move || {
        let db = handle.state::<Db>();
        // The setup wizard can set paths before the game was ever opened.
        stores::games::ensure_game(&handle, &db, game_id)?;
        diesel::update(games::table.find(game_id.to_string()))
            .set(Game {
                id: game_id.to_string(),
                game_path: db::path_text(&payload.game_path)?,
                saves_path: payload
                    .saves_path
                    .as_deref()
                    .map(db::path_text)
                    .transpose()?,
                mods_path: db::path_text(&payload.mods_path)?,
            })
            .execute(&mut *db.conn())?;
        stores::games::refresh_packs(&handle, &db, game_id)?;
        read_game(&handle, &db, game_id)
    })
    .await
    .map_err(|e| AppError::internal(format!("update_game task failed: {e}")))??;

    start_game_watchers(app_state, &game).await;

    Ok(game)
}

fn read_game(
    app_handle: &tauri::AppHandle,
    db: &Db,
    game_id: SupportedGames,
) -> Result<GameResponseDto, AppError> {
    let rows = stores::games::load_game(&mut db.conn(), game_id)?;
    let workshop_path =
        SteamConfig::from_app_handle(app_handle)?.retrieve_steam_workshop_path(game_id);
    let packs = app_handle
        .state::<InstalledPacks>()
        .get(&game_id.to_string());
    GameResponseDto::new(rows, workshop_path, &packs)
}

async fn start_game_watchers(app_state: AppState<'_>, game: &GameResponseDto) {
    log::info!(
        "start_game_watchers: mods={}, workshop={:?}, saves={:?}",
        game.mods_path.display(),
        game.workshop_path,
        game.saves_path
    );

    let mut folders = vec![game.mods_path.clone()];
    folders.extend(game.saves_path.clone());
    folders.extend(game.workshop_path.clone());

    let mut state = app_state.lock().await;
    state.folder_watcher.set_watchers(&folders);
    state.watched_game = Some(WatchedGame::new(game.game_id, game.saves_path.clone()));
}

#[tauri::command(async)]
pub fn set_default_profile(
    db: tauri::State<'_, Db>,
    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    let conn = &mut *db.conn();
    conn.immediate_transaction(|conn| super::profiles::set_default(conn, &profile_id.to_string()))
}
