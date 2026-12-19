use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use sysinfo::{Pid, ProcessesToUpdate, System};

use crate::database::{record_daily_playtime_at, AppDatabase};
use crate::events::{CoreEvent, EventSink};
use crate::models::{GameExitedPayload, PlaytimeUpdatedPayload};
use crate::state::{AppState, Settle};
use crate::DataPaths;

const WAIT_TIMEOUT: Duration = Duration::from_secs(60);
const POLL_INTERVAL: Duration = Duration::from_secs(2);
pub const NATIVE_HANDOVER_SECS: u64 = 10;

#[derive(Clone)]
pub struct WatchContext {
    pub state: Arc<AppState>,
    pub db: Arc<AppDatabase>,
    pub paths: DataPaths,
    pub event_sink: Arc<dyn EventSink>,
    pub runtime: tokio::runtime::Handle,
}

pub fn spawn_steam_watcher(
    ctx: WatchContext,
    game_id: String,
    exe_path: String,
    start_time: Instant,
) {
    let handle = ctx.runtime.clone();
    handle.spawn(async move {
        let Some(binary) = binary_file_name(&exe_path) else {
            log::warn!("Steam watcher aborted, cannot read binary name from: {exe_path}");
            return;
        };
        let mut system = System::new();
        if !wait_for_process(&mut system, &binary).await {
            log::warn!("Steam watcher timed out waiting for process: {binary} (game={game_id})");
            if ctx.state.settle_running(&game_id, start_time) == Settle::Mine {
                clear_presence(&ctx.state);
                emit_exited(ctx.event_sink.as_ref(), &game_id, 0);
            }
            return;
        }
        let started = Instant::now();
        watch_until_exit(&mut system, &binary).await;
        let seconds = started.elapsed().as_secs().min(i64::MAX as u64) as i64;
        settle_finished_session(&ctx, &game_id, start_time, seconds);
    });
}

pub fn settle_finished_session(
    ctx: &WatchContext,
    game_id: &str,
    start_time: Instant,
    seconds: i64,
) {
    match ctx.state.settle_running(game_id, start_time) {
        Settle::Mine => {
            persist_session(&ctx.db, &ctx.paths, game_id, seconds);
            emit_playtime_updated(ctx.event_sink.as_ref(), game_id, seconds);
            clear_presence(&ctx.state);
            emit_exited(ctx.event_sink.as_ref(), game_id, seconds.max(0) as u64 / 60);
        }
        Settle::Replaced => {
            persist_session(&ctx.db, &ctx.paths, game_id, seconds);
            emit_playtime_updated(ctx.event_sink.as_ref(), game_id, seconds);
        }
        Settle::Gone => {}
    }
}

pub fn persist_session(db: &AppDatabase, paths: &DataPaths, game_id: &str, seconds: i64) {
    let seconds = seconds.max(0);
    let minutes = seconds as u64 / 60;
    match db.add_playtime(game_id, seconds) {
        Ok(()) => log::info!("Saved playtime session: game={game_id} seconds={seconds}"),
        Err(e) => log::error!("Failed to save game playtime: {e}"),
    }
    record_daily_playtime_at(&paths.daily_playtime_path, game_id, minutes);
}

pub fn kill_session_processes(pid: Option<u32>, binary: Option<&str>) {
    let mut system = System::new();
    system.refresh_processes(ProcessesToUpdate::All, false);
    let mut killed = 0;
    if let Some(pid) = pid {
        killed += kill_process_tree(&system, Pid::from_u32(pid));
    }
    if let Some(binary) = binary {
        for process in system.processes().values() {
            if process_matches(&process.name().to_string_lossy(), binary) && process.kill() {
                killed += 1;
            }
        }
    }
    log::info!("Stop terminated {killed} process(es)");
}

fn kill_process_tree(system: &System, root: Pid) -> usize {
    let processes = system.processes();
    if !processes.contains_key(&root) {
        return 0;
    }
    let mut order = vec![root];
    let mut index = 0;
    while index < order.len() {
        let parent = order[index];
        index += 1;
        for (pid, process) in processes.iter() {
            if process.parent() == Some(parent) && !order.contains(pid) {
                order.push(*pid);
            }
        }
    }
    let mut killed = 0;
    for pid in order.iter().rev() {
        if let Some(process) = processes.get(pid) {
            if process.kill() {
                killed += 1;
            }
        }
    }
    killed
}

fn clear_presence(state: &AppState) {
    if let Err(e) = state.discord_rpc.clear_activity() {
        log::warn!("Failed to clear Discord activity: {e}");
    }
}

pub fn emit_exited(sink: &dyn EventSink, game_id: &str, play_minutes: u64) {
    sink.emit(CoreEvent::GameExited(GameExitedPayload {
        game_id: game_id.to_string(),
        play_minutes,
    }));
}

