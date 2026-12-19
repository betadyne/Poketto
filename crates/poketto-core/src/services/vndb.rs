use crate::database::{save_settings_at, AppDatabase, CHAR_CACHE_PREFIX, VN_CACHE_PREFIX};
use crate::error::{AppError, AppResult};
use crate::models::{
    VndbAuthInfo, VndbCharacter, VndbResponse, VndbSearchResult, VndbUserListItem, VndbVnDetail,
};
use crate::state::AppState;
use crate::DataPaths;

fn extract_token(state: &AppState) -> AppResult<String> {
    state
        .settings
        .lock()
        .vndb_token
        .clone()
        .ok_or_else(|| AppError::AuthRequired("No VNDB token".into()))
}

fn status_labels_unset(label_id: i32) -> Vec<i32> {
    [1, 2, 3, 4, 5]
        .into_iter()
        .filter(|&x| x != label_id)
        .collect()
}

fn build_status_patch_body(label_id: i32) -> serde_json::Value {
    serde_json::json!({
        "labels_set": [label_id],
        "labels_unset": status_labels_unset(label_id)
    })
}

fn build_vote_patch_body(vote: Option<i32>) -> serde_json::Value {
    serde_json::json!({ "vote": vote })
}

async fn vndb_authenticated_patch(
    state: &AppState,
    url: &str,
    body: serde_json::Value,
) -> AppResult<()> {
    let token = extract_token(state)?;

    let response = state
        .http_client
        .patch(url)
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Token {}", token))
        .json(&body)
        .send()
        .await?;

    if !response.status().is_success() {
        let err = response.text().await.unwrap_or_default();
        return Err(AppError::VndbApi(format!("VNDB API error: {}", err)));
    }
    Ok(())
}

fn vn_cache_key(vndb_id: &str) -> String {
    format!("{VN_CACHE_PREFIX}{vndb_id}")
}

fn char_cache_key(vndb_id: &str) -> String {
    format!("{CHAR_CACHE_PREFIX}{vndb_id}")
}

fn read_json_cache<T: serde::de::DeserializeOwned + Clone>(
    db: &AppDatabase,
    key: &str,
) -> Option<T> {
    match db.get_vndb_cache(key) {
        Ok(Some(json)) => match serde_json::from_str(&json) {
            Ok(value) => Some(value),
            Err(e) => {
                log::warn!("Discarding corrupt VNDB cache entry {key}: {e}");
                None
            }
        },
        Ok(None) => None,
        Err(e) => {
            log::warn!("VNDB disk cache read failed: {e}");
            None
        }
    }
}

fn write_json_cache<T: serde::Serialize>(db: &AppDatabase, key: &str, value: &T) {
    match serde_json::to_string(value) {
        Ok(json) => {
            if let Err(e) = db.set_vndb_cache(key, &json) {
                log::warn!("VNDB disk cache write failed: {e}");
            }
        }
        Err(e) => log::warn!("VNDB cache serialization failed: {e}"),
    }
}

pub async fn search_vndb(state: &AppState, query: &str) -> AppResult<Vec<VndbSearchResult>> {
    let body = serde_json::json!({
        "filters": ["search", "=", query],
        "fields": "id, title, image.url, released, rating",
        "results": 10
    });

    let response = state
        .http_client
        .post("https://api.vndb.org/kana/vn")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let vndb_response: VndbResponse<VndbSearchResult> = response.json().await?;
    Ok(vndb_response.results)
}

pub async fn fetch_vndb_detail(
    state: &AppState,
    db: &AppDatabase,
    vndb_id: &str,
    force_refresh: Option<bool>,
) -> AppResult<VndbVnDetail> {
    let refresh = force_refresh.unwrap_or(false);

    if !refresh {
        if let Some(cached) = state.vn_mem_cache.lock().get(vndb_id).cloned() {
            return Ok(cached);
        }
    }

    if !refresh {
        if let Some(cached) = read_json_cache::<VndbVnDetail>(db, &vn_cache_key(vndb_id)) {
            state
                .vn_mem_cache
                .lock()
                .insert(vndb_id.to_string(), cached.clone());
            return Ok(cached);
        }
    }

    let body = serde_json::json!({
        "filters": ["id", "=", vndb_id],
        "fields": "id, title, image.url, image.sexual, image.violence, released, rating, description, length, length_minutes, tags.id, tags.name, tags.rating, tags.spoiler, developers.id, developers.name",
        "results": 1
    });

    let response = state
        .http_client
        .post("https://api.vndb.org/kana/vn")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let vndb_response: VndbResponse<VndbVnDetail> = response.json().await?;
    let detail = vndb_response
        .results
        .into_iter()
        .next()
        .ok_or_else(|| AppError::NotFound("VN not found".into()))?;

    state
        .vn_mem_cache
        .lock()
        .insert(vndb_id.to_string(), detail.clone());

    write_json_cache(db, &vn_cache_key(vndb_id), &detail);

    Ok(detail)
}

