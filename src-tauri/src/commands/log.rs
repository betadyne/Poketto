use std::sync::Arc;

use poketto_core::PokettoCore;
use tauri::State;

use crate::error::AppResult;

#[tauri::command]
#[specta::specta]
pub fn read_log_file(
    limit: Option<usize>,
    core: State<Arc<PokettoCore>>,
) -> AppResult<Vec<String>> {
    core.read_log_file(limit)
}

#[tauri::command]
#[specta::specta]
pub fn get_log_path(core: State<Arc<PokettoCore>>) -> AppResult<String> {
    core.get_log_path()
}
