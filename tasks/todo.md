# Tasks: core-backend

Source plan: [tasks/plan.md](./plan.md)
Source spec: [spec/SPEC-core-backend.md](../spec/SPEC-core-backend.md)

## Task 1: [TDD] Scaffold `crates/poketto-core` with `models`, `error`, and `events`

**Description:** Create the Tauri-free `crates/poketto-core` library crate with pinned dependencies matching `src-tauri/Cargo.toml` and an optional `specta` Cargo feature. Using Red-Green-Refactor, implement `models.rs` (domain types with `#[cfg_attr(feature = "specta", derive(specta::Type))]`), `error.rs` (`AppError`, `AppResult`, `kind()`, `message()`), and `events.rs` (`CoreEvent`, `EventSink`, `NoopEventSink`), migrating all existing `models` and `error` tests.

**Acceptance criteria:**
- [x] `crates/poketto-core/Cargo.toml` compiles both with default features (no `specta`, no `tauri`, no `nsh`) and with `--features specta`
- [x] `AppError::kind()` and `AppError::message()` cover all 9 variants while preserving existing `Display`, `From`, and `Serialize` behavior
- [x] `CoreEvent` (`GameExited`, `PlaytimeUpdated`) and `EventSink` trait + `NoopEventSink` are exported and tested with a recording sink

**Verification:**
- [x] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [x] Build succeeds: `cargo check --manifest-path crates/poketto-core/Cargo.toml && cargo check --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [x] Lint & fmt clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings && cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check`

**Dependencies:** None

**Files likely touched:**
- `crates/poketto-core/Cargo.toml`
- `crates/poketto-core/src/lib.rs`
- `crates/poketto-core/src/models.rs`
- `crates/poketto-core/src/error.rs`
- `crates/poketto-core/src/events.rs`

**Estimated scope:** Medium (5 files)

---

## Task 2: [TDD] Implement `DataPaths`, `AppDatabase`, and path-injectable atomic JSON stores

**Description:** Add `DataPaths` (defaulting to `<data_local_dir>/Poketto` with `log_path` at `<data_local_dir>/Poketto/logs/Poketto.log`, plus `DataPaths::for_dir`) and port `database.rs` (SQLite `AppDatabase`, WAL/FK pragmas, `named_params!`, `conn.transaction()?`, atomic JSON writes, `create_http_client`) so all file operations accept explicit paths for isolated testing while keeping default helpers 100% backwards-compatible.

**Acceptance criteria:**
- [x] `DataPaths::for_dir(temp)` isolates `poketto.db`, `settings.json`, `daily_playtime.json`, `games.json`, and `logs/Poketto.log` without touching `~/.local/share/Poketto`
- [x] `AppDatabase::open_at_with_legacy` imports legacy `games.json` exactly once via `schema_meta`, and all existing CRUD, playtime session, and VNDB cache tests pass
- [x] `save_settings_at` / `load_settings_at` and `record_daily_playtime_at` / `load_daily_playtime_at` persist atomically and fall back to defaults on missing/corrupt files

**Verification:**
- [x] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml database`
- [x] Build succeeds: `cargo check --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [x] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 1

**Files likely touched:**
- `crates/poketto-core/src/database.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Small (2 files)

---

## Task 3: [TDD] Implement Tauri-free 5 MiB rotating file logger and log reader

**Description:** Build `logging.rs` providing a Tauri-free `log::Log` file logger with `[YYYY-MM-DD][HH:MM:SS][<target>][<LEVEL>] <message>` formatting, 5 MiB (`5 * 1024 * 1024` bytes) rotation (`Poketto.log` -> `Poketto.log.1`), `init_file_logger`, and `read_log_file_at(path, limit)` tail reader. Write failing unit tests first using small byte thresholds to verify rotation deterministically.

**Acceptance criteria:**
- [x] Formatted entries strictly match `[YYYY-MM-DD][HH:MM:SS][<target>][<LEVEL>] <message>`
- [x] Appending an entry that causes file size to exceed `max_bytes` rotates `Poketto.log` to `Poketto.log.1` (replacing prior `.1`) and writes the new entry to a fresh `Poketto.log`
- [x] `read_log_file_at` returns an empty list when the log file does not exist and slices the last `limit` lines when specified

**Verification:**
- [x] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml logging`
- [x] Build succeeds: `cargo check --manifest-path crates/poketto-core/Cargo.toml`
- [x] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 1, Task 2

