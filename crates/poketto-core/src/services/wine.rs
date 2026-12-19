use crate::database::{save_settings_at, AppDatabase};
use crate::error::{AppError, AppResult};
use crate::models::{WineSettings, WineVersion};
use crate::state::AppState;
use crate::DataPaths;

#[cfg(target_os = "linux")]
use crate::wine;

pub fn get_platform() -> String {
    #[cfg(target_os = "linux")]
    {
        "linux".to_string()
    }
    #[cfg(target_os = "windows")]
    {
        "windows".to_string()
    }
    #[cfg(target_os = "macos")]
    {
        "macos".to_string()
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        "unknown".to_string()
    }
}

pub fn get_available_wine_versions(state: &AppState) -> Vec<WineVersion> {
    #[cfg(target_os = "linux")]
    {
        state.wine_versions.lock().clone()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = state;
        Vec::new()
    }
}

pub async fn refresh_wine_versions(state: &AppState) -> AppResult<Vec<WineVersion>> {
    #[cfg(target_os = "linux")]
    {
        let versions = tokio::task::spawn_blocking(wine::get_all_wine_versions)
            .await
            .unwrap_or_default();
        let mut cache = state.wine_versions.lock();
        *cache = versions.clone();
        Ok(versions)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = state;
        Ok(Vec::new())
    }
}

pub fn get_default_wine_settings(state: &AppState) -> WineSettings {
    let settings = state.settings.lock();

    let mut wine_settings = WineSettings {
        use_global_prefix: true,
        wine_prefix: settings.default_wine_prefix.clone(),
        wine_version: settings.default_wine_binary.clone(),
        wine_type: None,
        use_steam_runtime: settings.use_steam_runtime,
        env_vars: std::collections::HashMap::new(),
    };

    #[cfg(target_os = "linux")]
    if wine_settings.wine_version.is_none() {
        if let Some(default_wine) = wine::get_default_wine() {
            wine_settings.wine_version = Some(default_wine.binary_path);
            wine_settings.wine_type = Some(default_wine.wine_type);
        }
    }

    wine_settings
}

pub fn get_default_prefix_path(db: &AppDatabase, game_id: &str) -> String {
    #[cfg(target_os = "linux")]
    {
        let vndb_id: Option<String> = db
            .get_game_by_id(game_id)
            .ok()
            .flatten()
            .and_then(|game| game.vndb_id);
        wine::get_default_prefix_path(game_id, vndb_id.as_deref())
            .to_str()
            .unwrap_or("")
            .to_string()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (db, game_id);
        String::new()
    }
}

pub fn save_game_wine_settings(
    db: &AppDatabase,
    game_id: &str,
    wine_settings: WineSettings,
) -> AppResult<()> {
    let mut game = db
        .get_game_by_id(game_id)?
        .ok_or_else(|| AppError::NotFound("Game not found".into()))?;

    game.wine_settings = Some(wine_settings);

    db.update_game(&game)?;

    Ok(())
}

pub fn save_global_wine_defaults(
    state: &AppState,
    paths: &DataPaths,
    prefix: Option<String>,
    binary: Option<String>,
    use_steam_runtime: bool,
) -> AppResult<()> {
    let mut settings = state.settings.lock();

    settings.default_wine_prefix = prefix;
    settings.default_wine_binary = binary;
    settings.use_steam_runtime = use_steam_runtime;

    save_settings_at(&paths.settings_path, &settings)?;

    Ok(())
}

pub fn is_steam_runtime_available() -> bool {
    #[cfg(target_os = "linux")]
    {
        wine::is_steam_runtime_available()
    }
    #[cfg(not(target_os = "linux"))]
    {
        false
    }
}

