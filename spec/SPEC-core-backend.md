# Spec: core-backend — V1

Module ID: `core-backend` (from [capability-map.md](./capability-map.md))
Status: approved

## Objective

Extract Poketto's entire Rust backend domain logic, persistence layer, external integrations, logging, and game process lifecycle out of `src-tauri/` into a standalone, Tauri-free library crate (`crates/poketto-core`).

### Why

- Decouples all business logic from Tauri (`tauri::AppHandle`, `tauri::State`, `tauri::Emitter`, `tauri::async_runtime`, `tauri-plugin-log`) so both the legacy Tauri shell (during coexistence on `feature/nsh-migration`) and the upcoming NSH `v0.10.1` native module (`ext/poketto-native` in `nsh-bridge`) share a single source of truth (One-Version Rule).
- Enables fast, deterministic, headless TDD via `cargo test` without initializing any GUI, WebView, or OS windowing runtime, and without touching the developer's real `~/.local/share/Poketto` directory.

### Consumers & User Stories

1. **As `nsh-bridge` (`ext/poketto-native`)**, I want a Tauri-free `PokettoCore` facade and `EventSink` trait so I can expose all Poketto capabilities to NSH TSX via `#[native_module]` and `Callback` subscriptions.
2. **As `src-tauri` (during coexistence)**, I want `src-tauri/src/` to delegate all 38 existing IPC commands and close-flush handling to `poketto-core` (with an optional `specta` feature) so existing Tauri builds, `src/bindings.ts`, and tests stay green until final cutover.
3. **As an existing Poketto user**, I want my existing `poketto.db`, `settings.json`, `daily_playtime.json`, and Wine prefixes to load and persist identically with zero data loss or schema breakage.

## Tech Stack

- **Language & Toolchain:** Rust edition `2021`, `rust-version = "1.98"`, pinned via `rust-toolchain.toml` (`stable`, `clippy`, `rustfmt`).
- **Core Dependencies (pinned to match existing verified versions in `src-tauri/Cargo.toml`):**
  - `rusqlite = { version = "0.40", features = ["bundled"] }`
  - `tokio = { version = "1", features = ["rt-multi-thread", "sync", "process", "macros", "time"] }`
  - `reqwest = { version = "0.13", default-features = false, features = ["rustls", "json", "http2"] }`
  - `serde = { version = "1.0", features = ["derive"] }`
  - `serde_json = "1.0"`
  - `parking_lot = "0.12"`
  - `thiserror = "2"`
  - `log = "0.4"`
  - `chrono = { version = "0.4", features = ["serde"] }`
  - `dirs = "6"`
  - `uuid = { version = "1", features = ["v4", "serde"] }`
  - `sysinfo = "0.39"`
  - `discord-rich-presence = { git = "https://github.com/vionya/discord-rich-presence", rev = "cf51648ef0745da8c56d5da9a5e9d64135a1735c" }`
- **Optional Feature (coexistence only):**
  - `specta = ["dep:specta"]` using `specta = { version = "=2.0.0-rc.25", features = ["derive"], optional = true }`.
- **Forbidden Dependencies in `poketto-core`:** Zero `tauri*` or `nsh*` crates.

## Commands

Run Rust commands with rustup (`~/.cargo/bin`) first in `PATH`:

```bash
Check core:     cargo check --manifest-path crates/poketto-core/Cargo.toml
Check core+sp:  cargo check --manifest-path crates/poketto-core/Cargo.toml --all-features
Clippy core:    cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings
Format check:   cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check
Test core:      cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features
Test focused:   cargo test --manifest-path crates/poketto-core/Cargo.toml <test_name>
Check tauri:    cargo check --manifest-path src-tauri/Cargo.toml
Clippy tauri:   cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
Format tauri:   cargo fmt --manifest-path src-tauri/Cargo.toml --check
Test tauri:     cargo test --manifest-path src-tauri/Cargo.toml
Frontend tests: npm test
```

## Project Structure