**Files likely touched:**
- `crates/poketto-core/src/logging.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Small (2 files)

---

## Checkpoint: After Tasks 1–3 (Primitives & Persistence)
- [x] `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features` passes
- [x] `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings` passes with zero warnings
- [x] `cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check` is clean
- [x] `cargo tree --manifest-path crates/poketto-core/Cargo.toml` confirms zero `tauri` or `nsh` dependencies

---

## Task 4: [TDD] Port `state.rs` and `discord.rs` into `poketto-core`

**Description:** Migrate `AppState`, `Settle` session settlement helpers, and `DiscordRpc` (`PresenceContext`, `resolve_placeholders`, custom/default activity builders) into `crates/poketto-core` with zero Tauri coupling, preserving all existing tests and adding TDD coverage for `AppState::new(...)`.

**Acceptance criteria:**
- [ ] `AppState` holds `running_game`, `settings`, `vn_mem_cache`, `char_mem_cache`, `wine_versions`, shared `reqwest::Client`, and `DiscordRpc`
- [ ] All `settle_running_slot`, `is_current_slot`, `resolve_placeholders`, and Discord presence unit tests pass
- [ ] Zero `tauri` imports exist in `state.rs` or `discord.rs`

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml state && cargo test --manifest-path crates/poketto-core/Cargo.toml discord`
- [ ] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 1, Task 2

**Files likely touched:**
- `crates/poketto-core/src/state.rs`
- `crates/poketto-core/src/discord.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Small (3 files)

---

## Task 5: [TDD] Port `wine/` prefix, classification, and Steam runtime modules

**Description:** Port the Linux-gated Wine/Proton pure logic modules (`classify.rs`, `prefix.rs`, `steam.rs`) and `wine/mod.rs` into `crates/poketto-core/src/wine/`, keeping all `#[cfg(target_os = "linux")]` boundaries and migrating all existing unit tests.

**Acceptance criteria:**
- [ ] `classify_wine_type`, `format_version_name`, `get_default_prefix_path` (VNDB ID sanitization & UUID fallback), `get_global_prefix_path`, `ensure_prefix_exists`, and Steam VDF/runtime helpers match existing behavior
- [ ] All migrated `classify`, `prefix`, and `steam` tests pass

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml wine`
- [ ] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 1

**Files likely touched:**
- `crates/poketto-core/src/wine/mod.rs`
- `crates/poketto-core/src/wine/classify.rs`
- `crates/poketto-core/src/wine/prefix.rs`
- `crates/poketto-core/src/wine/steam.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Medium (5 files)

---

## Task 6: [TDD] Port `wine/` binary detection and runner scanning modules

**Description:** Port `detect.rs` and `scan.rs` into `crates/poketto-core/src/wine/` and re-export the full public `wine` API (`validate_wine_binary`, `get_all_wine_versions`, `get_default_wine`, prefix and Steam helpers), preserving deduplication tests and adding TDD tests for `validate_wine_binary` error paths.

**Acceptance criteria:**
- [ ] `validate_wine_binary` rejects missing paths and directory paths with clear plain-English errors
- [ ] `dedupe_versions` preserves existing deduplication semantics across canonical paths and normalized runner names
- [ ] All `wine` unit tests pass with zero warnings

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml wine`
- [ ] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 5

**Files likely touched:**
- `crates/poketto-core/src/wine/detect.rs`
- `crates/poketto-core/src/wine/scan.rs`
- `crates/poketto-core/src/wine/mod.rs`

**Estimated scope:** Small (3 files)

---

## Task 7: [TDD] Port `steam_watch.rs` onto `EventSink`, `DataPaths`, and `tokio::runtime::Handle`

**Description:** Refactor `steam_watch.rs` into `crates/poketto-core/src/steam_watch.rs` replacing `tauri::AppHandle`, `tauri::Emitter`, and `tauri::async_runtime::spawn` with `Arc<AppState>`, `Arc<AppDatabase>`, `DataPaths`, `Arc<dyn EventSink>`, and `tokio::runtime::Handle`. Write failing tests first verifying session persistence and `CoreEvent` emission via a recording `EventSink`.

**Acceptance criteria:**
- [ ] `persist_session` updates SQLite `playtime_seconds`/`playtime_sessions` and `DataPaths.daily_playtime_path` cleanly in an isolated temp dir
- [ ] `emit_playtime_updated` and `emit_exited` deliver exact `CoreEvent::PlaytimeUpdated` and `CoreEvent::GameExited` payloads to the injected `EventSink`
- [ ] All existing `steam_watch` tests (`binary_file_name`, `process_matches`, `truncated_comm`, `absent_process`, `kill_process_tree`) pass

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml steam_watch`
- [ ] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 1, Task 2, Task 4

