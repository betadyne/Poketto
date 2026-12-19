use std::sync::Arc;

use poketto_core::PokettoCore;
use tauri::State;

use crate::error::AppResult;
use crate::models::{WineSettings, WineVersion};

#[tauri::command]
#[specta::specta]
pub fn get_platform(core: State<Arc<PokettoCore>>) -> String {
    core.get_platform()
}

#[tauri::command]
#[specta::specta]
pub fn get_available_wine_versions(core: State<Arc<PokettoCore>>) -> Vec<WineVersion> {
    core.get_available_wine_versions()
}

#[tauri::command]
#[specta::specta]
pub async fn refresh_wine_versions(
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<Vec<WineVersion>> {
    core.refresh_wine_versions().await
}

#[tauri::command]
#[specta::specta]
pub fn get_default_wine_settings(core: State<Arc<PokettoCore>>) -> WineSettings {
    core.get_default_wine_settings()
}

#[tauri::command]
#[specta::specta]
pub fn get_default_prefix_path(game_id: String, core: State<Arc<PokettoCore>>) -> String {
    core.get_default_prefix_path(&game_id)
}

#[tauri::command]
#[specta::specta]
pub fn save_game_wine_settings(
    game_id: String,
    wine_settings: WineSettings,
    core: State<Arc<PokettoCore>>,
) -> AppResult<()> {
    core.save_game_wine_settings(&game_id, wine_settings)
}

#[tauri::command]
#[specta::specta]
pub fn save_global_wine_defaults(
    prefix: Option<String>,
    binary: Option<String>,
    use_steam_runtime: bool,
    core: State<Arc<PokettoCore>>,
) -> AppResult<()> {
    core.save_global_wine_defaults(prefix, binary, use_steam_runtime)
}

#[tauri::command]
#[specta::specta]
pub fn is_steam_runtime_available(core: State<Arc<PokettoCore>>) -> bool {
    core.is_steam_runtime_available()
}

#[tauri::command]
#[specta::specta]
pub fn validate_wine_binary(
    binary_path: String,
    core: State<Arc<PokettoCore>>,
) -> AppResult<String> {
    core.validate_wine_binary(&binary_path)
}
