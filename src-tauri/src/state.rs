use crate::{events::AppEvent, launchers::GameManager, utils::folder_watcher};
use notify::Event;
use std::{sync::mpsc, time::Duration};
use tauri::{AppHandle, Emitter, async_runtime::Mutex};

/// Folder events are batched until the watched folders have been quiet this long, so a
/// burst (Steam updating a mod, the game writing a save) causes one refresh, not dozens.
const REFRESH_DEBOUNCE: Duration = Duration::from_millis(750);

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "lowercase")]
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
        }
    }
}

impl State {
    /// Store the new status and tell the frontend.
    pub fn set_game_status(&mut self, app_handle: &AppHandle, status: GameStatus) {
        self.game_status = status;
        if let Err(e) = app_handle.emit(AppEvent::GameStatus.into(), status) {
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

/// Collect folder events and emit a single `refresh_game` once they stop coming in.
fn spawn_refresh_debouncer(app_handle: AppHandle) -> mpsc::Sender<Event> {
    let (sender, receiver) = mpsc::channel::<Event>();

    std::thread::spawn(move || {
        // Wait for the first event of a burst...
        while let Ok(first) = receiver.recv() {
            let mut count = 1;
            log::info!(
                "Folder event detected (kind={:?}, paths={:?})",
                first.kind,
                first.paths
            );

            // ...then swallow the rest until the folders go quiet.
            loop {
                match receiver.recv_timeout(REFRESH_DEBOUNCE) {
                    Ok(_) => count += 1,
                    Err(mpsc::RecvTimeoutError::Timeout) => break,
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                }
            }

            log::info!("Refreshing the game after {} folder event(s)", count);
            if let Err(e) = app_handle.emit(AppEvent::RefreshGame.into(), ()) {
                log::error!("Failed to emit refresh_game: {:?}", e);
            }
        }
    });

    sender
}