pub fn emit_playtime_updated(sink: &dyn EventSink, game_id: &str, seconds: i64) {
    sink.emit(CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
        game_id: game_id.to_string(),
        duration_seconds: seconds.max(0) as u64,
    }));
}

async fn wait_for_process(system: &mut System, binary: &str) -> bool {
    let deadline = Instant::now() + WAIT_TIMEOUT;
    while Instant::now() < deadline {
        if refresh_and_match(system, binary).await {
            return true;
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
    false
}

async fn watch_until_exit(system: &mut System, binary: &str) {
    while refresh_and_match(system, binary).await {
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

async fn refresh_and_match(system: &mut System, binary: &str) -> bool {
    let mut owned = std::mem::replace(system, System::new());
    let binary = binary.to_string();
    let (back, running) = tokio::task::spawn_blocking(move || {
        owned.refresh_processes(ProcessesToUpdate::All, true);
        let running = owned
            .processes()
            .values()
            .any(|process| process_matches(&process.name().to_string_lossy(), &binary));
        (owned, running)
    })
    .await
    .unwrap_or_else(|_| (System::new(), false));
    *system = back;
    running
}

pub fn binary_file_name(exe_path: &str) -> Option<String> {
    Path::new(exe_path)
        .file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.to_string())
}

fn truncated_comm(binary: &str) -> &str {
    let mut end = binary.len().min(15);
    while !binary.is_char_boundary(end) {
        end -= 1;
    }
    &binary[..end]
}

pub fn process_matches(process_name: &str, binary: &str) -> bool {
    let process_name = process_name.to_lowercase();
    let binary = binary.to_lowercase();
    process_name == binary || linux_comm_matches(&process_name, &binary)
}

#[cfg(target_os = "linux")]
fn linux_comm_matches(process_name: &str, binary: &str) -> bool {
    process_name == truncated_comm(binary)
}

#[cfg(not(target_os = "linux"))]
fn linux_comm_matches(_process_name: &str, _binary: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{create_http_client, load_daily_playtime_at};
    use crate::events::{CoreEvent, RecordingEventSink};
    use crate::models::{
        AppSettings, GameExitedPayload, GameMetadata, PlaytimeUpdatedPayload, RunningGame,
    };
    use std::fs;
    use std::path::PathBuf;
    use std::time::Duration;

    fn unique_temp_dir(prefix: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "poketto-watch-{prefix}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn sample_game(id: &str) -> GameMetadata {
        GameMetadata {
            id: id.to_string(),
            title: "Watch Test".to_string(),
            path: "/games/watch.exe".to_string(),
            vndb_id: None,
            steam_app_id: None,
            discord_status: None,
            cover_url: None,
            play_time: 10,
            is_finished: false,
            last_played: None,
            is_hidden: false,
            show_spoilers: false,
            game_type: None,
            wine_settings: None,
            custom_presence: None,
        }
    }

    #[test]
    fn test_persist_session_updates_sqlite_and_isolated_daily_playtime() {
        let dir = unique_temp_dir("persist");
        let paths = DataPaths::for_dir(&dir);
        let db = AppDatabase::open_at(&paths.db_path).expect("open temp db");
        db.insert_game(&sample_game("g1")).expect("insert game");

        persist_session(&db, &paths, "g1", 180);

        let loaded = db.get_game_by_id("g1").unwrap().expect("game exists");
        assert_eq!(loaded.play_time, 13);

        let daily = load_daily_playtime_at(&paths.daily_playtime_path);
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        assert_eq!(daily.games["g1"][&today], 3);

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_emit_playtime_updated_and_exited_deliver_events_to_sink() {
        let sink = RecordingEventSink::new();

        emit_playtime_updated(&sink, "g1", 185);
        emit_playtime_updated(&sink, "g1", -5);
        emit_exited(&sink, "g1", 3);

        assert_eq!(
            sink.events(),
            vec![
                CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
                    game_id: "g1".to_string(),
                    duration_seconds: 185,
                }),
                CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
                    game_id: "g1".to_string(),
                    duration_seconds: 0,
                }),
                CoreEvent::GameExited(GameExitedPayload {
                    game_id: "g1".to_string(),
                    play_minutes: 3,
                }),
            ]
        );
    }

    #[tokio::test]
    async fn test_settle_finished_session_mine_persists_and_emits_both_events() {
        let dir = unique_temp_dir("settle-mine");
        let paths = DataPaths::for_dir(&dir);
        let db = Arc::new(AppDatabase::open_at(&paths.db_path).expect("open db"));
        db.insert_game(&sample_game("g1")).expect("insert");
        let state = Arc::new(AppState::new(AppSettings::default(), create_http_client()));
        let sink = Arc::new(RecordingEventSink::new());
        let start = Instant::now();
        *state.running_game.lock() = Some(RunningGame {
            id: "g1".to_string(),
            start_time: start,
            pid: None,
            binary: Some("watch.exe".to_string()),
        });

        let ctx = WatchContext {
            state: Arc::clone(&state),
            db: Arc::clone(&db),
            paths: paths.clone(),
            event_sink: sink.clone(),
            runtime: tokio::runtime::Handle::current(),
        };

        settle_finished_session(&ctx, "g1", start, 240);

        assert!(state.running_game.lock().is_none());
        let loaded = db.get_game_by_id("g1").unwrap().expect("game exists");
        assert_eq!(loaded.play_time, 14);
        assert_eq!(
            sink.events(),
            vec![
                CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
                    game_id: "g1".to_string(),
                    duration_seconds: 240,
                }),
                CoreEvent::GameExited(GameExitedPayload {
                    game_id: "g1".to_string(),
                    play_minutes: 4,
                }),
            ]
        );

        fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn test_settle_finished_session_replaced_persists_without_exiting_active_game() {
        let dir = unique_temp_dir("settle-replaced");
        let paths = DataPaths::for_dir(&dir);
        let db = Arc::new(AppDatabase::open_at(&paths.db_path).expect("open db"));
        db.insert_game(&sample_game("g1")).expect("insert");
        let state = Arc::new(AppState::new(AppSettings::default(), create_http_client()));
        let sink = Arc::new(RecordingEventSink::new());
        let old_start = Instant::now();
        let new_start = old_start + Duration::from_secs(5);
        *state.running_game.lock() = Some(RunningGame {
            id: "g2".to_string(),
            start_time: new_start,
            pid: None,
            binary: None,
        });

        let ctx = WatchContext {
            state: Arc::clone(&state),
            db: Arc::clone(&db),
            paths: paths.clone(),
            event_sink: sink.clone(),
            runtime: tokio::runtime::Handle::current(),
        };

        settle_finished_session(&ctx, "g1", old_start, 120);

        assert_eq!(
            state.running_game.lock().as_ref().map(|r| r.id.as_str()),
            Some("g2")
        );
        let loaded = db.get_game_by_id("g1").unwrap().expect("game exists");
        assert_eq!(loaded.play_time, 12);
        assert_eq!(
            sink.events(),
            vec![CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload {
                game_id: "g1".to_string(),
                duration_seconds: 120,
            })]
        );

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_binary_file_name() {
        assert_eq!(
            binary_file_name("/home/user/games/game.exe"),
            Some("game.exe".to_string())
        );
        assert_eq!(binary_file_name("game.exe"), Some("game.exe".to_string()));
        assert_eq!(binary_file_name(""), None);
        assert_eq!(
            binary_file_name("/home/user/games/"),
            Some("games".to_string())
        );
    }

    #[test]
    fn test_process_matches_case_insensitive() {
        assert!(process_matches("Game.EXE", "game.exe"));
        assert!(process_matches("game.exe", "GAME.EXE"));
        assert!(!process_matches("other.exe", "game.exe"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn test_process_matches_truncated_comm() {
        assert!(process_matches(
            "abcdefghijklmno",
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ.EXE"
        ));
        assert!(!process_matches(
            "abcdefghijklmnX",
            "abcdefghijklmnopqrstuvwxyz.exe"
        ));
    }

    #[cfg(not(target_os = "linux"))]
    #[test]
    fn test_process_requires_exact_name() {
        assert!(!process_matches(
            "abcdefghijklmno",
            "abcdefghijklmnopqrstuvwxyz.exe"
        ));
    }

    #[test]
    fn test_truncated_comm_respects_char_boundary() {
        assert_eq!(truncated_comm("short.exe"), "short.exe");
        assert_eq!(truncated_comm("1234567890123456"), "123456789012345");
        let wide = "éééééééé.exe";
        let cut = truncated_comm(wide);
        assert!(wide.starts_with(cut));
        assert!(cut.len() <= 15);
    }

    #[tokio::test]
    async fn test_absent_process_reports_not_running() {
        let mut system = System::new();
        assert!(!refresh_and_match(&mut system, "poketto-definitely-not-running-9f8c").await);
    }

    #[cfg(unix)]
    #[test]
    fn test_kill_process_tree_terminates_descendants() {
        use std::process::Command;
        use sysinfo::ProcessesToUpdate;

        let mut child = Command::new("sh")
            .args(["-c", "sleep 60"])
            .spawn()
            .expect("spawn sleeper");
        let mut system = System::new();
        system.refresh_processes(ProcessesToUpdate::All, false);
        kill_process_tree(&system, Pid::from_u32(child.id()));
        let deadline = Instant::now() + Duration::from_secs(10);
        let exited = loop {
            if Instant::now() >= deadline {
                break false;
            }
            match child.try_wait() {
                Ok(Some(_)) => break true,
                Ok(None) => std::thread::sleep(Duration::from_millis(50)),
                Err(_) => break false,
            }
        };
        let _ = child.kill();
        let _ = child.wait();
        assert!(exited, "process tree survived kill");
    }
}
