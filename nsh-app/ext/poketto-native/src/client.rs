use std::future::Future;
use std::path::Path;
use std::sync::Arc;

use nsh_core::prelude::{CallCx, Callback, Instance, JsError, Stop, class};
use poketto_core::error::AppResult;
use poketto_core::models::GameMetadata;
use poketto_core::{DataPaths, PokettoCore};

use crate::dto::{
    AppSettingsDto, GameExitedDto, GameMetadataDto, PlaytimeUpdatedDto, VndbAuthInfoDto,
    VndbCharacterDto, VndbSearchResultDto, VndbUserListItemDto, VndbVnDetailDto, WineSettingsDto,
    WineVersionDto,
};
use crate::errors::{app_error_to_js, join_error_to_js};
use crate::events::{NshEventSink, subscribe_game_exited, subscribe_playtime_updated};

#[class]
pub struct PokettoClient {
    core: Arc<PokettoCore>,
    sink: Arc<NshEventSink>,
}

fn clone_core(this: &Instance<PokettoClient>) -> Result<Arc<PokettoCore>, JsError> {
    if this.is_disposed() {
        return Err(JsError::Type("PokettoClient has been disposed".into()));
    }
    Ok(this.with(|client| Arc::clone(&client.core)))
}

pub(crate) async fn run_on_core<T, F, Fut>(core: Arc<PokettoCore>, f: F) -> Result<T, JsError>
where
    T: Send + 'static,
    F: FnOnce(Arc<PokettoCore>) -> Fut + Send + 'static,
    Fut: Future<Output = AppResult<T>> + Send + 'static,
{
    let handle = core.watch_context().runtime.clone();
    let task_core = Arc::clone(&core);
    let result = handle
        .spawn(async move { f(task_core).await })
        .await
        .map_err(join_error_to_js)?
        .map_err(app_error_to_js);
    drop(core);
    result
}

impl PokettoClient {
    fn open_with_paths(paths: DataPaths) -> Result<Self, JsError> {
        let sink = Arc::new(NshEventSink::new());
        let core = PokettoCore::new_standalone(paths, sink.clone()).map_err(app_error_to_js)?;
        Ok(Self {
            core: Arc::new(core),
            sink,
        })
    }

    #[cfg(test)]
    pub(crate) fn core(&self) -> &Arc<PokettoCore> {
        &self.core
    }

    #[cfg(test)]
    pub(crate) fn sink(&self) -> &Arc<NshEventSink> {
        &self.sink
    }
}

#[class]
impl PokettoClient {
    pub fn open_default() -> Result<Self, JsError> {
        Self::open_with_paths(DataPaths::default())
    }

    pub fn open_at(data_dir: String) -> Result<Self, JsError> {
        if data_dir.trim().is_empty() {
            return Err(
                JsError::Error("Data directory cannot be empty".into()).with_code("Validation")
            );
        }
        Self::open_with_paths(DataPaths::for_dir(Path::new(&data_dir)))
    }

    pub fn init_app(&self) {
        self.core.init_app();
    }

    pub fn init_file_logger(&self) -> Result<(), JsError> {
        self.core.init_file_logger().map_err(app_error_to_js)
    }

    pub fn start_wine_scan_background(&self) {
        self.core.start_wine_scan_background();
    }

    pub fn flush_running_session_on_exit(&self) -> Option<PlaytimeUpdatedDto> {
        self.core.flush_running_session_on_exit().map(Into::into)
    }

    pub fn on_game_exited(
        &self,
        #[args(event)] listener: Callback<GameExitedDto>,
        cx: CallCx<'_>,
    ) -> Stop {
        subscribe_game_exited(&self.sink, listener, cx)
    }

    pub fn on_playtime_updated(
        &self,
        #[args(event)] listener: Callback<PlaytimeUpdatedDto>,
        cx: CallCx<'_>,
    ) -> Stop {
        subscribe_playtime_updated(&self.sink, listener, cx)
    }