```text
crates/
└── poketto-core/
    ├── Cargo.toml                  # Tauri-free library crate with optional `specta` feature
    └── src/
        ├── lib.rs                  # Public exports, PokettoCore facade, DataPaths
        ├── models.rs               # Domain structs & enums (cfg_attr specta::Type)
        ├── error.rs                # AppError, AppResult<T>, kind/message helpers
        ├── events.rs               # CoreEvent enum, EventSink trait, NoopEventSink
        ├── database.rs             # AppDatabase (SQLite WAL), atomic JSON stores, HTTP client builder
        ├── state.rs                # AppState, Settle, running-session state helpers
        ├── logging.rs              # Tauri-free rotating file logger (5 MiB cap, [YYYY-MM-DD][HH:MM:SS][target][LEVEL] msg) & log reader
        ├── discord.rs              # DiscordRpc, PresenceContext, placeholder resolver
        ├── steam_watch.rs          # Process watcher, handover tracking, process-tree killer
        ├── wine/                   # Linux Wine/Proton detection, validation, prefixes, Steam runtime
        │   ├── mod.rs
        │   ├── classify.rs
        │   ├── detect.rs
        │   ├── prefix.rs
        │   ├── scan.rs
        │   └── steam.rs
        └── services/               # Cohesive domain logic called by PokettoCore
            ├── mod.rs
            ├── library.rs          # Game CRUD & hide toggle
            ├── settings.rs         # Settings & Discord RPC toggle/button validation
            ├── vndb.rs             # VNDB search, 2-tier cached detail/chars, auth, ulist/vote mutations
            ├── launcher.rs         # Game/Steam/Wine/Proton spawning, stop tracking, close-flush
            └── wine.rs             # Platform query, wine version cache/refresh, defaults & validation

src-tauri/
├── Cargo.toml                      # Depends on `poketto-core = { path = "../crates/poketto-core", features = ["specta"] }`
└── src/
    ├── lib.rs                      # Thin Tauri app wiring + TauriEventSink + specta export
    └── commands/                   # Thin #[tauri::command] #[specta::specta] wrappers delegating to PokettoCore
```

## Boundary Contract

`core-backend` owns the public Rust API consumed by `nsh-bridge` and `src-tauri`.

### Configuration & Dependency Injection

