use std::sync::Arc;

use poketto_core::PokettoCore;
use tauri::State;

use crate::error::AppResult;
use crate::models::AppSettings;

#[tauri::command]
#[specta::specta]
pub fn init_app(core: State<Arc<PokettoCore>>) {
    core.init_app();
}

#[tauri::command]
#[specta::specta]
pub fn get_settings(core: State<Arc<PokettoCore>>) -> AppSettings {
    core.get_settings()
}

#[tauri::command]
#[specta::specta]
pub fn save_vndb_token(token: String, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.save_vndb_token(token)
}

#[tauri::command]
#[specta::specta]
pub fn clear_vndb_token(core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.clear_vndb_token()
}

#[tauri::command]
#[specta::specta]
pub fn set_blur_nsfw(blur: bool, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.set_blur_nsfw(blur)
}

#[tauri::command]
#[specta::specta]
pub fn set_discord_rpc_enabled(enabled: bool, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.set_discord_rpc_enabled(enabled)
}

#[tauri::command]
#[specta::specta]
pub fn set_discord_rpc_buttons(
    vndb_game: bool,
    vndb_profile: bool,
    github: bool,
    core: State<Arc<PokettoCore>>,
) -> AppResult<()> {
    core.set_discord_rpc_buttons(vndb_game, vndb_profile, github)
}
