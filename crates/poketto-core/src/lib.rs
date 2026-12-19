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
use std::sync::Arc;

use database::AppDatabase;
use error::AppResult;
use events::EventSink;
use models::{
    AppSettings, GameMetadata, PlaytimeUpdatedPayload, VndbAuthInfo, VndbCharacter,
    VndbSearchResult, VndbUserListItem, VndbVnDetail, WineSettings, WineVersion,
};
use state::AppState;
use steam_watch::WatchContext;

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

pub struct PokettoCore {
    state: Arc<AppState>,
    db: Arc<AppDatabase>,
    paths: DataPaths,
    event_sink: Arc<dyn EventSink>,
    runtime: tokio::runtime::Handle,
    _owned_runtime: Option<tokio::runtime::Runtime>,
}

impl PokettoCore {
    pub fn new(
        paths: DataPaths,
        event_sink: Arc<dyn EventSink>,
        runtime: tokio::runtime::Handle,
    ) -> Self {
        let db = match AppDatabase::open_at_with_legacy(
            &paths.db_path,
            Some(&paths.legacy_games_json_path),
        ) {
            Ok(db) => db,
            Err(e) => {
                log::error!("Failed to open database, falling back to in-memory storage: {e}");
                AppDatabase::open_in_memory().expect("in-memory database must open")
            }
        };
        let settings = database::load_settings_at(&paths.settings_path);
        let state = AppState::new(settings, database::create_http_client());
        Self {
            state: Arc::new(state),
            db: Arc::new(db),
            paths,
            event_sink,
            runtime,
            _owned_runtime: None,
        }
    }

    pub fn new_standalone(paths: DataPaths, event_sink: Arc<dyn EventSink>) -> AppResult<Self> {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()?;
        let handle = rt.handle().clone();
        let mut core = Self::new(paths, event_sink, handle);
        core._owned_runtime = Some(rt);
        Ok(core)
    }

    pub fn state(&self) -> &Arc<AppState> {
        &self.state
    }

    pub fn db(&self) -> &Arc<AppDatabase> {
        &self.db
    }

    pub fn paths(&self) -> &DataPaths {
        &self.paths
    }

    pub fn watch_context(&self) -> WatchContext {
        WatchContext {
            state: Arc::clone(&self.state),
            db: Arc::clone(&self.db),
            paths: self.paths.clone(),
            event_sink: Arc::clone(&self.event_sink),
            runtime: self.runtime.clone(),
        }
    }

    pub fn init_app(&self) {}

    pub fn start_wine_scan_background(&self) {
        let state = Arc::clone(&self.state);
        std::thread::spawn(move || {
            #[cfg(target_os = "linux")]
            let versions = wine::get_all_wine_versions();
            #[cfg(not(target_os = "linux"))]
            let versions = Vec::new();
            let count = versions.len();
            *state.wine_versions.lock() = versions;
            log::info!("Wine runner scan finished: {count} versions");
        });
    }

    pub fn init_file_logger(&self) -> AppResult<()> {
        logging::init_file_logger(self.paths.log_path.clone())
    }

    pub fn read_log_file(&self, limit: Option<usize>) -> AppResult<Vec<String>> {
        logging::read_log_file_at(&self.paths.log_path, limit)
    }

    pub fn get_log_path(&self) -> AppResult<String> {
        Ok(self.paths.log_path.to_string_lossy().into_owned())
    }

    pub fn get_all_games(&self) -> Vec<GameMetadata> {
        services::library::get_all_games(&self.db)
    }

    pub fn add_local_game(&self, path: String) -> AppResult<GameMetadata> {
        services::library::add_local_game(&self.db, path)
    }

    pub fn remove_game(&self, id: &str) -> AppResult<()> {
        services::library::remove_game(&self.db, id)
    }

    pub fn update_game(&self, game: &GameMetadata) -> AppResult<()> {
        services::library::update_game(&self.db, game)
    }

    pub fn set_game_hidden(&self, id: &str, hidden: bool) -> AppResult<()> {
        services::library::set_game_hidden(&self.db, id, hidden)
    }

    pub fn get_settings(&self) -> AppSettings {
        services::settings::get_settings(&self.state)
    }

    pub fn save_vndb_token(&self, token: String) -> AppResult<()> {
        services::settings::save_vndb_token(&self.state, &self.paths, token)
    }

    pub fn clear_vndb_token(&self) -> AppResult<()> {
        services::settings::clear_vndb_token(&self.state, &self.paths)
    }

    pub fn set_blur_nsfw(&self, blur: bool) -> AppResult<()> {
        services::settings::set_blur_nsfw(&self.state, &self.paths, blur)
    }

