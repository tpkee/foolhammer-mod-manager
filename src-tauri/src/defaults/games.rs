use crate::supported_games::SupportedGames;
use crate::utils::steam::SteamConfig;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct DefaultGameInfo {
    pub game_id: SupportedGames,
    pub executable_name: &'static str,
    pub mods_path: &'static str, // relative path. It will be appended to the game_path to get the full path to the mods folder. Probably won't be changed ever
    pub saves_path: &'static str, // the default root should be the roaming folder (on Linux it is relative to proton's prefix, es: /home/<username>/.local/share/Steam/steamapps/compatdata/<gameid>/pfx/drive_c/users/steamuser/AppData/Roaming)
    /// Info about the native (Feral Interactive) macOS/Linux port, if the game has one.
    pub feral: Option<FeralGameInfo>,
}

/// Feral Interactive ports (macOS / native Linux) wrap the Windows game in their own
/// launcher ("PGOW") and a virtual filesystem, so they need their own set of paths.
#[derive(Debug)]
pub struct FeralGameInfo {
    /// Folder name under `~/Library/Application Support/Feral Interactive/` (macOS)
    /// or `~/.local/share/feral-interactive/` (Linux).
    pub data_dir_name: &'static str,
    /// Registry-style key under `Software/Feral Interactive/` that holds the `Setup` prefs.
    pub prefs_game_key: &'static str,
    pub mac: FeralPlatform,
    pub linux: FeralPlatform,
}

#[derive(Debug)]
pub struct FeralPlatform {
    /// `.app` bundle (macOS) or launch script (Linux) inside the Steam game folder.
    pub launch_target: &'static str,
    /// Mods folder relative to the Steam game folder.
    pub mods_path: &'static str,
    /// Process name of the running game, used to find/kill it.
    pub process_name: &'static str,
}

#[cfg(target_os = "macos")]
const FERAL_VENDOR_DIR: &str = "Feral Interactive";
#[cfg(not(target_os = "macos"))]
const FERAL_VENDOR_DIR: &str = "feral-interactive";

impl FeralGameInfo {
    /// The paths for the platform we're running on.
    pub fn current(&self) -> &FeralPlatform {
        if cfg!(target_os = "macos") {
            &self.mac
        } else {
            &self.linux
        }
    }

    /// Feral's per-game data folder (preferences, VFS, saves).
    pub fn data_dir(&self) -> Option<PathBuf> {
        // ~/Library/Application Support | ~/.local/share
        Some(
            dirs::data_dir()?
                .join(FERAL_VENDOR_DIR)
                .join(self.data_dir_name),
        )
    }
}

impl DefaultGameInfo {
    pub fn get_game_path(&self, steam_config: &SteamConfig) -> Option<PathBuf> {
        let game_id_str: String = self.game_id.into();
        let steam_dir = steam_config.get_steam_dir()?;
        let (app, library) = match steam_dir.find_app(self.game_id.into()) {
            Ok(Some(found)) => found,
            Ok(None) => {
                log::warn!("Steam app not found for game {}", game_id_str);
                return None;
            }
            Err(e) => {
                log::warn!("Failed to find Steam app for game {}: {:?}", game_id_str, e);
                return None;
            }
        };
        let path = library.resolve_app_dir(&app);
        log::info!("Resolved game path for {}: {}", game_id_str, path.display());
        Some(path)
    }

    /// The native (Feral) port's info if `game_path` holds one, rather than the Windows
    /// build (run natively on Windows, or through Proton on Linux).
    pub fn native_port(&self, game_path: &Path) -> Option<&FeralGameInfo> {
        if cfg!(target_os = "windows") {
            return None;
        }
        // macOS only has the native port; on Linux both builds exist.
        self.feral.as_ref().filter(|feral| {
            cfg!(target_os = "macos") || game_path.join(feral.current().launch_target).exists()
        })
    }

    /// Mods folder relative to the game folder, for the build installed in `game_path`.
    pub fn platform_mods_path(&self, game_path: &Path) -> &'static str {
        self.native_port(game_path)
            .map_or(self.mods_path, |feral| feral.current().mods_path)
    }

    pub fn find_by_id(game_id: SupportedGames) -> Option<&'static DefaultGameInfo> {
        SUPPORTED_GAMES.iter().find(|game| game.game_id == game_id)
    }
}

pub const DEFAULT_GAME_ID: SupportedGames = SupportedGames::Warhammer3;

// TODO: source this from a json file or something instead of hardcoding it. This will make it easier to add support for more games in the future without having to change the code
pub const SUPPORTED_GAMES: [DefaultGameInfo; 1] = [DefaultGameInfo {
    game_id: SupportedGames::Warhammer3,
    executable_name: "Warhammer3.exe",
    mods_path: "data/",
    saves_path: "/The Creative Assembly/Warhammer3/save_games/",
    feral: Some(FeralGameInfo {
        data_dir_name: "Total War WARHAMMER III",
        prefs_game_key: "Total War WARHAMMER III",
        mac: FeralPlatform {
            launch_target: "Total War WARHAMMER III.app",
            mods_path: "TotalWarhammer3Data/data/",
            process_name: "Total War WARHAMMER III",
        },
        linux: FeralPlatform {
            launch_target: "TotalWarhammer3.sh",
            mods_path: "share/data/",
            process_name: "TotalWarhammer3",
        },
    }),
}];