pub async fn fetch_vndb_characters(
    state: &AppState,
    db: &AppDatabase,
    vndb_id: &str,
    force_refresh: Option<bool>,
) -> AppResult<Vec<VndbCharacter>> {
    let refresh = force_refresh.unwrap_or(false);

    if !refresh {
        if let Some(cached) = state.char_mem_cache.lock().get(vndb_id).cloned() {
            return Ok(cached);
        }
    }

    if !refresh {
        if let Some(cached) = read_json_cache::<Vec<VndbCharacter>>(db, &char_cache_key(vndb_id)) {
            state
                .char_mem_cache
                .lock()
                .insert(vndb_id.to_string(), cached.clone());
            return Ok(cached);
        }
    }

    let body = serde_json::json!({
        "filters": ["vn", "=", ["id", "=", vndb_id]],
        "fields": "id, name, original, aliases, image.url, image.sexual, image.violence, description, blood_type, height, weight, bust, waist, hips, cup, age, birthday, sex, vns.id, vns.role, vns.spoiler, traits.id, traits.name, traits.group_id, traits.group_name, traits.spoiler",
        "results": 50
    });

    let response = state
        .http_client
        .post("https://api.vndb.org/kana/character")
        .header("Content-Type", "application/json")
        .json(&body)
        .send()
        .await?;

    let vndb_response: VndbResponse<VndbCharacter> = response.json().await?;
    let chars = vndb_response.results;

    state
        .char_mem_cache
        .lock()
        .insert(vndb_id.to_string(), chars.clone());

    write_json_cache(db, &char_cache_key(vndb_id), &chars);

    Ok(chars)
}

pub fn clear_vndb_cache(state: &AppState, db: &AppDatabase, vndb_id: &str) -> AppResult<()> {
    state.vn_mem_cache.lock().remove(vndb_id);
    state.char_mem_cache.lock().remove(vndb_id);

    db.delete_vndb_cache(&vn_cache_key(vndb_id))?;
    db.delete_vndb_cache(&char_cache_key(vndb_id))?;
    Ok(())
}

pub fn clear_all_cache(state: &AppState, db: &AppDatabase) -> AppResult<()> {
    state.vn_mem_cache.lock().clear();
    state.char_mem_cache.lock().clear();

    db.clear_vndb_cache()?;
    log::info!("VNDB cache cleared successfully");
    Ok(())
}

pub async fn vndb_auth_check(state: &AppState, paths: &DataPaths) -> AppResult<VndbAuthInfo> {
    let token = state
        .settings
        .lock()
        .vndb_token
        .clone()
        .ok_or_else(|| AppError::AuthRequired("No VNDB token configured".into()))?;

    let response = state
        .http_client
        .get("https://api.vndb.org/kana/authinfo")
        .header("Authorization", format!("Token {}", token))
        .send()
        .await?;

    if !response.status().is_success() {
        return Err(AppError::AuthRequired("Invalid token".into()));
    }

    let auth_info: VndbAuthInfo = response.json().await?;

    let mut settings = state.settings.lock();
    settings.vndb_user_id = Some(auth_info.id.clone());
    let _ = save_settings_at(&paths.settings_path, &settings);

    Ok(auth_info)
}

pub async fn vndb_get_user_vn(
    state: &AppState,
    vndb_id: &str,
) -> AppResult<Option<VndbUserListItem>> {
    let token = extract_token(state)?;
    let user_id = state
        .settings
        .lock()
        .vndb_user_id
        .clone()
        .ok_or_else(|| AppError::AuthRequired("Not authenticated".into()))?;

    let body = serde_json::json!({
        "user": user_id,
        "filters": ["id", "=", vndb_id],
        "fields": "id, vote, labels.id, labels.label, started, finished",
        "results": 1
    });

    let response = state
        .http_client
        .post("https://api.vndb.org/kana/ulist")
        .header("Content-Type", "application/json")
        .header("Authorization", format!("Token {}", token))
        .json(&body)
        .send()
        .await?;

    let vndb_response: VndbResponse<VndbUserListItem> = response.json().await?;
    Ok(vndb_response.results.into_iter().next())
}

pub async fn vndb_set_status(state: &AppState, vndb_id: &str, label_id: i32) -> AppResult<()> {
    vndb_authenticated_patch(
        state,
        &format!("https://api.vndb.org/kana/ulist/{}", vndb_id),
        build_status_patch_body(label_id),
    )
    .await
}