    pub fn set_discord_rpc_enabled(&self, enabled: bool) -> AppResult<()> {
        services::settings::set_discord_rpc_enabled(&self.state, &self.paths, enabled)
    }

    pub fn set_discord_rpc_buttons(
        &self,
        vndb_game: bool,
        vndb_profile: bool,
        github: bool,
    ) -> AppResult<()> {
        services::settings::set_discord_rpc_buttons(
            &self.state,
            &self.paths,
            vndb_game,
            vndb_profile,
            github,
        )
    }

    pub async fn search_vndb(&self, query: &str) -> AppResult<Vec<VndbSearchResult>> {
        services::vndb::search_vndb(&self.state, query).await
    }

    pub async fn fetch_vndb_detail(
        &self,
        vndb_id: &str,
        force_refresh: Option<bool>,
    ) -> AppResult<VndbVnDetail> {
        services::vndb::fetch_vndb_detail(&self.state, &self.db, vndb_id, force_refresh).await
    }

    pub async fn fetch_vndb_characters(
        &self,
        vndb_id: &str,
        force_refresh: Option<bool>,
    ) -> AppResult<Vec<VndbCharacter>> {
        services::vndb::fetch_vndb_characters(&self.state, &self.db, vndb_id, force_refresh).await
    }

    pub fn clear_vndb_cache(&self, vndb_id: &str) -> AppResult<()> {
        services::vndb::clear_vndb_cache(&self.state, &self.db, vndb_id)
    }

    pub fn clear_all_cache(&self) -> AppResult<()> {
        services::vndb::clear_all_cache(&self.state, &self.db)
    }

    pub async fn vndb_auth_check(&self) -> AppResult<VndbAuthInfo> {
        services::vndb::vndb_auth_check(&self.state, &self.paths).await
    }

    pub async fn vndb_get_user_vn(&self, vndb_id: &str) -> AppResult<Option<VndbUserListItem>> {
        services::vndb::vndb_get_user_vn(&self.state, vndb_id).await
    }

    pub async fn vndb_set_status(&self, vndb_id: &str, label_id: i32) -> AppResult<()> {
        services::vndb::vndb_set_status(&self.state, vndb_id, label_id).await
    }

    pub async fn vndb_set_vote(&self, vndb_id: &str, vote: i32) -> AppResult<()> {
        services::vndb::vndb_set_vote(&self.state, vndb_id, vote).await
    }

    pub async fn vndb_remove_vote(&self, vndb_id: &str) -> AppResult<()> {
        services::vndb::vndb_remove_vote(&self.state, vndb_id).await
    }

    pub fn launch_game(&self, id: &str) -> AppResult<()> {
        services::launcher::launch_game(&self.watch_context(), id)
    }

    pub fn stop_tracking(&self) -> AppResult<u64> {
        services::launcher::stop_tracking(&self.watch_context())
    }

    pub fn flush_running_session_on_exit(&self) -> Option<PlaytimeUpdatedPayload> {
        services::launcher::flush_running_session_on_exit(&self.watch_context())
    }

    pub fn poll_running_game(&self) -> Option<String> {
        services::launcher::poll_running_game(&self.state)
    }

    pub fn get_elapsed_time(&self) -> u64 {
        services::launcher::get_elapsed_time(&self.state)
    }

    pub fn get_app_exe_path(&self) -> String {
        services::launcher::get_app_exe_path()
    }

    pub fn get_platform(&self) -> String {
        services::wine::get_platform()
    }

    pub fn get_available_wine_versions(&self) -> Vec<WineVersion> {
        services::wine::get_available_wine_versions(&self.state)
    }

    pub async fn refresh_wine_versions(&self) -> AppResult<Vec<WineVersion>> {
        services::wine::refresh_wine_versions(&self.state).await
    }

    pub fn get_default_wine_settings(&self) -> WineSettings {
        services::wine::get_default_wine_settings(&self.state)
    }

    pub fn get_default_prefix_path(&self, game_id: &str) -> String {
        services::wine::get_default_prefix_path(&self.db, game_id)
    }

    pub fn save_game_wine_settings(
        &self,
        game_id: &str,
        wine_settings: WineSettings,
    ) -> AppResult<()> {
        services::wine::save_game_wine_settings(&self.db, game_id, wine_settings)
    }

    pub fn save_global_wine_defaults(
        &self,
        prefix: Option<String>,
        binary: Option<String>,
        use_steam_runtime: bool,
    ) -> AppResult<()> {
        services::wine::save_global_wine_defaults(
            &self.state,
            &self.paths,
            prefix,
            binary,
            use_steam_runtime,
        )
    }

