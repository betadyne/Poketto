use parking_lot::Mutex;
use std::collections::HashMap;
use std::time::Instant;

use crate::discord::DiscordRpc;
use crate::models::{AppSettings, RunningGame, VndbCharacter, VndbVnDetail, WineVersion};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Settle {
    Mine,
    Replaced,
    Gone,
}

pub(crate) fn settle_running_slot(
    slot: &mut Option<RunningGame>,
    id: &str,
    start_time: Instant,
) -> Settle {
    match slot {
        Some(running) if running.id == id && running.start_time == start_time => {
            *slot = None;
            Settle::Mine
        }
        Some(_) => Settle::Replaced,
        None => Settle::Gone,
    }
}

pub struct AppState {
    pub running_game: Mutex<Option<RunningGame>>,
    pub settings: Mutex<AppSettings>,
    pub vn_mem_cache: Mutex<HashMap<String, VndbVnDetail>>,
    pub char_mem_cache: Mutex<HashMap<String, Vec<VndbCharacter>>>,
    pub wine_versions: Mutex<Vec<WineVersion>>,
    pub http_client: reqwest::Client,
    pub discord_rpc: DiscordRpc,
}

impl AppState {
    pub fn new(settings: AppSettings, http_client: reqwest::Client) -> Self {
        Self {
            running_game: Mutex::new(None),
            settings: Mutex::new(settings),
            vn_mem_cache: Mutex::new(HashMap::new()),
            char_mem_cache: Mutex::new(HashMap::new()),
            wine_versions: Mutex::new(Vec::new()),
            http_client,
            discord_rpc: DiscordRpc::new(),
        }
    }

    pub fn settle_running(&self, id: &str, start_time: Instant) -> Settle {
        settle_running_slot(&mut self.running_game.lock(), id, start_time)
    }

    pub fn is_current_session(&self, id: &str, start_time: Instant) -> bool {
        is_current_slot(&self.running_game.lock(), id, start_time)
    }
}

pub(crate) fn is_current_slot(slot: &Option<RunningGame>, id: &str, start_time: Instant) -> bool {
    slot.as_ref()
        .is_some_and(|running| running.id == id && running.start_time == start_time)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::create_http_client;

    fn running(id: &str) -> RunningGame {
        RunningGame {
            id: id.to_string(),
            start_time: Instant::now(),
            pid: None,
            binary: None,
        }
    }

    #[test]
    fn test_app_state_new_initializes_with_injected_settings_and_empty_caches() {
        let settings = AppSettings {
            vndb_token: Some("tok-abc".to_string()),
            vndb_user_id: Some("u99".to_string()),
            blur_nsfw: true,
            discord_rpc_enabled: false,
            ..Default::default()
        };
        let state = AppState::new(settings, create_http_client());

        let stored = state.settings.lock();
        assert_eq!(stored.vndb_token.as_deref(), Some("tok-abc"));
        assert_eq!(stored.vndb_user_id.as_deref(), Some("u99"));
        assert!(stored.blur_nsfw);
        assert!(!stored.discord_rpc_enabled);
        drop(stored);

        assert!(state.running_game.lock().is_none());
        assert!(state.vn_mem_cache.lock().is_empty());
        assert!(state.char_mem_cache.lock().is_empty());
        assert!(state.wine_versions.lock().is_empty());
    }

    #[test]
    fn test_settle_mine_takes_slot() {
        let session = running("game-1");
        let mut slot = Some(session);
        let start = slot.as_ref().expect("session set").start_time;
        assert_eq!(
            settle_running_slot(&mut slot, "game-1", start),
            Settle::Mine
        );
        assert!(slot.is_none());
    }

    #[test]
    fn test_settle_replaced_keeps_newer_session() {
        let session = running("game-1");
        let mut slot = Some(session);
        assert_eq!(
            settle_running_slot(&mut slot, "game-1", Instant::now()),
            Settle::Replaced
        );
        assert!(slot.is_some());
        assert_eq!(
            settle_running_slot(&mut slot, "game-2", Instant::now()),
            Settle::Replaced
        );
        assert!(slot.is_some());
    }

    #[test]
    fn test_settle_gone_skips_missing_session() {
        let mut slot: Option<RunningGame> = None;
        assert_eq!(
            settle_running_slot(&mut slot, "game-1", Instant::now()),
            Settle::Gone
        );
    }

    #[test]
    fn test_is_current_session_matches_id_and_start() {
        let session = running("game-1");
        let start = session.start_time;
        let slot = Some(session);
        assert!(is_current_slot(&slot, "game-1", start));
        let later = start + std::time::Duration::from_secs(3600);
        assert!(!is_current_slot(&slot, "game-1", later));
        assert!(!is_current_slot(&slot, "game-2", start));
        assert!(!is_current_slot(&None, "game-1", start));
    }
}
