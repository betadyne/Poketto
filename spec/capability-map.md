# Capability Map: Poketto Tauri to NSH v0.10.1 Migration

Status: approved
Target Runtime: Longbridge NSH `v0.10.1` (mixed TSX + Rust `nshm`)
Branch Strategy: `feature/nsh-migration` (keep Tauri verifiable until final cutover in `updater-and-release`)

## Module Table

| Module id | Responsibility | Depends on |
|---|---|---|
| `core-backend` | Tauri-free Rust domain crate (`crates/poketto-core`): domain models, typed `AppError`, SQLite `AppDatabase`, atomic JSON settings/playtime, file logger, VNDB HTTP client + 2-tier cache, Discord RPC, Wine/Proton detection, process launcher & Steam/process watcher with an `EventSink` trait | — |
| `nsh-bridge` | NSH `v0.10.1` mixed host scaffold (`nsh.json`, desktop window capabilities, single-instance, close-flush) and `ext/poketto-native` `nshm` crate (`#[native_module]`, async/sync commands, `Callback` subscriptions for `game-exited` & `playtime-updated`, native file dialogs, URL opener, TypeScript declaration generation via `nsh check`) | `core-backend` |
| `ui-foundation` | 1:1 Poketto visual theme tokens (`#FFFFFF`, `#EFF2EF`, `#000080`), bundled fonts (`Nunito`, `Nunito Sans`, `JetBrains Mono`), Tabler SVG icon layer, NSH reactive stores (`Game`, `Settings`, `Vndb`), custom hidden desktop `<TitleBar>` + navigation shell, shared UI primitives (`Dropdown`, `Sidebar`, modals/toasts), and ported + unit-tested `utils/` | `nsh-bridge` |
| `library-flow` | Library grid/list view, search/sort/filter (`useLibraryFilters`), hidden games toggle, `GameCard` & context menu, `GameSettingsOverlay` (add/edit, native file picker, VNDB search picker, per-game Wine/Proton settings), and live launch/stop-tracking synchronization | `ui-foundation` |
| `detail-integrations` | Game Detail view (`GameInfoTab`, `CharacterList`/`CharacterCard`, `PresenceTab`), BBCode stripping/rendering, spoiler & NSFW blur gating, VNDB status/vote sync, and live Discord Custom Presence editor with preview | `ui-foundation` |
| `settings-and-logs` | Settings view (VNDB token & auth check, NSFW blur toggle, Discord RPC & 2-button limit, Linux global Wine/Steam Runtime defaults, cache clearing) and Logs view (tail/parse/level-filter/search/auto-scroll/copy/open log folder) | `ui-foundation` |
| `updater-and-release` | GitHub Releases version check + manual download fallback & `UpdateOverlay`, Linux/Windows desktop packaging (`nsh package`, `scripts/release-local.sh`), final cutover removing Tauri/SolidJS legacy files, and updating `AGENTS.md` | `library-flow`, `detail-integrations`, `settings-and-logs` |

## Build Order

`core-backend` → `nsh-bridge` → `ui-foundation` → (`library-flow`, `detail-integrations`, `settings-and-logs`) → `updater-and-release`

## Approved Cross-Cutting Decisions (V1)

- **Target Platforms:** Desktop Linux (GTK 4.14+, Wine/Proton/Steam) and Windows (Win32/Direct2D, native `.exe` & Steam). macOS, iOS, Android, and Web are deferred to V2.
- **Data Compatibility:** Existing `poketto.db`, `settings.json`, `daily_playtime.json` in `dirs::data_local_dir()/Poketto` and existing Wine prefixes under `~/Games/Poketto/` MUST continue working without destructive migration.
- **Visual Parity:** 1:1 Poketto design system (light theme, `#000080` accent, bundled `Nunito` / `Nunito Sans` / `JetBrains Mono`, Tabler SVG icons, custom hidden-style desktop `<TitleBar>`).
- **Updater Scope:** V1 uses GitHub Releases API check + manual release page download fallback. Signed native `nsh_updater` (`.nshpkg`) distribution is deferred to V2.
- **Language & Style Policy:** Repository files, specs, plans, code, UI copy, and commits are English only; production code avoids comments per `AGENTS.md`.
- **Verification & TDD:** Spec-Driven Development gates apply per module; Red-Green-Refactor TDD applies to all behavioral and logic tasks (`cargo test`, `nsh test` headless/`*.test.tsx`, unit tests).

## Module Specs Index

- `core-backend` → [SPEC-core-backend.md](./SPEC-core-backend.md) (approved)
- `nsh-bridge` → _pending_
- `ui-foundation` → _pending_
- `library-flow` → _pending_
- `detail-integrations` → _pending_
- `settings-and-logs` → _pending_
- `updater-and-release` → _pending_