    pub fn is_steam_runtime_available(&self) -> bool {
        services::wine::is_steam_runtime_available()
    }

    pub fn validate_wine_binary(&self, binary_path: &str) -> AppResult<String> {
        services::wine::validate_wine_binary(binary_path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::{CoreEvent, NoopEventSink, RecordingEventSink};
    use crate::models::RunningGame;
    use std::fs;
    use std::time::{Duration, Instant};

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "poketto-core-{prefix}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn test_poketto_core_new_standalone_isolates_data_paths_and_runs_crud_settings_logs() {
        let dir = unique_temp_dir("standalone");
        let paths = DataPaths::for_dir(&dir);
        let core = PokettoCore::new_standalone(paths.clone(), Arc::new(NoopEventSink))
            .expect("standalone core must initialize");

        assert_eq!(core.paths(), &paths);
        assert_eq!(
            core.get_log_path().unwrap(),
            paths.log_path.to_string_lossy().into_owned()
        );

        let game = core
            .add_local_game("/games/Sample/Sample.exe".to_string())
            .expect("add game");
        assert_eq!(game.title, "Sample");
        assert_eq!(core.get_all_games().len(), 1);
        assert!(paths.db_path.exists());

        core.save_vndb_token("tok-standalone".to_string())
            .expect("save token");
        core.set_blur_nsfw(true).expect("set blur");
        assert_eq!(
            core.get_settings().vndb_token.as_deref(),
            Some("tok-standalone")
        );
        assert!(core.get_settings().blur_nsfw);
        assert!(paths.settings_path.exists());

        drop(core);

        let reopened = PokettoCore::new_standalone(paths, Arc::new(NoopEventSink))
            .expect("reopen standalone core");
        assert_eq!(reopened.get_all_games().len(), 1);
        assert_eq!(
            reopened.get_settings().vndb_token.as_deref(),
            Some("tok-standalone")
        );
        assert!(reopened.get_settings().blur_nsfw);

        drop(reopened);
        fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn test_poketto_core_falls_back_to_in_memory_db_when_db_path_unopenable() {
        let dir = unique_temp_dir("fallback");
        let blocking_dir = dir.join("poketto.db");
        fs::create_dir_all(&blocking_dir).expect("create blocking directory at db path");

        let paths = DataPaths::for_dir(&dir);
        let core = PokettoCore::new(
            paths,
            Arc::new(NoopEventSink),
            tokio::runtime::Handle::current(),
        );

        let game = core
            .add_local_game("/games/Fallback/Fallback.exe".to_string())
            .expect("in-memory fallback must allow CRUD");
        assert_eq!(game.title, "Fallback");
        assert_eq!(core.get_all_games().len(), 1);

        fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn test_poketto_core_end_to_end_stop_and_flush_with_recording_sink() {
        let dir = unique_temp_dir("events");
        let paths = DataPaths::for_dir(&dir);
        let sink = Arc::new(RecordingEventSink::new());
        let core = PokettoCore::new(paths, sink.clone(), tokio::runtime::Handle::current());

        let game = core
            .add_local_game("/games/Tracked.exe".to_string())
            .expect("add game");
        let started = Instant::now()
            .checked_sub(Duration::from_secs(65))
            .expect("uptime > 65s");
        *core.state().running_game.lock() = Some(RunningGame {
            id: game.id.clone(),
            start_time: started,
            pid: None,
            binary: None,
        });
        assert_eq!(core.poll_running_game(), Some(game.id.clone()));
        assert!(core.get_elapsed_time() >= 65);

        let mins = core.stop_tracking().expect("stop tracking");
        assert!(mins >= 1);
        assert_eq!(core.poll_running_game(), None);

        let started_again = Instant::now()
            .checked_sub(Duration::from_secs(125))
            .expect("uptime > 125s");
        *core.state().running_game.lock() = Some(RunningGame {
            id: game.id.clone(),
            start_time: started_again,
            pid: None,
            binary: None,
        });
        let flushed = core
            .flush_running_session_on_exit()
            .expect("flush payload returned");
        assert_eq!(flushed.game_id, game.id);
        assert!(flushed.duration_seconds >= 125);

        let events = sink.events();
        assert_eq!(events.len(), 2);
        assert!(matches!(&events[0], CoreEvent::PlaytimeUpdated(p) if p.game_id == game.id));
        assert!(matches!(&events[1], CoreEvent::PlaytimeUpdated(p) if p == &flushed));

        fs::remove_dir_all(&dir).ok();
    }
}