    pub fn get_all_games(&self) -> Vec<GameMetadataDto> {
        self.core
            .get_all_games()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn add_local_game(&self, path: String) -> Result<GameMetadataDto, JsError> {
        self.core
            .add_local_game(path)
            .map(Into::into)
            .map_err(app_error_to_js)
    }

    pub fn remove_game(&self, id: String) -> Result<(), JsError> {
        self.core.remove_game(&id).map_err(app_error_to_js)
    }

    pub fn update_game(&self, game: GameMetadataDto) -> Result<(), JsError> {
        let model: GameMetadata = game.into();
        self.core.update_game(&model).map_err(app_error_to_js)
    }

    pub fn set_game_hidden(&self, id: String, hidden: bool) -> Result<(), JsError> {
        self.core
            .set_game_hidden(&id, hidden)
            .map_err(app_error_to_js)
    }

    pub fn get_settings(&self) -> AppSettingsDto {
        self.core.get_settings().into()
    }

    pub fn save_vndb_token(&self, token: String) -> Result<(), JsError> {
        self.core.save_vndb_token(token).map_err(app_error_to_js)
    }

    pub fn clear_vndb_token(&self) -> Result<(), JsError> {
        self.core.clear_vndb_token().map_err(app_error_to_js)
    }

    pub fn set_blur_nsfw(&self, blur: bool) -> Result<(), JsError> {
        self.core.set_blur_nsfw(blur).map_err(app_error_to_js)
    }

    pub fn set_discord_rpc_enabled(&self, enabled: bool) -> Result<(), JsError> {
        self.core
            .set_discord_rpc_enabled(enabled)
            .map_err(app_error_to_js)
    }

    pub fn set_discord_rpc_buttons(
        &self,
        vndb_game: bool,
        vndb_profile: bool,
        github: bool,
    ) -> Result<(), JsError> {
        self.core
            .set_discord_rpc_buttons(vndb_game, vndb_profile, github)
            .map_err(app_error_to_js)
    }

    pub fn clear_vndb_cache(&self, vndb_id: String) -> Result<(), JsError> {
        self.core
            .clear_vndb_cache(&vndb_id)
            .map_err(app_error_to_js)
    }

    pub fn clear_all_cache(&self) -> Result<(), JsError> {
        self.core.clear_all_cache().map_err(app_error_to_js)
    }

    pub async fn search_vndb(
        this: Instance<Self>,
        query: String,
    ) -> Result<Vec<VndbSearchResultDto>, JsError> {
        let core = clone_core(&this)?;
        run_on_core(core, move |c| async move { c.search_vndb(&query).await })
            .await
            .map(|items| items.into_iter().map(Into::into).collect())
    }

    pub async fn fetch_vndb_detail(
        this: Instance<Self>,
        vndb_id: String,
        force_refresh: Option<bool>,
    ) -> Result<VndbVnDetailDto, JsError> {
        let core = clone_core(&this)?;
        run_on_core(core, move |c| async move {
            c.fetch_vndb_detail(&vndb_id, force_refresh).await
        })
        .await
        .map(Into::into)
    }

    pub async fn fetch_vndb_characters(
        this: Instance<Self>,
        vndb_id: String,
        force_refresh: Option<bool>,
    ) -> Result<Vec<VndbCharacterDto>, JsError> {
        let core = clone_core(&this)?;
        run_on_core(core, move |c| async move {
            c.fetch_vndb_characters(&vndb_id, force_refresh).await
        })
        .await
        .map(|items| items.into_iter().map(Into::into).collect())
    }

    pub async fn vndb_auth_check(this: Instance<Self>) -> Result<VndbAuthInfoDto, JsError> {
        let core = clone_core(&this)?;
        run_on_core(core, move |c| async move { c.vndb_auth_check().await })
            .await
            .map(Into::into)
    }

    pub async fn vndb_get_user_vn(
        this: Instance<Self>,
        vndb_id: String,
    ) -> Result<Option<VndbUserListItemDto>, JsError> {
        let core = clone_core(&this)?;
        run_on_core(
            core,
            move |c| async move { c.vndb_get_user_vn(&vndb_id).await },
        )
        .await
        .map(|item| item.map(Into::into))
    }

    pub async fn vndb_set_status(
        this: Instance<Self>,
        vndb_id: String,
        label_id: i32,
    ) -> Result<(), JsError> {
        let core = clone_core(&this)?;
        run_on_core(core, move |c| async move {
            c.vndb_set_status(&vndb_id, label_id).await
        })
        .await
    }

    pub async fn vndb_set_vote(
        this: Instance<Self>,
        vndb_id: String,
        vote: i32,
    ) -> Result<(), JsError> {
        let core = clone_core(&this)?;
        run_on_core(core, move |c| async move {
            c.vndb_set_vote(&vndb_id, vote).await
        })
        .await
    }

    pub async fn vndb_remove_vote(this: Instance<Self>, vndb_id: String) -> Result<(), JsError> {
        let core = clone_core(&this)?;
        run_on_core(
            core,
            move |c| async move { c.vndb_remove_vote(&vndb_id).await },
        )
        .await
    }

    pub async fn refresh_wine_versions(
        this: Instance<Self>,
    ) -> Result<Vec<WineVersionDto>, JsError> {
        let core = clone_core(&this)?;
        run_on_core(
            core,
            move |c| async move { c.refresh_wine_versions().await },
        )
        .await
        .map(|items| items.into_iter().map(Into::into).collect())
    }

    pub fn launch_game(&self, id: String) -> Result<(), JsError> {
        self.core.launch_game(&id).map_err(app_error_to_js)
    }

    pub fn stop_tracking(&self) -> Result<u64, JsError> {
        self.core.stop_tracking().map_err(app_error_to_js)
    }

    pub fn poll_running_game(&self) -> Option<String> {
        self.core.poll_running_game()
    }

    pub fn get_elapsed_time(&self) -> u64 {
        self.core.get_elapsed_time()
    }

    pub fn get_app_exe_path(&self) -> String {
        self.core.get_app_exe_path()
    }

    pub fn get_platform(&self) -> String {
        self.core.get_platform()
    }

    pub fn get_available_wine_versions(&self) -> Vec<WineVersionDto> {
        self.core
            .get_available_wine_versions()
            .into_iter()
            .map(Into::into)
            .collect()
    }

    pub fn get_default_wine_settings(&self) -> WineSettingsDto {
        self.core.get_default_wine_settings().into()
    }

    pub fn get_default_prefix_path(&self, game_id: String) -> String {
        self.core.get_default_prefix_path(&game_id)
    }

    pub fn save_game_wine_settings(
        &self,
        game_id: String,
        wine_settings: WineSettingsDto,
    ) -> Result<(), JsError> {
        self.core
            .save_game_wine_settings(&game_id, wine_settings.into())
            .map_err(app_error_to_js)
    }

    pub fn save_global_wine_defaults(
        &self,
        prefix: Option<String>,
        binary: Option<String>,
        use_steam_runtime: bool,
    ) -> Result<(), JsError> {
        self.core
            .save_global_wine_defaults(prefix, binary, use_steam_runtime)
            .map_err(app_error_to_js)
    }

    pub fn is_steam_runtime_available(&self) -> bool {
        self.core.is_steam_runtime_available()
    }

    pub fn validate_wine_binary(&self, binary_path: String) -> Result<String, JsError> {
        self.core
            .validate_wine_binary(&binary_path)
            .map_err(app_error_to_js)
    }

    pub fn read_log_file(&self, limit: Option<usize>) -> Result<Vec<String>, JsError> {
        self.core.read_log_file(limit).map_err(app_error_to_js)
    }

    pub fn get_log_path(&self) -> Result<String, JsError> {
        self.core.get_log_path().map_err(app_error_to_js)
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{Duration, Instant};

    use poketto_core::database::{CHAR_CACHE_PREFIX, VN_CACHE_PREFIX};
    use poketto_core::events::CoreEvent;
    use poketto_core::models::{RunningGame, VndbCharacter, VndbVnDetail};

    use super::*;
    use crate::dto::{CustomPresenceDto, PresenceActivityTypeDto, WineTypeDto};

    static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let seq = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "poketto-native-client-{prefix}-{}-{seq}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn open_temp_client(prefix: &str) -> (PathBuf, PokettoClient) {
        let dir = unique_temp_dir(prefix);
        let client = PokettoClient::open_at(dir.to_string_lossy().into_owned()).expect("open_at");
        (dir, client)
    }

    fn sample_detail(id: &str, title: &str) -> VndbVnDetail {
        VndbVnDetail {
            id: id.to_string(),
            title: title.to_string(),
            image: None,
            released: None,
            rating: None,
            description: None,
            length: None,
            length_minutes: None,
            tags: None,
            developers: None,
        }
    }

    fn sample_character(id: &str, name: &str) -> VndbCharacter {
        VndbCharacter {
            id: id.to_string(),
            name: name.to_string(),
            original: None,
            aliases: None,
            image: None,
            description: None,
            blood_type: None,
            height: None,
            weight: None,
            bust: None,
            waist: None,
            hips: None,
            cup: None,
            age: None,
            birthday: None,
            sex: None,
            vns: None,
            traits: None,
        }
    }

    #[test]
    fn test_open_at_rejects_empty_dir_and_isolates_storage() {
        for bad in ["", "   "] {
            let err = match PokettoClient::open_at(bad.to_string()) {
                Ok(_) => panic!("expected Validation error for {bad:?}"),
                Err(err) => err,
            };
            assert_eq!(err.code(), Some("Validation"));
        }

        let (dir, client) = open_temp_client("isolate");
        let expected_paths = DataPaths::for_dir(&dir);

        assert!(expected_paths.db_path.exists());
        assert_eq!(
            client.get_log_path().unwrap(),
            expected_paths.log_path.to_string_lossy().into_owned()
        );
        client.set_blur_nsfw(true).expect("write settings");
        assert!(expected_paths.settings_path.exists());

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_library_crud_and_hide_roundtrip() {
        let (dir, client) = open_temp_client("library");

        let mut added = client
            .add_local_game("/games/Sample/Sample.exe".to_string())
            .expect("add game");
        assert_eq!(added.title, "Sample");
        assert_eq!(client.get_all_games().len(), 1);

        added.title = "Updated Sample".to_string();
        added.vndb_id = Some("v17".to_string());
        added.is_finished = true;
        added.wine_settings = Some(WineSettingsDto {
            use_global_prefix: false,
            wine_prefix: Some("/games/prefix".to_string()),
            wine_version: Some("/usr/bin/wine".to_string()),
            wine_type: Some(WineTypeDto::ProtonGE),
            use_steam_runtime: true,
            env_vars: BTreeMap::from([("DXVK_HUD".to_string(), "1".to_string())]),
        });
        added.custom_presence = Some(CustomPresenceDto {
            client_id: Some("999".to_string()),
            activity_type: Some(PresenceActivityTypeDto::Playing),
            name: Some("Poketto".to_string()),
            details: None,
            details_url: None,
            state: None,
            state_url: None,
            party_size: None,
            party_max: None,
            timestamp_mode: None,
            custom_start: None,
            custom_end: None,
            large_image: None,
            large_text: None,
            large_url: None,
            small_image: None,
            small_text: None,
            small_url: None,
            button1_text: None,
            button1_url: None,
            button2_text: None,
            button2_url: None,
        });

        client.update_game(added.clone()).expect("update game");
        client
            .set_game_hidden(added.id.clone(), true)
            .expect("hide game");

        let games = client.get_all_games();
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].title, "Updated Sample");
        assert_eq!(games[0].vndb_id.as_deref(), Some("v17"));
        assert!(games[0].is_finished);
        assert!(games[0].is_hidden);
        assert_eq!(games[0].wine_settings, added.wine_settings);
        assert_eq!(games[0].custom_presence, added.custom_presence);

        client.remove_game(added.id).expect("remove game");
        assert!(client.get_all_games().is_empty());

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_settings_persistence_and_three_discord_buttons_validation() {
        let (dir, client) = open_temp_client("settings");

        client
            .save_vndb_token("tok-123".to_string())
            .expect("save token");
        client.set_blur_nsfw(true).expect("set blur");
        client
            .set_discord_rpc_enabled(false)
            .expect("disable discord rpc");
        client
            .set_discord_rpc_buttons(true, false, true)
            .expect("two buttons allowed");

        let err = client
            .set_discord_rpc_buttons(true, true, true)
            .expect_err("three buttons must fail");
        assert_eq!(err.code(), Some("Validation"));

        let settings = client.get_settings();
        assert_eq!(settings.vndb_token.as_deref(), Some("tok-123"));
        assert!(settings.blur_nsfw);
        assert!(!settings.discord_rpc_enabled);
        assert!(settings.discord_btn_vndb_game);
        assert!(!settings.discord_btn_vndb_profile);
        assert!(settings.discord_btn_github);

        drop(client);

        let reopened = PokettoClient::open_at(dir.to_string_lossy().into_owned()).expect("reopen");
        let persisted = reopened.get_settings();
        assert_eq!(persisted.vndb_token.as_deref(), Some("tok-123"));
        assert!(persisted.blur_nsfw);
        assert!(!persisted.discord_rpc_enabled);
        assert!(persisted.discord_btn_vndb_game);
        assert!(!persisted.discord_btn_vndb_profile);
        assert!(persisted.discord_btn_github);

        reopened.clear_vndb_token().expect("clear token");
        assert_eq!(reopened.get_settings().vndb_token, None);

        drop(reopened);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_vndb_cache_clearing_evicts_single_and_all() {
        let (dir, client) = open_temp_client("cache");
        let state = client.core().state();
        let db = client.core().db();

        state
            .vn_mem_cache
            .lock()
            .insert("v1".to_string(), sample_detail("v1", "One"));
        state
            .vn_mem_cache
            .lock()
            .insert("v2".to_string(), sample_detail("v2", "Two"));
        state
            .char_mem_cache
            .lock()
            .insert("v1".to_string(), vec![sample_character("c1", "A")]);
        state
            .char_mem_cache
            .lock()
            .insert("v2".to_string(), vec![sample_character("c2", "B")]);
        db.set_vndb_cache(&format!("{VN_CACHE_PREFIX}v1"), "{}")
            .unwrap();
        db.set_vndb_cache(&format!("{CHAR_CACHE_PREFIX}v1"), "[]")
            .unwrap();
        db.set_vndb_cache(&format!("{VN_CACHE_PREFIX}v2"), "{}")
            .unwrap();
        db.set_vndb_cache(&format!("{CHAR_CACHE_PREFIX}v2"), "[]")
            .unwrap();

        client.clear_vndb_cache("v1".to_string()).expect("clear v1");
        assert!(state.vn_mem_cache.lock().get("v1").is_none());
        assert!(state.char_mem_cache.lock().get("v1").is_none());
        assert!(
            db.get_vndb_cache(&format!("{VN_CACHE_PREFIX}v1"))
                .unwrap()
                .is_none()
        );
        assert!(
            db.get_vndb_cache(&format!("{CHAR_CACHE_PREFIX}v1"))
                .unwrap()
                .is_none()
        );
        assert!(state.vn_mem_cache.lock().get("v2").is_some());
        assert!(state.char_mem_cache.lock().get("v2").is_some());
        assert!(
            db.get_vndb_cache(&format!("{VN_CACHE_PREFIX}v2"))
                .unwrap()
                .is_some()
        );
        assert!(
            db.get_vndb_cache(&format!("{CHAR_CACHE_PREFIX}v2"))
                .unwrap()
                .is_some()
        );

        client.clear_all_cache().expect("clear all");
        assert!(state.vn_mem_cache.lock().is_empty());
        assert!(state.char_mem_cache.lock().is_empty());
        assert!(
            db.get_vndb_cache(&format!("{VN_CACHE_PREFIX}v2"))
                .unwrap()
                .is_none()
        );
        assert!(
            db.get_vndb_cache(&format!("{CHAR_CACHE_PREFIX}v2"))
                .unwrap()
                .is_none()
        );

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_tracking_stop_and_flush_emit_events_to_sink() {
        let (dir, client) = open_temp_client("tracking");
        let (_sub_id, mut rx) = client.sink().subscribe();

        let err = client
            .launch_game("missing-game-id".to_string())
            .expect_err("missing game must fail");
        assert_eq!(err.code(), Some("NotFound"));
        assert!(!client.get_app_exe_path().is_empty());

        let game = client
            .add_local_game("/games/Tracked.exe".to_string())
            .expect("add game");
        let started = Instant::now()
            .checked_sub(Duration::from_secs(65))
            .expect("uptime > 65s");
        *client.core().state().running_game.lock() = Some(RunningGame {
            id: game.id.clone(),
            start_time: started,
            pid: None,
            binary: None,
        });
        assert_eq!(client.poll_running_game(), Some(game.id.clone()));
        assert!(client.get_elapsed_time() >= 65);

        let mins = client.stop_tracking().expect("stop tracking");
        assert!(mins >= 1);
        assert_eq!(client.poll_running_game(), None);

        let first_event = rx.try_recv().expect("playtime event emitted on stop");
        assert!(matches!(
            first_event,
            CoreEvent::PlaytimeUpdated(payload)
                if payload.game_id == game.id && payload.duration_seconds >= 65
        ));

        let started_again = Instant::now()
            .checked_sub(Duration::from_secs(125))
            .expect("uptime > 125s");
        *client.core().state().running_game.lock() = Some(RunningGame {
            id: game.id.clone(),
            start_time: started_again,
            pid: None,
            binary: None,
        });
        let flushed = client
            .flush_running_session_on_exit()
            .expect("flush payload returned");
        assert_eq!(flushed.game_id, game.id);
        assert!(flushed.duration_seconds >= 125);

        let second_event = rx.try_recv().expect("playtime event emitted on flush");
        assert!(matches!(
            second_event,
            CoreEvent::PlaytimeUpdated(payload)
                if payload.game_id == flushed.game_id
                    && payload.duration_seconds == flushed.duration_seconds
        ));

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_wine_and_platform_sync_methods() {
        let (dir, client) = open_temp_client("wine");

        assert!(!client.get_platform().is_empty());
        #[cfg(target_os = "linux")]
        assert_eq!(client.get_platform(), "linux");
        assert!(client.get_available_wine_versions().is_empty());

        client
            .save_global_wine_defaults(
                Some("/games/default-prefix".to_string()),
                Some("/usr/bin/wine".to_string()),
                true,
            )
            .expect("save global wine defaults");
        let defaults = client.get_default_wine_settings();
        assert!(defaults.use_global_prefix);
        assert_eq!(
            defaults.wine_prefix.as_deref(),
            Some("/games/default-prefix")
        );
        assert_eq!(defaults.wine_version.as_deref(), Some("/usr/bin/wine"));
        assert!(defaults.use_steam_runtime);

        let game = client
            .add_local_game("/games/WineGame.exe".to_string())
            .expect("add game");
        let wine_settings = WineSettingsDto {
            use_global_prefix: false,
            wine_prefix: Some("/games/custom".to_string()),
            wine_version: Some("/opt/proton/proton".to_string()),
            wine_type: Some(WineTypeDto::ProtonGE),
            use_steam_runtime: false,
            env_vars: BTreeMap::from([("WINEDEBUG".to_string(), "-all".to_string())]),
        };
        client
            .save_game_wine_settings(game.id.clone(), wine_settings.clone())
            .expect("save game wine settings");
        assert_eq!(client.get_all_games()[0].wine_settings, Some(wine_settings));

        let missing_err = client
            .save_game_wine_settings("missing".to_string(), defaults)
            .expect_err("missing game must fail");
        assert_eq!(missing_err.code(), Some("NotFound"));

        let _ = client.get_default_prefix_path(game.id);
        let _ = client.is_steam_runtime_available();

        let bin_err = client
            .validate_wine_binary("/tmp/poketto-missing-wine-bin-test".to_string())
            .expect_err("missing wine binary must fail");
        assert_eq!(bin_err.code(), Some("ProcessLaunch"));

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_logging_path_and_read_log_file() {
        let (dir, client) = open_temp_client("logs");
        let log_path = PathBuf::from(client.get_log_path().expect("get_log_path"));
        assert_eq!(log_path, DataPaths::for_dir(&dir).log_path);
        assert!(client.read_log_file(None).expect("empty log").is_empty());

        fs::create_dir_all(log_path.parent().unwrap()).expect("create log dir");
        fs::write(&log_path, "line 1\nline 2\nline 3\n").expect("write log file");

        assert_eq!(
            client.read_log_file(Some(2)).expect("tail 2"),
            vec!["line 2".to_string(), "line 3".to_string()]
        );
        assert_eq!(
            client.read_log_file(None).expect("all lines"),
            vec![
                "line 1".to_string(),
                "line 2".to_string(),
                "line 3".to_string()
            ]
        );

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    struct ThreadWaker(std::thread::Thread);

    impl std::task::Wake for ThreadWaker {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }

    fn block_on_non_tokio<F: Future>(fut: F) -> F::Output {
        let waker = std::task::Waker::from(Arc::new(ThreadWaker(std::thread::current())));
        let mut cx = std::task::Context::from_waker(&waker);
        let mut fut = std::pin::pin!(fut);
        loop {
            match fut.as_mut().poll(&mut cx) {
                std::task::Poll::Ready(value) => return value,
                std::task::Poll::Pending => std::thread::park(),
            }
        }
    }

    #[test]
    fn test_run_on_core_dispatches_from_non_tokio_thread_and_maps_errors() {
        assert!(tokio::runtime::Handle::try_current().is_err());
        let (dir, client) = open_temp_client("run-on-core");
        let core = Arc::clone(client.core());

        let value = block_on_non_tokio(run_on_core(Arc::clone(&core), |_c| async move {
            let n = tokio::task::spawn_blocking(|| 42u32)
                .await
                .expect("blocking task");
            Ok(n)
        }))
        .expect("run_on_core ok");
        assert_eq!(value, 42);

        let auth_err = block_on_non_tokio(run_on_core(Arc::clone(&core), |_c| async move {
            Err::<(), _>(poketto_core::error::AppError::AuthRequired(
                "no token".into(),
            ))
        }))
        .expect_err("auth error expected");
        assert_eq!(auth_err.code(), Some("AuthRequired"));
        assert_eq!(auth_err.message(), "no token");

        let join_err = block_on_non_tokio(run_on_core(core, |_c| async move {
            panic!("boom");
            #[allow(unreachable_code)]
            Ok::<(), poketto_core::error::AppError>(())
        }))
        .expect_err("panic must map to JoinError");
        assert_eq!(join_err.code(), Some("Internal"));

        drop(client);
        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_clone_core_rejects_disposed_instance() {
        let (dir, client) = open_temp_client("disposed");
        let instance = Instance::new(client);

        assert!(clone_core(&instance).is_ok());
        instance.dispose();

        let err = match clone_core(&instance) {
            Ok(_) => panic!("disposed instance must fail"),
            Err(err) => err,
        };
        assert!(matches!(err, JsError::Type(_)));

        let call_err = block_on_non_tokio(PokettoClient::vndb_auth_check(instance))
            .expect_err("async method on disposed instance must reject");
        assert!(matches!(call_err, JsError::Type(_)));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_async_vndb_cache_hits_auth_guards_and_wine_refresh_offline() {
        assert!(tokio::runtime::Handle::try_current().is_err());
        let (dir, client) = open_temp_client("async-offline");

        {
            let state = client.core().state();
            state
                .vn_mem_cache
                .lock()
                .insert("v42".to_string(), sample_detail("v42", "Cached VN"));
            let mut ch = sample_character("c42", "Cached Heroine");
            ch.sex = Some(vec![None, Some("f".to_string())]);
            state
                .char_mem_cache
                .lock()
                .insert("v42".to_string(), vec![ch]);
        }

        let instance = Instance::new(client);

        let detail = block_on_non_tokio(PokettoClient::fetch_vndb_detail(
            instance.clone(),
            "v42".to_string(),
            Some(false),
        ))
        .expect("cached detail");
        assert_eq!(detail.id, "v42");
        assert_eq!(detail.title, "Cached VN");

        let chars = block_on_non_tokio(PokettoClient::fetch_vndb_characters(
            instance.clone(),
            "v42".to_string(),
            None,
        ))
        .expect("cached characters");
        assert_eq!(chars.len(), 1);
        assert_eq!(chars[0].sex, Some(vec![None, Some("f".to_string())]));

        assert_eq!(
            block_on_non_tokio(PokettoClient::vndb_auth_check(instance.clone()))
                .expect_err("auth required")
                .code(),
            Some("AuthRequired")
        );
        assert_eq!(
            block_on_non_tokio(PokettoClient::vndb_get_user_vn(
                instance.clone(),
                "v42".to_string()
            ))
            .expect_err("auth required")
            .code(),
            Some("AuthRequired")
        );
        assert_eq!(
            block_on_non_tokio(PokettoClient::vndb_set_status(
                instance.clone(),
                "v42".to_string(),
                1
            ))
            .expect_err("auth required")
            .code(),
            Some("AuthRequired")
        );
        assert_eq!(
            block_on_non_tokio(PokettoClient::vndb_set_vote(
                instance.clone(),
                "v42".to_string(),
                80
            ))
            .expect_err("auth required")
            .code(),
            Some("AuthRequired")
        );
        assert_eq!(
            block_on_non_tokio(PokettoClient::vndb_remove_vote(
                instance.clone(),
                "v42".to_string()
            ))
            .expect_err("auth required")
            .code(),
            Some("AuthRequired")
        );

        let versions = block_on_non_tokio(PokettoClient::refresh_wine_versions(instance.clone()))
            .expect("wine refresh runs on core tokio runtime");
        let _ = versions;

        instance.dispose();
        fs::remove_dir_all(&dir).ok();
    }
}