- **`DataPaths`**:
  - `data_dir: PathBuf` (defaults to `dirs::data_local_dir().unwrap_or(".").join("Poketto")`)
  - `db_path: PathBuf` (`<data_dir>/poketto.db`)
  - `settings_path: PathBuf` (`<data_dir>/settings.json`)
  - `daily_playtime_path: PathBuf` (`<data_dir>/daily_playtime.json`)
  - `legacy_games_json_path: PathBuf` (`<data_dir>/games.json`)
  - `log_path: PathBuf` (defaults to `<data_dir>/logs/Poketto.log`; overridable by host, e.g., Tauri's `app_log_dir()/Poketto.log`)
  - `DataPaths::for_dir(dir: &Path) -> Self` for isolated temporary test directories.
- **`CoreEvent` & `EventSink`**:
  - `CoreEvent::GameExited(GameExitedPayload)`
  - `CoreEvent::PlaytimeUpdated(PlaytimeUpdatedPayload)`
  - `pub trait EventSink: Send + Sync + 'static { fn emit(&self, event: CoreEvent); }`
  - `NoopEventSink` default implementation for tests or headless callers.
- **Async Runtime Handle**:
  - `PokettoCore::new(paths: DataPaths, event_sink: Arc<dyn EventSink>, runtime: tokio::runtime::Handle) -> Self`
  - `PokettoCore::new_standalone(paths: DataPaths, event_sink: Arc<dyn EventSink>) -> AppResult<Self>` (creates and owns an internal multi-thread `tokio::runtime::Runtime` for callers such as NSH `nshm` that do not run inside an external Tokio runtime).
  - Database open failure in constructors MUST log the error and fall back to `AppDatabase::open_in_memory()`, never panic or abort startup.

### Domain Surface (`PokettoCore` Methods)

All 38 existing backend operations plus lifecycle helpers are exposed with consistent `AppResult<T>` or infallible return types:

- **Library:** `get_all_games() -> Vec<GameMetadata>`, `add_local_game(path: String) -> AppResult<GameMetadata>`, `remove_game(id: String) -> AppResult<()>`, `update_game(game: GameMetadata) -> AppResult<()>`, `set_game_hidden(id: String, hidden: bool) -> AppResult<()>`
- **Settings:** `get_settings() -> AppSettings`, `save_vndb_token(token: String) -> AppResult<()>`, `clear_vndb_token() -> AppResult<()>`, `set_blur_nsfw(blur: bool) -> AppResult<()>`, `set_discord_rpc_enabled(enabled: bool) -> AppResult<()>`, `set_discord_rpc_buttons(vndb_game: bool, vndb_profile: bool, github: bool) -> AppResult<()>`
- **VNDB:** `async search_vndb(query: String) -> AppResult<Vec<VndbSearchResult>>`, `async fetch_vndb_detail(vndb_id: String, force_refresh: Option<bool>) -> AppResult<VndbVnDetail>`, `async fetch_vndb_characters(vndb_id: String, force_refresh: Option<bool>) -> AppResult<Vec<VndbCharacter>>`, `clear_vndb_cache(vndb_id: String) -> AppResult<()>`, `clear_all_cache() -> AppResult<()>`, `async vndb_auth_check() -> AppResult<VndbAuthInfo>`, `async vndb_get_user_vn(vndb_id: String) -> AppResult<Option<VndbUserListItem>>`, `async vndb_set_status(vndb_id: String, label_id: i32) -> AppResult<()>`, `async vndb_set_vote(vndb_id: String, vote: i32) -> AppResult<()>`, `async vndb_remove_vote(vndb_id: String) -> AppResult<()>`
- **Launcher & Session Tracking:** `launch_game(id: String) -> AppResult<()>`, `stop_tracking() -> AppResult<u64>`, `poll_running_game() -> Option<String>`, `get_elapsed_time() -> u64`, `flush_running_session_on_exit() -> Option<PlaytimeUpdatedPayload>`, `get_app_exe_path() -> String`
- **Wine & Platform:** `get_platform() -> String`, `start_wine_scan_background()`, `get_available_wine_versions() -> Vec<WineVersion>`, `async refresh_wine_versions() -> AppResult<Vec<WineVersion>>`, `get_default_wine_settings() -> WineSettings`, `get_default_prefix_path(game_id: String) -> String`, `save_game_wine_settings(game_id: String, wine_settings: WineSettings) -> AppResult<()>`, `save_global_wine_defaults(prefix: Option<String>, binary: Option<String>, use_steam_runtime: bool) -> AppResult<()>`, `is_steam_runtime_available() -> bool`, `validate_wine_binary(binary_path: String) -> AppResult<String>`
- **Logging:** `init_file_logger(log_path: PathBuf) -> AppResult<()>`, `read_log_file(limit: Option<usize>) -> AppResult<Vec<String>>`, `get_log_path() -> AppResult<String>` (default standalone `DataPaths::default().log_path` = `<data_local_dir>/Poketto/logs/Poketto.log`; 5 MiB rotation `Poketto.log` -> `Poketto.log.1`)

### Error & Format Contracts

- `AppError` preserves all 9 variants (`Io`, `Json`, `Http`, `Database`, `NotFound`, `VndbApi`, `AuthRequired`, `ProcessLaunch`, `Validation`), `From` impls, display strings, and adds `pub fn kind(&self) -> &'static str` and `pub fn message(&self) -> String`.
- File logger outputs lines strictly matching `[YYYY-MM-DD][HH:MM:SS][<target>][<LEVEL>] <message>` so the Logs view parser parses them identically across Tauri and NSH. Before appending a line, if the active file size plus the incoming entry exceeds `5 * 1024 * 1024` bytes (5 MiB; injectable cap for deterministic tests), it rotates `Poketto.log` to `Poketto.log.1` (replacing any prior `.1` backup) and starts a fresh `Poketto.log`.
- JSON persistence uses `atomic_write` (temp file + `sync_all` + `rename`) and identical field names/serde defaults.
- SQLite uses `poketto.db` with identical tables (`games`, `playtime_sessions`, `vndb_cache`, `schema_meta`), WAL mode, `foreign_keys = ON`, `named_params!`, and `conn.transaction()?` for multi-statement writes.

## Code Style

No inline, block, or doc comments in production code (per `AGENTS.md`). Clone state out of `parking_lot::Mutex` before awaiting; propagate errors with `?`.

```rust
use std::sync::Arc;

use crate::error::{AppError, AppResult};
use crate::events::{CoreEvent, EventSink};
use crate::models::PlaytimeUpdatedPayload;

pub fn flush_session(
    state: &crate::state::AppState,
    db: &crate::database::AppDatabase,
    paths: &crate::DataPaths,
    sink: &Arc<dyn EventSink>,
) -> AppResult<Option<PlaytimeUpdatedPayload>> {
    let Some(running) = state.running_game.lock().take() else {
        return Ok(None);
    };
    let seconds = running.start_time.elapsed().as_secs().min(i64::MAX as u64) as i64;
    db.add_playtime(&running.id, seconds)?;
    crate::database::record_daily_playtime_at(
        &paths.daily_playtime_path,
        &running.id,
        seconds.max(0) as u64 / 60,
    );
    let payload = PlaytimeUpdatedPayload {
        game_id: running.id,
        duration_seconds: seconds.max(0) as u64,
    };
    sink.emit(CoreEvent::PlaytimeUpdated(payload.clone()));
    Ok(Some(payload))
}
```

## Testing Strategy

- **Approach:** Strict TDD (Red-Green-Refactor) for all new abstractions and refactored services (`DataPaths`, `EventSink`, `logging`, `PokettoCore` lifecycle/flush/stop/VNDB cache/settings/library/wine delegation).
- **Test Levels:**
  - **Small (Unit):** Domain models, `AppError` conversions/kind/message, `Settle` session state machine, log line formatting & tail limiting, Discord placeholder/button formatting, Wine classification/prefix sanitization, Steam URL & process matching.
  - **Medium (Integration):** Real in-memory or temp-dir SQLite `AppDatabase` + temp-dir `DataPaths` + recording `EventSink` verifying end-to-end game CRUD, VNDB 2-tier cache hit/miss/invalidation, settings atomic writes, `stop_tracking` & `flush_running_session_on_exit` playtime persistence + event emission, and Tauri `specta` export compatibility.
- **Test Isolation:** Every test uses `AppDatabase::open_in_memory()` or a unique `std::env::temp_dir()` directory via `DataPaths::for_dir(...)` cleaned up on completion; tests MUST NEVER read or write the developer's `~/.local/share/Poketto`.
- **Existing Coverage:** All existing Rust unit tests in `models`, `error`, `database`, `state`, `discord`, `steam_watch`, `wine/*`, `commands/system`, and `src-tauri/src/lib.rs` MUST be migrated or preserved and pass with zero skips.

## Boundaries

- **Always:**
  - Run all verification gates (`cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo test`) on both `crates/poketto-core` and `src-tauri`, plus `npm test`, before committing.
  - Keep `crates/poketto-core` 100% free of `tauri*` and `nsh*` dependencies.
  - Gate Linux-only Wine/Proton code with `#[cfg(target_os = "linux")]`.
  - Keep `src/bindings.ts` byte-for-byte compatible with the pre-extraction IPC contract (never hand-edit `src/bindings.ts`).
  - Use a single shared `reqwest::Client` (rustls TLS, pooled, User-Agent + timeouts).
- **Ask first:**
  - Adding any new external crate to `crates/poketto-core/Cargo.toml` not already present in `src-tauri/Cargo.toml`.
  - Changing SQLite schema, JSON field names, or `AppError` serialization format.
  - Changing the default on-disk location of `poketto.db`, `settings.json`, or `daily_playtime.json`.
- **Never:**
  - Introduce comments in Rust source files.
  - Delete, skip, or weaken existing unit tests to achieve green builds.
  - Read or mutate `~/.local/share/Poketto` during unit/integration tests.
  - Upgrade dependency major/minor versions beyond what is pinned in `src-tauri/Cargo.toml`.

## Success Criteria

1. `crates/poketto-core` compiles cleanly with default features (`cargo check --manifest-path crates/poketto-core/Cargo.toml`) and with `--all-features`, with zero `tauri` or `nsh` entries in its dependency graph (`cargo tree --manifest-path crates/poketto-core/Cargo.toml` contains neither `tauri` nor `nsh`).
2. `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings` and `cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings` both pass with zero warnings.
3. `cargo fmt --check` passes cleanly on both `crates/poketto-core` and `src-tauri`.
4. `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features` passes 100% of migrated tests plus new TDD tests covering `DataPaths` isolation, `EventSink` emissions (`GameExited`, `PlaytimeUpdated`), `flush_running_session_on_exit`, `stop_tracking`, `PokettoCore` settings/library/VNDB cache flows, and rotating file logging (format, tail reading, 5 MiB rotation to `Poketto.log.1`).
5. `src-tauri` delegates all 38 commands and `CloseRequested` session flush to `poketto-core`, `cargo test --manifest-path src-tauri/Cargo.toml` passes (including `test_specta_export_covers_domain_types`), and `npm test` passes with zero regressions.
6. Opening an existing `poketto.db` and `settings.json` via `DataPaths::default()` reads games, playtime totals, VNDB cache, and settings identically to `v0.1.6-beta`.

## Out of Scope (Deferred)

- NSH `v0.10.1` `nsh.json` project scaffold and `ext/poketto-native` `#[native_module]` bindings — handled in `nsh-bridge`.
- TSX UI, stores, routing, custom `<TitleBar>`, and views — handled in `ui-foundation`, `library-flow`, `detail-integrations`, and `settings-and-logs`.
- GitHub Releases updater client and desktop packaging — handled in `updater-and-release`.
- Removing `src-tauri/` and dropping the optional `specta` Cargo feature from `poketto-core` — handled in `updater-and-release`.
- Signed `nsh_updater` (`.nshpkg`) and macOS/mobile/web platform support — deferred to V2.

## Resolved Decisions

1. **Coexistence path dependency:** Approved adding `poketto-core = { path = "../crates/poketto-core", features = ["specta"] }` in `src-tauri/Cargo.toml` on `feature/nsh-migration` until `src-tauri/` is removed in `updater-and-release`.
2. **Standalone log file path:** Approved `<data_local_dir>/Poketto/logs/Poketto.log` as `DataPaths::default().log_path` (colocated with `poketto.db` and `settings.json`); Tauri continues passing `app_log_dir()/Poketto.log` during coexistence.
3. **Log rotation:** Approved 5 MiB (`5 * 1024 * 1024` bytes) rotation (`Poketto.log` -> `Poketto.log.1`) in V1.

## Open Questions

None. All open questions are resolved.