pub async fn vndb_set_vote(state: &AppState, vndb_id: &str, vote: i32) -> AppResult<()> {
    vndb_authenticated_patch(
        state,
        &format!("https://api.vndb.org/kana/ulist/{}", vndb_id),
        build_vote_patch_body(Some(vote)),
    )
    .await
}

pub async fn vndb_remove_vote(state: &AppState, vndb_id: &str) -> AppResult<()> {
    vndb_authenticated_patch(
        state,
        &format!("https://api.vndb.org/kana/ulist/{}", vndb_id),
        build_vote_patch_body(None),
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::create_http_client;
    use crate::models::AppSettings;
    use std::path::PathBuf;

    fn sample_detail(id: &str, title: &str) -> VndbVnDetail {
        VndbVnDetail {
            id: id.to_string(),
            title: title.to_string(),
            image: None,
            released: Some("2020-01-01".to_string()),
            rating: Some(85.0),
            description: Some("Test description".to_string()),
            length: Some(3),
            length_minutes: Some(600),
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
            sex: Some(vec![Some("f".to_string())]),
            vns: None,
            traits: None,
        }
    }

    #[tokio::test]
    async fn test_fetch_vndb_detail_prefers_memory_cache_over_disk() {
        let state = AppState::new(AppSettings::default(), create_http_client());
        let db = AppDatabase::open_in_memory().expect("in-memory db");

        state
            .vn_mem_cache
            .lock()
            .insert("v1".to_string(), sample_detail("v1", "Memory Title"));
        let disk_json = serde_json::to_string(&sample_detail("v1", "Disk Title")).unwrap();
        db.set_vndb_cache(&vn_cache_key("v1"), &disk_json).unwrap();

        let result = fetch_vndb_detail(&state, &db, "v1", Some(false))
            .await
            .expect("should hit memory cache");
        assert_eq!(result.title, "Memory Title");
    }

    #[tokio::test]
    async fn test_fetch_vndb_detail_reads_disk_cache_and_backfills_memory() {
        let state = AppState::new(AppSettings::default(), create_http_client());
        let db = AppDatabase::open_in_memory().expect("in-memory db");

        let disk_json = serde_json::to_string(&sample_detail("v2", "Disk Only")).unwrap();
        db.set_vndb_cache(&vn_cache_key("v2"), &disk_json).unwrap();
        assert!(state.vn_mem_cache.lock().get("v2").is_none());

        let result = fetch_vndb_detail(&state, &db, "v2", None)
            .await
            .expect("should hit disk cache");
        assert_eq!(result.title, "Disk Only");
        assert_eq!(
            state
                .vn_mem_cache
                .lock()
                .get("v2")
                .map(|d| d.title.as_str()),
            Some("Disk Only")
        );
    }

    #[tokio::test]
    async fn test_fetch_vndb_characters_reads_memory_and_disk_with_backfill() {
        let state = AppState::new(AppSettings::default(), create_http_client());
        let db = AppDatabase::open_in_memory().expect("in-memory db");

        state
            .char_mem_cache
            .lock()
            .insert("v1".to_string(), vec![sample_character("c1", "Mem Char")]);
        let mem_hit = fetch_vndb_characters(&state, &db, "v1", Some(false))
            .await
            .expect("should hit memory cache");
        assert_eq!(mem_hit.len(), 1);
        assert_eq!(mem_hit[0].name, "Mem Char");

        let disk_chars = vec![sample_character("c2", "Disk Char")];
        let disk_json = serde_json::to_string(&disk_chars).unwrap();
        db.set_vndb_cache(&char_cache_key("v2"), &disk_json)
            .unwrap();
        assert!(state.char_mem_cache.lock().get("v2").is_none());

        let disk_hit = fetch_vndb_characters(&state, &db, "v2", None)
            .await
            .expect("should hit disk cache");
        assert_eq!(disk_hit.len(), 1);
        assert_eq!(disk_hit[0].name, "Disk Char");
        assert_eq!(
            state
                .char_mem_cache
                .lock()
                .get("v2")
                .and_then(|chars| chars.first())
                .map(|c| c.name.as_str()),
            Some("Disk Char")
        );
    }

    #[test]
    fn test_read_json_cache_discards_corrupt_json_gracefully() {
        let db = AppDatabase::open_in_memory().expect("in-memory db");
        let valid_json = serde_json::to_string(&sample_detail("v1", "Valid")).unwrap();
        db.set_vndb_cache(&vn_cache_key("v1"), &valid_json).unwrap();
        db.set_vndb_cache(&vn_cache_key("bad"), "{not-valid-json")
            .unwrap();

        let valid: Option<VndbVnDetail> = read_json_cache(&db, &vn_cache_key("v1"));
        assert_eq!(valid.map(|d| d.title), Some("Valid".to_string()));

        let corrupt: Option<VndbVnDetail> = read_json_cache(&db, &vn_cache_key("bad"));
        assert!(corrupt.is_none());
    }

    #[test]
    fn test_clear_vndb_cache_evicts_single_vn_from_both_layers() {
        let state = AppState::new(AppSettings::default(), create_http_client());
        let db = AppDatabase::open_in_memory().expect("in-memory db");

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
            .insert("v1".to_string(), vec![sample_character("c1", "One")]);
        state
            .char_mem_cache
            .lock()
            .insert("v2".to_string(), vec![sample_character("c2", "Two")]);
        db.set_vndb_cache(&vn_cache_key("v1"), "{}").unwrap();
        db.set_vndb_cache(&char_cache_key("v1"), "[]").unwrap();
        db.set_vndb_cache(&vn_cache_key("v2"), "{}").unwrap();
        db.set_vndb_cache(&char_cache_key("v2"), "[]").unwrap();

        clear_vndb_cache(&state, &db, "v1").expect("clear v1 cache");

        assert!(state.vn_mem_cache.lock().get("v1").is_none());
        assert!(state.char_mem_cache.lock().get("v1").is_none());
        assert!(db.get_vndb_cache(&vn_cache_key("v1")).unwrap().is_none());
        assert!(db.get_vndb_cache(&char_cache_key("v1")).unwrap().is_none());

        assert!(state.vn_mem_cache.lock().get("v2").is_some());
        assert!(state.char_mem_cache.lock().get("v2").is_some());
        assert!(db.get_vndb_cache(&vn_cache_key("v2")).unwrap().is_some());
        assert!(db.get_vndb_cache(&char_cache_key("v2")).unwrap().is_some());
    }

    #[test]
    fn test_clear_all_cache_evicts_all_entries_from_both_layers() {
        let state = AppState::new(AppSettings::default(), create_http_client());
        let db = AppDatabase::open_in_memory().expect("in-memory db");

        state
            .vn_mem_cache
            .lock()
            .insert("v1".to_string(), sample_detail("v1", "One"));
        state
            .char_mem_cache
            .lock()
            .insert("v2".to_string(), vec![sample_character("c2", "Two")]);
        db.set_vndb_cache(&vn_cache_key("v1"), "{}").unwrap();
        db.set_vndb_cache(&char_cache_key("v2"), "[]").unwrap();

        clear_all_cache(&state, &db).expect("clear all cache");

        assert!(state.vn_mem_cache.lock().is_empty());
        assert!(state.char_mem_cache.lock().is_empty());
        assert!(db.get_vndb_cache(&vn_cache_key("v1")).unwrap().is_none());
        assert!(db.get_vndb_cache(&char_cache_key("v2")).unwrap().is_none());
    }

    #[tokio::test]
    async fn test_auth_guards_require_token_and_user_id() {
        let paths = DataPaths::for_dir(&PathBuf::from("/tmp/poketto-vndb-auth-test"));
        let state = AppState::new(AppSettings::default(), create_http_client());

        assert!(matches!(
            vndb_auth_check(&state, &paths).await,
            Err(AppError::AuthRequired(_))
        ));
        assert!(matches!(
            vndb_get_user_vn(&state, "v1").await,
            Err(AppError::AuthRequired(_))
        ));
        assert!(matches!(
            vndb_set_status(&state, "v1", 1).await,
            Err(AppError::AuthRequired(_))
        ));
        assert!(matches!(
            vndb_set_vote(&state, "v1", 80).await,
            Err(AppError::AuthRequired(_))
        ));
        assert!(matches!(
            vndb_remove_vote(&state, "v1").await,
            Err(AppError::AuthRequired(_))
        ));

        state.settings.lock().vndb_token = Some("tok-only".to_string());
        assert!(matches!(
            vndb_get_user_vn(&state, "v1").await,
            Err(AppError::AuthRequired(_))
        ));
    }

    #[test]
    fn test_status_labels_unset_and_patch_bodies() {
        assert_eq!(status_labels_unset(1), vec![2, 3, 4, 5]);
        assert_eq!(status_labels_unset(3), vec![1, 2, 4, 5]);
        assert_eq!(status_labels_unset(5), vec![1, 2, 3, 4]);

        assert_eq!(
            build_status_patch_body(2),
            serde_json::json!({
                "labels_set": [2],
                "labels_unset": [1, 3, 4, 5]
            })
        );
        assert_eq!(
            build_vote_patch_body(Some(85)),
            serde_json::json!({ "vote": 85 })
        );
        assert_eq!(
            build_vote_patch_body(None),
            serde_json::json!({ "vote": null })
        );
    }
}
