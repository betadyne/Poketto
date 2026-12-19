use std::sync::Arc;

use poketto_core::PokettoCore;
use tauri::State;

use crate::error::AppResult;

#[tauri::command]
#[specta::specta]
pub fn launch_game(id: String, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.launch_game(&id)
}

#[tauri::command]
#[specta::specta]
pub fn stop_tracking(core: State<Arc<PokettoCore>>) -> AppResult<u64> {
    core.stop_tracking()
}

#[tauri::command]
#[specta::specta]
pub fn get_app_exe_path(core: State<Arc<PokettoCore>>) -> String {
    core.get_app_exe_path()
}

#[tauri::command]
#[specta::specta]
pub fn poll_running_game(core: State<Arc<PokettoCore>>) -> Option<String> {
    core.poll_running_game()
}

#[tauri::command]
#[specta::specta]
pub fn get_elapsed_time(core: State<Arc<PokettoCore>>) -> u64 {
    core.get_elapsed_time()
}
