use std::error::Error;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::utils::steam::SteamConfig;
use crate::{defaults::games::DefaultGameInfo, supported_games::SupportedGames};

#[derive(Debug)]
pub(crate) struct WindowsLauncher {
    command: Command,
    steam_config: SteamConfig,
    running_exe: Option<&'static str>, // use this to kill
}

impl WindowsLauncher {
    pub fn new(app_handler: &tauri::AppHandle) -> Self {
        let command = Command::new("cmd");
        let steam_config = SteamConfig::from_app_handle(app_handler).unwrap_or_default();

        Self {
            command,
            steam_config,
            running_exe: None,
        }
    }
}

impl super::GameManager for WindowsLauncher {
    fn launch_game(
        &mut self,
        game_id: SupportedGames,
        game_path: &Path,
        save_path: Option<&PathBuf>,
        _mods: &[crate::mods::writer::Mod], // read from used_mods.txt instead
    ) -> Result<(), Box<dyn Error>> {
        let game_id_str: String = game_id.into();
        log::info!(
            "WindowsLauncher::launch_game game={}, path={}, save={:?}",
            game_id_str,
            game_path.display(),
            save_path
        );

        if SteamConfig::is_steam_install(game_path) {
            // we have to make sure steam is running, otherwise the game will fail to launch.
            self.steam_config
                .run_steam()
                .map_err(|e| format!("Failed to start Steam: {:?}", e))?;
        }

        let game_preset =
            DefaultGameInfo::find_by_id(game_id).ok_or("Couldn't find game preset")?;

        let command = self.get_command();
        command.current_dir(game_path);
        command.raw_arg(game_preset.executable_name);
        command.arg("used_mods.txt;");

        if let Some(save_name) = super::save_file_name(save_path)? {
            log::info!("Loading save: {}", save_name);
            // Raw, so the quotes reach the game as-is instead of being escaped for argv.
            command.raw_arg(format!("game_startup_mode campaign_load \"{save_name}\";"));
        }

        log::info!("Spawning game process");
        log::debug!("Running command: {:?}", command);

        command
            .spawn()
            .map_err(|e| format!("Couldn't start the game: {e}"))?;

        self.running_exe = Some(game_preset.executable_name);
        Ok(())
    }

    fn kill_game(&mut self) -> Result<(), Box<dyn Error>> {
        super::kill_tracked_game(&mut self.running_exe)
    }

    fn is_running(&self) -> bool {
        self.running_exe.is_some_and(super::process_running)
    }
}

impl WindowsLauncher {
    fn get_command(&mut self) -> &mut Command {
        self.command.args(["/C", "start"])
    }
}
