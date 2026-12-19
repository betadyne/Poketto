use crate::database::save_settings_at;
use crate::error::{AppError, AppResult};
use crate::models::AppSettings;
use crate::state::AppState;
use crate::DataPaths;

pub fn get_settings(state: &AppState) -> AppSettings {
    state.settings.lock().clone()
}

pub fn save_vndb_token(state: &AppState, paths: &DataPaths, token: String) -> AppResult<()> {
    let mut settings = state.settings.lock();
    settings.vndb_token = Some(token);
    save_settings_at(&paths.settings_path, &settings)?;
    Ok(())
}

pub fn clear_vndb_token(state: &AppState, paths: &DataPaths) -> AppResult<()> {
    let mut settings = state.settings.lock();
    settings.vndb_token = None;
    settings.vndb_user_id = None;
    save_settings_at(&paths.settings_path, &settings)?;
    Ok(())
}

pub fn set_blur_nsfw(state: &AppState, paths: &DataPaths, blur: bool) -> AppResult<()> {
    let mut settings = state.settings.lock();
    settings.blur_nsfw = blur;
    save_settings_at(&paths.settings_path, &settings)?;
    Ok(())
}

pub fn set_discord_rpc_enabled(
    state: &AppState,
    paths: &DataPaths,
    enabled: bool,
) -> AppResult<()> {
    let mut settings = state.settings.lock();
    settings.discord_rpc_enabled = enabled;

    if !enabled {
        let _ = state.discord_rpc.clear_activity();
    }

    save_settings_at(&paths.settings_path, &settings)?;
    Ok(())
}

pub fn set_discord_rpc_buttons(
    state: &AppState,
    paths: &DataPaths,
    vndb_game: bool,
    vndb_profile: bool,
    github: bool,
) -> AppResult<()> {
    let active_count = [vndb_game, vndb_profile, github]
        .iter()
        .filter(|&&x| x)
        .count();
    if active_count > 2 {
        return Err(AppError::Validation(
            "Maximum 2 Discord buttons can be active".to_string(),
        ));
    }

    let mut settings = state.settings.lock();
    settings.discord_btn_vndb_game = vndb_game;
    settings.discord_btn_vndb_profile = vndb_profile;
    settings.discord_btn_github = github;
    save_settings_at(&paths.settings_path, &settings)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{create_http_client, load_settings_at};
    use crate::error::AppError;
    use std::fs;
    use std::path::PathBuf;

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "poketto-settings-svc-{prefix}-{}-{}",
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
    fn test_save_and_clear_vndb_token_persists_atomically() {
        let dir = unique_temp_dir("token");
        let paths = DataPaths::for_dir(&dir);
        let state = AppState::new(AppSettings::default(), create_http_client());

        save_vndb_token(&state, &paths, "secret-token".to_string()).expect("save token");
        assert_eq!(
            get_settings(&state).vndb_token.as_deref(),
            Some("secret-token")
        );
        assert_eq!(
            load_settings_at(&paths.settings_path).vndb_token.as_deref(),
            Some("secret-token")
        );

        state.settings.lock().vndb_user_id = Some("u123".to_string());
        clear_vndb_token(&state, &paths).expect("clear token");
        let current = get_settings(&state);
        assert!(current.vndb_token.is_none());
        assert!(current.vndb_user_id.is_none());
        let disk = load_settings_at(&paths.settings_path);
        assert!(disk.vndb_token.is_none());
        assert!(disk.vndb_user_id.is_none());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_set_blur_nsfw_and_discord_rpc_enabled_persists() {
        let dir = unique_temp_dir("flags");
        let paths = DataPaths::for_dir(&dir);
        let state = AppState::new(AppSettings::default(), create_http_client());

        set_blur_nsfw(&state, &paths, true).expect("set blur");
        set_discord_rpc_enabled(&state, &paths, false).expect("disable rpc");

        let disk = load_settings_at(&paths.settings_path);
        assert!(disk.blur_nsfw);
        assert!(!disk.discord_rpc_enabled);
        assert!(get_settings(&state).blur_nsfw);
        assert!(!get_settings(&state).discord_rpc_enabled);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_set_discord_rpc_buttons_accepts_up_to_two_and_rejects_three() {
        let dir = unique_temp_dir("buttons");
        let paths = DataPaths::for_dir(&dir);
        let state = AppState::new(AppSettings::default(), create_http_client());

        set_discord_rpc_buttons(&state, &paths, true, false, true).expect("two buttons valid");
        let saved = load_settings_at(&paths.settings_path);
        assert!(saved.discord_btn_vndb_game);
        assert!(!saved.discord_btn_vndb_profile);
        assert!(saved.discord_btn_github);

        let err = set_discord_rpc_buttons(&state, &paths, true, true, true)
            .expect_err("three buttons must fail");
        assert!(matches!(err, AppError::Validation(_)));
        assert_eq!(err.kind(), "Validation");

        let unchanged = get_settings(&state);
        assert!(unchanged.discord_btn_vndb_game);
        assert!(!unchanged.discord_btn_vndb_profile);
        assert!(unchanged.discord_btn_github);

        fs::remove_dir_all(&dir).ok();
    }
}
