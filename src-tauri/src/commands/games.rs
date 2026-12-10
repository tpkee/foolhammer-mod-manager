use crate::{
    db::{
        self, Db,
        models::{Game, GameRows, Group, ModName, Profile, ProfileModRow},
        rowid,
        schema::{games, group_mods, groups, mods, profile_groups, profile_mods, profiles},
    },
    defaults::games::SUPPORTED_GAMES,
    dto::{
        games::{GameRequestDto, GameResponseDto},
        profiles::ProfileResponseDto,
    },
    join_path,
    launchers::{self, GameManager},
    state::{AppState, GameStatus, State},
    stores,
    supported_games::SupportedGames,
    utils::{AppError, steam::SteamConfig},
};
use diesel::prelude::*;
use std::collections::HashMap;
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
    // Mods a linked group provides but the profile has no row for are always off, so the
    // profile's own rows are all a launch needs.
    let (game, profile, rows) = {
        let db = app_handler.state::<Db>();
        let mut conn = db.conn();
        let pid = profile_id.to_string();
        let profile: Profile = profiles::table
            .find(&pid)
            .filter(profiles::game_id.eq(game_id.to_string()))
            .select(Profile::as_select())
            .first(&mut *conn)?;
        let game: Game = games::table
            .find(game_id.to_string())
            .select(Game::as_select())
            .first(&mut *conn)?;
        let rows: Vec<ProfileModRow> = profile_mods::table
            .inner_join(mods::table)
            .filter(profile_mods::profile_id.eq(&pid))
            .select(ProfileModRow::as_select())
            .load(&mut *conn)?;
        (game, profile, rows)
    };
    let profile = ProfileResponseDto::new(
        &profile,
        &rows.iter().collect::<Vec<_>>(),
        &[],
        &HashMap::new(),
        &[],
    )?;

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

/// Getting a game also stores it on first access and (re)starts its folder watchers.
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

    // Detecting a new game and scanning mods and saves: blocking work.
    let response_handle = app_handle.clone();
    let game_response = tauri::async_runtime::spawn_blocking(move || {
        let rows = {
            let db = response_handle.state::<Db>();
            let mut conn = db.conn();
            stores::games::ensure_game(&response_handle, &mut conn, game_id)?;
            load_game(&mut conn, game_id)?
        };
        GameResponseDto::new(rows, &SteamConfig::from_app_handle(&response_handle)?)
            .map_err(AppError::from)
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
    db: tauri::State<'_, Db>,
    game_id: SupportedGames,
    payload: GameRequestDto,
) -> Result<(), AppError> {
    log::debug!(
        "update_game: {:?}, game_path={}, mods_path={}",
        game_id,
        payload.game_path.display(),
        payload.mods_path.display()
    );

    {
        // The setup wizard can set paths before the game was ever opened.
        let mut conn = db.conn();
        stores::games::ensure_game(&app_handle, &mut conn, game_id)?;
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
            .execute(&mut *conn)?;
    }

    let workshop_path =
        SteamConfig::from_app_handle(&app_handle)?.retrieve_steam_workshop_path(game_id);
    start_game_watchers(
        app_state,
        payload.mods_path,
        &workshop_path,
        &payload.saves_path,
    )
    .await;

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

#[tauri::command(async)]
pub fn set_default_profile(
    db: tauri::State<'_, Db>,
    profile_id: uuid::Uuid,
) -> Result<(), AppError> {
    let conn = &mut *db.conn();
    conn.immediate_transaction(|conn| super::profiles::set_default(conn, &profile_id.to_string()))
        .map_err(AppError::from)
}

pub(crate) fn load_game(
    conn: &mut SqliteConnection,
    game_id: SupportedGames,
) -> Result<GameRows, AppError> {
    let gid = game_id.to_string();
    let game = games::table
        .find(&gid)
        .select(Game::as_select())
        .first(conn)?;

    Ok(GameRows {
        game,
        profiles: profiles::table
            .filter(profiles::game_id.eq(&gid))
            .order(rowid("profiles"))
            .select(Profile::as_select())
            .load(conn)?,
        mod_rows: profile_mods::table
            .inner_join(profiles::table)
            .inner_join(mods::table)
            .filter(profiles::game_id.eq(&gid))
            .select(ProfileModRow::as_select())
            .load(conn)?,
        links: profile_groups::table
            .inner_join(profiles::table)
            .filter(profiles::game_id.eq(&gid))
            .order(rowid("profile_groups"))
            .select((profile_groups::profile_id, profile_groups::group_id))
            .load(conn)?,
        groups: groups::table
            .filter(groups::game_id.eq(&gid))
            .order(rowid("groups"))
            .select(Group::as_select())
            .load(conn)?,
        members: group_mods::table
            .inner_join(mods::table)
            .filter(mods::game_id.eq(&gid))
            .order(rowid("group_mods"))
            .select((group_mods::group_id, ModName::as_select()))
            .load(conn)?,
        custom_names: mods::table
            .filter(mods::game_id.eq(&gid))
            .filter(mods::custom_name.is_not_null())
            .select((mods::name, mods::custom_name.assume_not_null()))
            .load::<(String, String)>(conn)?
            .into_iter()
            .collect(),
    })
}
