use std::sync::LazyLock;
use steamlocate::SteamDir;

pub static STEAMDIR_INSTANCE: LazyLock<Option<SteamDir>> =
    LazyLock::new(|| match SteamDir::locate() {
        Ok(steam_dir) => {
            log::info!(
                "Auto-detected Steam directory: {}",
                steam_dir.path().display()
            );
            Some(steam_dir)
        }
        Err(e) => {
            log::error!("Failed to locate Steam directory: {:?}", e);
            None
        }
    });
