# Implementation Plan: core-backend

Source spec: [spec/SPEC-core-backend.md](../spec/SPEC-core-backend.md)
Module ID: `core-backend` (from [spec/capability-map.md](../spec/capability-map.md))
Task list target: [tasks/todo.md](./todo.md)

## Overview

Extract Poketto's backend domain logic, SQLite and atomic JSON persistence, rotating file logging, Discord Rich Presence, Linux Wine/Proton runner detection, VNDB client/cache, and game launch/process tracking from `src-tauri/` into a standalone, Tauri-free crate at `crates/poketto-core`. During coexistence on `feature/nsh-migration`, `src-tauri/` becomes a thin IPC adapter backed by `poketto-core` (with an optional `specta` feature) so all existing Tauri commands, `src/bindings.ts`, and test suites remain green while `nsh-bridge` builds on the exact same core crate.

## Architecture Decisions

- **Single source of truth (One-Version Rule):** `crates/poketto-core` owns all domain types, persistence, integrations, and services. `src-tauri/Cargo.toml` depends on `poketto-core = { path = "../crates/poketto-core", features = ["specta"] }` until final cutover in `updater-and-release`.
- **Optional `specta` feature gate:** `#[cfg_attr(feature = "specta", derive(specta::Type))]` keeps `tauri-specta` bindings generation identical without leaking `specta` into NSH `nshm` builds.
- **Event abstraction (`EventSink`):** Background game exit and playtime updates publish `CoreEvent` values through an `Arc<dyn EventSink>` trait rather than `tauri::AppHandle::emit`, enabling direct TDD verification via a recording sink and clean adaptation to both Tauri events and NSH `Callback` listeners.
- **Injectable `DataPaths`:** Every disk path (`poketto.db`, `settings.json`, `daily_playtime.json`, `games.json`, `Poketto.log`) is parameterized through `DataPaths` (defaulting to `<data_local_dir>/Poketto` with logs in `<data_local_dir>/Poketto/logs/Poketto.log`), guaranteeing zero test pollution of real user data while keeping 100% compatibility with existing v0.1.6-beta installations.
- **5 MiB rotating file logger:** `logging.rs` implements `log::Log` using the exact `[YYYY-MM-DD][HH:MM:SS][<target>][<LEVEL>] <message>` line format expected by `Logs.tsx`, rotating `Poketto.log` to `Poketto.log.1` when size plus entry exceeds `5 * 1024 * 1024` bytes (with an injectable byte limit in the internal writer for fast deterministic TDD).
- **Explicit Tokio handle ownership:** `PokettoCore::new` accepts an external `tokio::runtime::Handle` (used by Tauri and `#[tokio::test]`), while `PokettoCore::new_standalone` owns an internal multi-thread Tokio runtime for callers like NSH `nshm` that do not run on Tokio.

## Dependency Graph

```text
Task 1 (models, error, events)
  ├── Task 2 (DataPaths, database, atomic JSON)
  ├── Task 3 (rotating file logger)
  ├── Task 4 (state, discord)
  └── Task 5 (wine classify/prefix/steam) ──→ Task 6 (wine detect/scan)
         │
         ▼ (from Tasks 1, 2, 4)
      Task 7 (steam_watch with EventSink)
         │
         ▼ (from Tasks 2, 4, 6, 7)
      Task 8 (services: library, settings, wine)
      Task 9 (services: vndb)                    [can run in parallel with Task 8]
         │
         ▼ (from Tasks 3, 7, 8, 9)
      Task 10 (services: launcher + PokettoCore facade)
         │
         ▼
      Task 11 (src-tauri thin adapter: Cargo, lib, library/settings/log)
         │
         ▼
      Task 12 (src-tauri thin adapter: vndb/wine/system + remove legacy duplicates)
```

## Task List

### Phase 1: Crate Scaffold & Core Primitives
- [x] Task 1 `[TDD]`: Scaffold `crates/poketto-core` with `models`, `error`, and `events`
- [x] Task 2 `[TDD]`: Implement `DataPaths`, `AppDatabase`, and path-injectable atomic JSON stores
- [ ] Task 3 `[TDD]`: Implement Tauri-free 5 MiB rotating file logger and log reader