pub fn validate_wine_binary(binary_path: &str) -> AppResult<String> {
    #[cfg(target_os = "linux")]
    {
        wine::validate_wine_binary(binary_path).map_err(AppError::ProcessLaunch)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = binary_path;
        Err(AppError::ProcessLaunch(
            "Wine is only supported on Linux".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{create_http_client, load_settings_at};
    use crate::error::AppError;
    use crate::models::{AppSettings, GameMetadata, WineType};
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "poketto-wine-svc-{prefix}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn sample_game(id: &str, vndb_id: Option<&str>) -> GameMetadata {
        GameMetadata {
            id: id.to_string(),
            title: "Sample".to_string(),
            path: "/games/sample.exe".to_string(),
            vndb_id: vndb_id.map(String::from),
            steam_app_id: None,
            discord_status: None,
            cover_url: None,
            play_time: 0,
            is_finished: false,
            last_played: None,
            is_hidden: false,
            show_spoilers: false,
            game_type: None,
            wine_settings: None,
            custom_presence: None,
        }
    }

    #[test]
    fn test_get_platform_returns_current_os_name() {
        #[cfg(target_os = "linux")]
        assert_eq!(get_platform(), "linux");
        #[cfg(target_os = "windows")]
        assert_eq!(get_platform(), "windows");
        #[cfg(target_os = "macos")]
        assert_eq!(get_platform(), "macos");
    }

    #[test]
    fn test_save_game_wine_settings_updates_existing_and_rejects_missing() {
        let db = AppDatabase::open_in_memory().expect("in-memory db");
        db.insert_game(&sample_game("g1", Some("v99")))
            .expect("insert");

        let wine_settings = WineSettings {
            use_global_prefix: false,
            wine_prefix: Some("/tmp/custom-prefix".to_string()),
            wine_version: Some("/opt/proton/proton".to_string()),
            wine_type: Some(WineType::ProtonGE),
            use_steam_runtime: true,
            env_vars: HashMap::from([("DXVK_HUD".to_string(), "1".to_string())]),
        };

        save_game_wine_settings(&db, "g1", wine_settings.clone()).expect("save wine settings");
        let loaded = db.get_game_by_id("g1").unwrap().expect("game exists");
        let saved = loaded.wine_settings.expect("wine settings stored");
        assert_eq!(saved.wine_prefix, wine_settings.wine_prefix);
        assert_eq!(saved.wine_version, wine_settings.wine_version);
        assert_eq!(saved.wine_type, Some(WineType::ProtonGE));
        assert!(saved.use_steam_runtime);

        let err = save_game_wine_settings(&db, "missing", wine_settings)
            .expect_err("missing game must fail");
        assert!(matches!(err, AppError::NotFound(_)));
    }

    #[test]
    fn test_save_global_wine_defaults_persists_and_reflects_in_default_wine_settings() {
        let dir = unique_temp_dir("defaults");
        let paths = DataPaths::for_dir(&dir);
        let state = AppState::new(AppSettings::default(), create_http_client());

        save_global_wine_defaults(
            &state,
            &paths,
            Some("/games/global-prefix".to_string()),
            Some("/usr/bin/wine".to_string()),
            true,
        )
        .expect("save defaults");

        let disk = load_settings_at(&paths.settings_path);
        assert_eq!(
            disk.default_wine_prefix.as_deref(),
            Some("/games/global-prefix")
        );
        assert_eq!(disk.default_wine_binary.as_deref(), Some("/usr/bin/wine"));
        assert!(disk.use_steam_runtime);

        let defaults = get_default_wine_settings(&state);
        assert!(defaults.use_global_prefix);
        assert_eq!(
            defaults.wine_prefix.as_deref(),
            Some("/games/global-prefix")
        );
        assert_eq!(defaults.wine_version.as_deref(), Some("/usr/bin/wine"));
        assert!(defaults.use_steam_runtime);

        fs::remove_dir_all(&dir).ok();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_get_default_prefix_path_uses_game_vndb_id_when_present() {
        let db = AppDatabase::open_in_memory().expect("in-memory db");
        db.insert_game(&sample_game("abc12345-uuid", Some("v777")))
            .expect("insert");

        let prefix = get_default_prefix_path(&db, "abc12345-uuid");
        assert!(prefix.ends_with("v777"));

        let fallback = get_default_prefix_path(&db, "def67890-uuid");
        assert!(fallback.ends_with("def67890"));
    }

    #[test]
    fn test_validate_wine_binary_maps_missing_path_to_process_launch_error() {
        let err = validate_wine_binary("/tmp/poketto-missing-wine-bin-9f8c")
            .expect_err("missing binary must error");
        assert!(matches!(err, AppError::ProcessLaunch(_)));
    }
}
