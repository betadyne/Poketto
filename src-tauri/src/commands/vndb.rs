use std::sync::Arc;

use poketto_core::PokettoCore;
use tauri::State;

use crate::error::AppResult;
use crate::models::{
    VndbAuthInfo, VndbCharacter, VndbSearchResult, VndbUserListItem, VndbVnDetail,
};

#[tauri::command]
#[specta::specta]
pub async fn search_vndb(
    query: String,
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<Vec<VndbSearchResult>> {
    core.search_vndb(&query).await
}

#[tauri::command]
#[specta::specta]
pub async fn fetch_vndb_detail(
    vndb_id: String,
    force_refresh: Option<bool>,
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<VndbVnDetail> {
    core.fetch_vndb_detail(&vndb_id, force_refresh).await
}

#[tauri::command]
#[specta::specta]
pub async fn fetch_vndb_characters(
    vndb_id: String,
    force_refresh: Option<bool>,
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<Vec<VndbCharacter>> {
    core.fetch_vndb_characters(&vndb_id, force_refresh).await
}

#[tauri::command]
#[specta::specta]
pub fn clear_vndb_cache(vndb_id: String, core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.clear_vndb_cache(&vndb_id)
}

#[tauri::command]
#[specta::specta]
pub fn clear_all_cache(core: State<Arc<PokettoCore>>) -> AppResult<()> {
    core.clear_all_cache()
}

#[tauri::command]
#[specta::specta]
pub async fn vndb_auth_check(core: State<'_, Arc<PokettoCore>>) -> AppResult<VndbAuthInfo> {
    core.vndb_auth_check().await
}

#[tauri::command]
#[specta::specta]
pub async fn vndb_get_user_vn(
    vndb_id: String,
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<Option<VndbUserListItem>> {
    core.vndb_get_user_vn(&vndb_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn vndb_set_status(
    vndb_id: String,
    label_id: i32,
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<()> {
    core.vndb_set_status(&vndb_id, label_id).await
}

#[tauri::command]
#[specta::specta]
pub async fn vndb_set_vote(
    vndb_id: String,
    vote: i32,
    core: State<'_, Arc<PokettoCore>>,
) -> AppResult<()> {
    core.vndb_set_vote(&vndb_id, vote).await
}

#[tauri::command]
#[specta::specta]
pub async fn vndb_remove_vote(vndb_id: String, core: State<'_, Arc<PokettoCore>>) -> AppResult<()> {
    core.vndb_remove_vote(&vndb_id).await
}