### Checkpoint: Phase 1 (Primitives & Persistence)
- [ ] `crates/poketto-core` passes `cargo check` (default & `--all-features`), `cargo clippy --all-targets --all-features -- -D warnings`, `cargo fmt --check`, and `cargo test --all-features`
- [ ] `cargo tree --manifest-path crates/poketto-core/Cargo.toml` shows zero `tauri` or `nsh` dependencies

### Phase 2: State, Integrations & Process Watcher
- [ ] Task 4 `[TDD]`: Port `state.rs` and `discord.rs` into `poketto-core`
- [ ] Task 5 `[TDD]`: Port `wine/` prefix, classification, and Steam runtime modules
- [ ] Task 6 `[TDD]`: Port `wine/` binary detection and runner scanning modules
- [ ] Task 7 `[TDD]`: Port `steam_watch.rs` onto `EventSink`, `DataPaths`, and `tokio::runtime::Handle`

### Checkpoint: Phase 2 (Integrations & Watcher)
- [ ] All `state`, `discord`, `wine`, and `steam_watch` tests pass under `cargo test --manifest-path crates/poketto-core/Cargo.toml --all-features`
- [ ] Clippy and fmt pass with zero warnings

### Phase 3: Domain Services & `PokettoCore` Facade
- [ ] Task 8 `[TDD]`: Implement `services/library.rs`, `services/settings.rs`, and `services/wine.rs`
- [ ] Task 9 `[TDD]`: Implement `services/vndb.rs` with 2-tier cache and authenticated mutations
- [ ] Task 10 `[TDD]`: Implement `services/launcher.rs` and unified `PokettoCore` facade

### Checkpoint: Phase 3 (Complete `poketto-core` Crate)
- [ ] Full `crates/poketto-core` check, clippy, fmt, and test gates are green (both default features and `--all-features`)
- [ ] All 38 domain operations and `flush_running_session_on_exit` are verified by headless tests using isolated temp `DataPaths`

### Phase 4: Thin `src-tauri` Coexistence Adapter
- [ ] Task 11: Wire `src-tauri` to `poketto-core` and delegate `library`, `settings`, `log`, and `CloseRequested`
- [ ] Task 12: Delegate `vndb`, `wine`, and `system` commands to `PokettoCore` and remove duplicated backend modules

### Checkpoint: Complete (`core-backend` Module Done)
- [ ] `crates/poketto-core` and `src-tauri` pass `cargo check`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, and `cargo test`
- [ ] `git diff src/bindings.ts` is empty (zero IPC contract drift)
- [ ] `npm test` passes with zero regressions
- [ ] Ready for human review and proceeding to `nsh-bridge` spec

## Parallelization Opportunities

- **Parallelizable:** Tasks 2, 3, 4, and 5 can be implemented independently once Task 1 lands; Tasks 8 and 9 can run in parallel once Checkpoint 2 passes.
- **Sequential:** Task 1 → foundation; Task 5 → Task 6; Tasks 7–9 → Task 10; Task 10 → Task 11 → Task 12.

## Risks and Mitigations

| Risk | Impact | Mitigation |
|------|--------|------------|
| `specta` type output drifts in `src/bindings.ts` during extraction | High | Gate `specta::Type` behind `specta` feature on identical structs/enums, run `test_specta_export_covers_domain_types`, and verify `git diff src/bindings.ts` is empty |
| Rust toolchain (`~/.cargo/bin`) sits outside standard sandbox mounts | Med | Run Rust verification commands with rustup `~/.cargo/bin` first in `PATH` and escalate only the single Cargo command if sandbox blocks access to `~/.cargo` |
| `src-tauri` fails to compile mid-rewire due to mismatched `GameMetadata` / `AppError` types | Med | Re-export `poketto_core::{models, error, state, database, discord, wine}` in `src-tauri/src/lib.rs` in Task 11 so all remaining commands share one type identity until Task 12 finishes delegating them |
| Tests accidentally read or overwrite developer's `~/.local/share/Poketto` | High | Parameterize all persistence and logging APIs via `DataPaths::for_dir(temp_dir)` and enforce in code review & tests |
| `Poketto.log` format mismatch breaks `Logs.tsx` regex parser | Med | Unit-test formatted log output directly against the exact `[YYYY-MM-DD][HH:MM:SS][target][LEVEL] message` pattern |

## Open Questions

None. All questions were resolved in [spec/SPEC-core-backend.md](../spec/SPEC-core-backend.md).
