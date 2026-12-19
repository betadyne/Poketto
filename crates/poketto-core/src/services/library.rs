use std::path::PathBuf;
use uuid::Uuid;

use crate::database::AppDatabase;
use crate::error::AppResult;
use crate::models::GameMetadata;

pub fn get_all_games(db: &AppDatabase) -> Vec<GameMetadata> {
    match db.get_all_games() {
        Ok(games) => games,
        Err(e) => {
            log::error!("Failed to load games from database: {e}");
            Vec::new()
        }
    }
}

pub fn add_local_game(db: &AppDatabase, path: String) -> AppResult<GameMetadata> {
    let path_buf = PathBuf::from(&path);
    let title = path_buf
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Unknown Game")
        .to_string();

    let game = GameMetadata {
        id: Uuid::new_v4().to_string(),
        title,
        path,
        vndb_id: None,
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
    };

    db.insert_game(&game)?;

    Ok(game)
}

pub fn remove_game(db: &AppDatabase, id: &str) -> AppResult<()> {
    db.delete_game(id)?;
    Ok(())
}

pub fn update_game(db: &AppDatabase, game: &GameMetadata) -> AppResult<()> {
    db.update_game(game)?;
    Ok(())
}

pub fn set_game_hidden(db: &AppDatabase, id: &str, hidden: bool) -> AppResult<()> {
    if let Some(mut game) = db.get_game_by_id(id)? {
        game.is_hidden = hidden;
        db.update_game(&game)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_local_game_derives_title_and_persists() {
        let db = AppDatabase::open_in_memory().expect("in-memory db");
        let added = add_local_game(&db, "/games/KoiChoco/KoiChoco.exe".to_string())
            .expect("add local game");

        assert_ne!(added.id, Uuid::nil().to_string());
        assert_eq!(added.title, "KoiChoco");
        assert_eq!(added.path, "/games/KoiChoco/KoiChoco.exe");
        assert_eq!(added.play_time, 0);
        assert!(!added.is_hidden);

        let all = get_all_games(&db);
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, added.id);
    }

    #[test]
    fn test_add_local_game_falls_back_to_unknown_game_title() {
        let db = AppDatabase::open_in_memory().expect("in-memory db");
        let added = add_local_game(&db, String::new()).expect("add empty path");
        assert_eq!(added.title, "Unknown Game");
    }

    #[test]
    fn test_update_hide_and_remove_game_roundtrip() {
        let db = AppDatabase::open_in_memory().expect("in-memory db");
        let mut game = add_local_game(&db, "/games/vn.exe".to_string()).expect("add");

        game.title = "Updated VN".to_string();
        game.vndb_id = Some("v42".to_string());
        update_game(&db, &game).expect("update");

        set_game_hidden(&db, &game.id, true).expect("hide");
        let loaded = db.get_game_by_id(&game.id).unwrap().expect("game exists");
        assert_eq!(loaded.title, "Updated VN");
        assert_eq!(loaded.vndb_id.as_deref(), Some("v42"));
        assert!(loaded.is_hidden);

        set_game_hidden(&db, "missing-id", true).expect("hide missing is no-op");

        remove_game(&db, &game.id).expect("remove");
        assert!(get_all_games(&db).is_empty());
    }
}