**Files likely touched:**
- `crates/poketto-core/src/steam_watch.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Small (2 files)

---

## Checkpoint: After Tasks 4–7 (Integrations & Watcher)
- [ ] `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features` passes
- [ ] `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings` passes
- [ ] `cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check` is clean

---

## Task 8: [TDD] Implement `services/library.rs`, `services/settings.rs`, and `services/wine.rs`

**Description:** Implement Tauri-free service functions for Library CRUD/hide, Settings & Discord RPC button validation, and Platform/Wine configuration inside `crates/poketto-core/src/services/`, driven by failing unit/integration tests using in-memory SQLite and isolated temp `DataPaths`.

**Acceptance criteria:**
- [ ] Library service covers `get_all_games`, `add_local_game`, `remove_game`, `update_game`, and `set_game_hidden`
- [ ] Settings service persists atomically to `paths.settings_path`, clears Discord activity when disabled, and rejects >2 active Discord buttons with `AppError::Validation`
- [ ] Wine service handles `get_platform`, cached `get_available_wine_versions`, `refresh_wine_versions`, `get_default_wine_settings`, `get_default_prefix_path`, `save_game_wine_settings` (`NotFound` on missing game), `save_global_wine_defaults`, `is_steam_runtime_available`, and `validate_wine_binary`

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml services`
- [ ] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 2, Task 4, Task 6

**Files likely touched:**
- `crates/poketto-core/src/services/mod.rs`
- `crates/poketto-core/src/services/library.rs`
- `crates/poketto-core/src/services/settings.rs`
- `crates/poketto-core/src/services/wine.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Medium (5 files)

---

## Task 9: [TDD] Implement `services/vndb.rs` with 2-tier cache and authenticated mutations

**Description:** Implement Tauri-free VNDB service functions (`search_vndb`, `fetch_vndb_detail`, `fetch_vndb_characters`, `clear_vndb_cache`, `clear_all_cache`, `vndb_auth_check`, `vndb_get_user_vn`, `vndb_set_status`, `vndb_set_vote`, `vndb_remove_vote`) preserving the in-memory → SQLite disk cache → network order, cloning out of `parking_lot::Mutex` before `.await`, and verifying cache & auth-guard behavior via TDD.

**Acceptance criteria:**
- [ ] `fetch_vndb_detail` and `fetch_vndb_characters` serve memory cache hits first, SQLite cache hits second (backfilling memory), and discard corrupt JSON cache entries gracefully
- [ ] `clear_vndb_cache` and `clear_all_cache` evict both in-memory and SQLite cache layers
- [ ] Authenticated operations return `AppError::AuthRequired` when token or `vndb_user_id` is absent, and `status_labels_unset` computes `[1..=5]` minus `label_id`

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml services::vndb`
- [ ] Lint clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings`

**Dependencies:** Task 2, Task 4

**Files likely touched:**
- `crates/poketto-core/src/services/vndb.rs`
- `crates/poketto-core/src/services/mod.rs`

**Estimated scope:** Small (2 files)

---

## Task 10: [TDD] Implement `services/launcher.rs` and unified `PokettoCore` facade

**Description:** Implement `services/launcher.rs` (game/Steam/Wine/Proton spawning, `stop_tracking`, `flush_running_session_on_exit`, `poll_running_game`, `get_elapsed_time`, `get_app_exe_path`) and assemble the public `PokettoCore` struct in `crates/poketto-core/src/lib.rs` with `PokettoCore::new`, `PokettoCore::new_standalone`, `start_wine_scan_background`, and all 38 domain methods + log methods. Drive with failing integration tests first.

**Acceptance criteria:**
- [ ] `PokettoCore::new` and `PokettoCore::new_standalone` fall back to in-memory SQLite on DB open failure without panicking
- [ ] `launch_game` validates missing games (`NotFound`) and invalid/missing executables (`ProcessLaunch`), while `stop_tracking` and `flush_running_session_on_exit` persist playtime and emit `CoreEvent::PlaytimeUpdated`
- [ ] All migrated launcher unit tests (`map_spawn_error`, `resolve_wine_settings`, `steam_protocol_url`, `session_durations`) and new `PokettoCore` integration tests pass

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [ ] Build succeeds: `cargo check --manifest-path crates/poketto-core/Cargo.toml && cargo check --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [ ] Lint & fmt clean: `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings && cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check`

**Dependencies:** Task 3, Task 7, Task 8, Task 9

**Files likely touched:**
- `crates/poketto-core/src/services/launcher.rs`
- `crates/poketto-core/src/services/mod.rs`
- `crates/poketto-core/src/lib.rs`

