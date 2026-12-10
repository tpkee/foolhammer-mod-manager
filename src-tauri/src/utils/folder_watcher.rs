use notify::{PathOp, RecommendedWatcher, Watcher};
use std::path::PathBuf;

pub struct FolderWatcher {
    watcher: Option<RecommendedWatcher>,
    paths: Vec<PathBuf>,
}

impl FolderWatcher {
    pub fn new(watcher: Option<RecommendedWatcher>) -> Self {
        Self {
            watcher,
            paths: vec![],
        }
    }

    pub fn set_watchers(&mut self, folders: &[PathBuf]) {
        let Some(watcher) = self.watcher.as_mut() else {
            return;
        };
        let mut ops: Vec<PathOp> = Vec::new();
        let mut new_paths: Vec<PathBuf> = Vec::with_capacity(folders.len());
        let old_paths = &self.paths;

        log::info!(
            "Updating folder watchers ({} requested folder(s))",
            folders.len()
        );

        for old_path in old_paths {
            if !folders.contains(old_path) || !old_path.exists() {
                log::info!("Removing watch: {}", old_path.display());
                ops.push(PathOp::unwatch(old_path));
            }
        }

        for folder in folders {
            if !folder.exists() {
                log::debug!("Skipping non-existent folder: {}", folder.display());
                continue;
            }

            if !old_paths.contains(folder) {
                log::info!("Adding watch: {}", folder.display());
                ops.push(PathOp::watch_non_recursive(folder));
            }

            new_paths.push(folder.clone());
        }

        // A batch stops at the first failure, so retry whatever was not attempted
        loop {
            let e = match watcher.update_paths(std::mem::take(&mut ops)) {
                Ok(()) => break,
                Err(e) => e,
            };
            match &e.origin {
                // The watch may already be gone with its folder, as before notify 9
                Some(PathOp::Unwatch(_)) => {}
                Some(op) => {
                    log::error!(
                        "Failed to update watch on {}: {:?}",
                        op.as_path().display(),
                        e.source
                    );
                    if let PathOp::Watch(path, _) = op {
                        new_paths.retain(|p| p != path);
                    }
                }
                None => {
                    // No failed operation to skip, so retrying would repeat the same failure
                    log::warn!("Failed to commit folder watcher changes: {:?}", e.source);
                    break;
                }
            }
            ops = e.remaining;
        }

        log::info!("Watching folders: {:?}", new_paths);

        self.paths = new_paths;
    }
}
