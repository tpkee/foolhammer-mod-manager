use crate::{
    db::Db, events::GameChanged, launchers::GameManager, stores, supported_games::SupportedGames,
    utils::folder_watcher,
};
use notify::Event;
use std::{path::PathBuf, sync::mpsc, time::Duration};
use tauri::{AppHandle, Manager, async_runtime::Mutex};
use tauri_specta::Event as _;

/// Folder events are batched until the watched folders have been quiet this long, so a
/// burst (Steam updating a mod, the game writing a save) causes one refresh, not dozens.
const REFRESH_DEBOUNCE: Duration = Duration::from_millis(750);

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    serde::Serialize,
    serde::Deserialize,
    specta::Type,
    tauri_specta::Event,
)]
#[serde(rename_all = "lowercase")]
#[tauri_specta(event_name = "game_status")]
pub enum GameStatus {
    Idle,
    Starting,
    Running,
}

pub struct State {
    pub game_runner: Option<Box<dyn GameManager>>,
    pub game_status: GameStatus,
    /// Bumped on every launch and stop, so a stale status watcher knows to quit.
    pub run_id: u64,
    pub folder_watcher: folder_watcher::FolderWatcher,
    pub watched_game: Option<WatchedGame>,
}

#[derive(Debug, Clone)]
pub struct WatchedGame {
    pub game_id: SupportedGames,
    /// The saves folder as stored and, when it differs, resolved: some watchers (FSEvents)
    /// report resolved paths, so a stored path through a symlink would never match.
    saves_paths: Vec<PathBuf>,
}

impl WatchedGame {
    pub fn new(game_id: SupportedGames, saves_path: Option<PathBuf>) -> Self {
        let mut saves_paths = Vec::new();
        if let Some(path) = saves_path {
            if let Ok(resolved) = std::fs::canonicalize(&path)
                && resolved != path
            {
                saves_paths.push(resolved);
            }
            saves_paths.push(path);
        }
        Self {
            game_id,
            saves_paths,
        }
    }

    /// Whether a changed path is in the saves folder.
    pub fn is_save(&self, path: &std::path::Path) -> bool {
        self.saves_paths.iter().any(|saves| path.starts_with(saves))
    }
}

pub type AppState<'a> = tauri::State<'a, Mutex<State>>;

impl State {
    pub fn new(app_handle: AppHandle) -> Self {
        let refresh = spawn_refresh_debouncer(app_handle);
        // Without a watcher the app still works; the mod list just won't refresh on its own.
        let watcher =
            match notify::recommended_watcher(move |event| watcher_sentry(event, &refresh)) {
                Ok(watcher) => {
                    log::info!("Folder watcher created successfully");
                    Some(watcher)
                }
                Err(e) => {
                    log::error!(
                        "Couldn't create the folder watcher, mod folders won't auto-refresh: {e}"
                    );
                    None
                }
            };

        Self {
            folder_watcher: folder_watcher::FolderWatcher::new(watcher),
            game_runner: None,
            game_status: GameStatus::Idle,
            run_id: 0,
            watched_game: None,
        }
    }
}

impl State {
    /// Store the new status and tell the frontend.
    pub fn set_game_status(&mut self, app_handle: &AppHandle, status: GameStatus) {
        self.game_status = status;
        if let Err(e) = status.emit(app_handle) {
            log::error!("Failed to emit game status: {:?}", e);
        }
    }
}

fn watcher_sentry(event: Result<Event, notify::Error>, refresh: &mpsc::Sender<Event>) {
    match event {
        Ok(e) => match e.kind {
            notify::EventKind::Create(_) | notify::EventKind::Remove(_) => {
                // The debouncer thread only ends with the process, so a failed send is moot.
                let _ = refresh.send(e);
            }
            _ => {}
        },
        Err(e) => {
            log::error!("Error watching folder: {:?}", e);
        }
    }
}

/// Collect folder events and, once they stop coming in, store any pack changes and emit a
/// single `game_changed`.
fn spawn_refresh_debouncer(app_handle: AppHandle) -> mpsc::Sender<Event> {
    let (sender, receiver) = mpsc::channel::<Event>();

    std::thread::spawn(move || {
        while let Ok(first) = receiver.recv() {
            log::info!(
                "Folder event detected (kind={:?}, paths={:?})",
                first.kind,
                first.paths
            );
            let mut paths = first.paths;

            loop {
                match receiver.recv_timeout(REFRESH_DEBOUNCE) {
                    Ok(event) => paths.extend(event.paths),
                    Err(mpsc::RecvTimeoutError::Timeout) => break,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }

            let Some(watched) = app_handle
                .state::<Mutex<State>>()
                .blocking_lock()
                .watched_game
                .clone()
            else {
                continue;
            };
            let change = GameChanged {
                game_id: watched.game_id,
                saves: paths.iter().any(|p| watched.is_save(p)),
                packs: paths.iter().any(|p| !watched.is_save(p)),
            };

            log::info!(
                "Folders changed after {} event(s): {:?}",
                paths.len(),
                change
            );
            if change.packs {
                let db = app_handle.state::<Db>();
                if let Err(e) = stores::games::refresh_packs(&app_handle, &db, watched.game_id) {
                    log::error!("Failed to refresh packs: {:?}", e);
                }
            }
            if let Err(e) = change.emit(&app_handle) {
                log::error!("Failed to emit game_changed: {:?}", e);
            }
        }
    });

    sender
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn save_events_match_a_saves_path_through_a_symlink() {
        let root = std::env::temp_dir().join(format!("fh-watched-{}", uuid::Uuid::new_v4()));
        let real = root.join("real");
        std::fs::create_dir_all(&real).unwrap();
        let link = root.join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();

        let watched = WatchedGame::new(SupportedGames::Warhammer3, Some(link.clone()));
        let resolved = std::fs::canonicalize(&real).unwrap();
        assert!(watched.is_save(&resolved.join("a.save")));
        assert!(watched.is_save(&link.join("a.save")));
        assert!(!watched.is_save(&root.join("mods/a.pack")));

        std::fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn nothing_is_a_save_without_a_saves_path() {
        let watched = WatchedGame::new(SupportedGames::Warhammer3, None);
        assert!(!watched.is_save(std::path::Path::new("/anything")));
    }
}