**Estimated scope:** Small (3 files)

---

## Checkpoint: After Tasks 8–10 (Complete `poketto-core` Crate)
- [ ] `cargo check --manifest-path crates/poketto-core/Cargo.toml` and `--all-features` pass
- [ ] `cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings` passes with zero warnings
- [ ] `cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check` is clean
- [ ] `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features` passes 100%
- [ ] `cargo tree --manifest-path crates/poketto-core/Cargo.toml` confirms zero `tauri` or `nsh` dependencies

---

## Task 11: Wire `src-tauri` to `poketto-core` and delegate `library`, `settings`, `log`, and `CloseRequested`

**Description:** Add `poketto-core = { path = "../crates/poketto-core", features = ["specta"] }` to `src-tauri/Cargo.toml`, wire `Arc<PokettoCore>` and `TauriEventSink` into `src-tauri/src/lib.rs`, re-export `poketto_core` domain modules so all commands share one type identity, delegate `CloseRequested` session flush and `commands/{library,settings,log}.rs` to `PokettoCore`, and verify Tauri compiles and passes tests.

**Acceptance criteria:**
- [ ] `src-tauri/src/lib.rs` initializes `Arc<PokettoCore>` with `TauriEventSink` and delegates `CloseRequested` to `core.flush_running_session_on_exit()`
- [ ] `commands/library.rs`, `commands/settings.rs`, and `commands/log.rs` are thin wrappers delegating to `State<Arc<PokettoCore>>` (with `log.rs` preserving Tauri's `app_log_dir()/Poketto.log`)
- [ ] `cargo test --manifest-path src-tauri/Cargo.toml` passes including `test_specta_export_covers_domain_types`

**Verification:**
- [ ] Tests pass: `cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] Build & lint clean: `cargo check --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings`

**Dependencies:** Task 10

**Files likely touched:**
- `src-tauri/Cargo.toml`
- `src-tauri/src/lib.rs`
- `src-tauri/src/commands/library.rs`
- `src-tauri/src/commands/settings.rs`
- `src-tauri/src/commands/log.rs`

**Estimated scope:** Medium (5 files)

---

## Task 12: Delegate `vndb`, `wine`, and `system` commands to `PokettoCore` and remove duplicated backend modules

**Description:** Convert `commands/vndb.rs`, `commands/wine.rs`, and `commands/system.rs` into thin wrappers delegating to `State<Arc<PokettoCore>>`, remove the superseded legacy backend modules from `src-tauri/src/` (`database.rs`, `discord.rs`, `error.rs`, `models.rs`, `state.rs`, `steam_watch.rs`, `wine/`), and verify all gates and `src/bindings.ts` parity.

**Acceptance criteria:**
- [ ] All 38 Tauri commands delegate to `PokettoCore` with zero duplicated business logic left in `src-tauri/src/`
- [ ] Legacy duplicate files in `src-tauri/src/` are removed cleanly
- [ ] `git diff src/bindings.ts` is empty, `cargo test` passes on both `crates/poketto-core` and `src-tauri`, and `npm test` passes

**Verification:**
- [ ] Core gates: `cargo check --manifest-path crates/poketto-core/Cargo.toml && cargo clippy --manifest-path crates/poketto-core/Cargo.toml --all-targets --all-features -- -D warnings && cargo fmt --manifest-path crates/poketto-core/Cargo.toml --check && cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [ ] Tauri gates: `cargo check --manifest-path src-tauri/Cargo.toml && cargo clippy --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings && cargo fmt --manifest-path src-tauri/Cargo.toml --check && cargo test --manifest-path src-tauri/Cargo.toml`
- [ ] Frontend & IPC check: `npm test && git diff --exit-code src/bindings.ts`

**Dependencies:** Task 11

**Files likely touched:**
- `src-tauri/src/commands/vndb.rs`
- `src-tauri/src/commands/wine.rs`
- `src-tauri/src/commands/system.rs`
- `src-tauri/src/lib.rs`
- (deletions: `src-tauri/src/{database,discord,error,models,state,steam_watch}.rs`, `src-tauri/src/wine/*`)

**Estimated scope:** Medium (4 edited files + dead-code deletions)

---

## Checkpoint: Module Complete (`core-backend`)
- [ ] All 12 tasks checked off and green
- [ ] All `crates/poketto-core` and `src-tauri` verification gates green
- [ ] `npm test` green and `src/bindings.ts` unchanged
- [ ] Committed and pushed on `feature/nsh-migration`
- [ ] Ready for human review and Phase 1 Specify of `nsh-bridge`
