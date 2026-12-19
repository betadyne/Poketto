pub mod database;
pub mod discord;
pub mod error;
pub mod events;
pub mod logging;
pub mod models;
pub mod services;
pub mod state;
pub mod steam_watch;
#[cfg(target_os = "linux")]
pub mod wine;

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataPaths {
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub settings_path: PathBuf,
    pub daily_playtime_path: PathBuf,
    pub legacy_games_json_path: PathBuf,
    pub log_path: PathBuf,
}

impl DataPaths {
    pub fn for_dir(dir: &Path) -> Self {
        Self {
            data_dir: dir.to_path_buf(),
            db_path: dir.join("poketto.db"),
            settings_path: dir.join("settings.json"),
            daily_playtime_path: dir.join("daily_playtime.json"),
            legacy_games_json_path: dir.join("games.json"),
            log_path: dir.join("logs").join("Poketto.log"),
        }
    }

    pub fn with_log_path(mut self, log_path: PathBuf) -> Self {
        self.log_path = log_path;
        self
    }
}

impl Default for DataPaths {
    fn default() -> Self {
        let data_dir = database::get_data_dir();
        Self::for_dir(&data_dir)
    }
}
