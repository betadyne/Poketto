use std::sync::Arc;

use poketto_core::PokettoCore;
use tauri::State;

use crate::error::AppResult;
use crate::models::GameMetadata;

#[tauri::command]
#[specta::specta]
pub fn get_all_games(core: State<Arc<PokettoCore>>) -> Vec<GameMetadata> {
    core.get_all_games()
}

#[tauri::command]
#[specta::specta]
pub fn add_local_game(path: String, core: State<Arc<PokettoCore>>) -> AppResult<GameMetadata> {
    core.add_local_game(path)
}

#[tauri::command]
#[specta::specta]
pub fn remove_game(id: String, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.remove_game(&id)
}

#[tauri::command]
#[specta::specta]
pub fn update_game(game: GameMetadata, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.update_game(&game)
}

#[tauri::command]
#[specta::specta]
pub fn set_game_hidden(id: String, hidden: bool, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.set_game_hidden(&id, hidden)
}
