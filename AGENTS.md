# AGENTS.md

## Overview

karsabase is a local-first, object-based knowledge workspace desktop app: **Tauri v2 (Rust)** backend + **Svelte 5 (runes)** frontend + **SQLite** (WAL, FTS5). Core domain:

- **Space** (`source_kind`: `db` or `folder`). A `folder` space is a *Linked Folder Space* backed by a directory on disk (Markdown `.md` + board `.kboard.json`); disk files are the source of truth and SQLite is a rebuildable cache/index.
- **ObjectType** (layout `document`/`board`, default properties) -> **Object** (title, icon, cover, folder path, frontmatter) with **blocks** (editor content), **property_values**, **object_links** (backlinks), and optional **boards** (`doc_json`, `viewport_json` separate).
- **View** (table/kanban/list/gallery) over an object type.
- **AI/automation surfaces**: local HTTP API (`127.0.0.1:31019`), MCP stdio server, `karsabase-cli`, and agent-connect integrations. All go through the same Rust DB/board op layer.

## Commands

- `npm run check` — svelte-check + TypeScript typecheck (no frontend test runner).
- `npm run build` — Vite build to `dist/`.
- `npm run tauri dev` — desktop app (Vite `strictPort` 1440; `tauri.conf.json` `devUrl` is hardcoded to 1440, so changing `KARSABASE_VITE_PORT` alone breaks Tauri dev unless `devUrl` is updated too).
- `cargo test --manifest-path src-tauri/Cargo.toml` — all Rust tests (in-memory SQLite via `setup_test_db`, no external services). Single test: append a name filter, e.g. `... --lib <filter>`.
- `cargo build --manifest-path src-tauri/Cargo.toml --bin karsabase-cli` — CLI binary for debugging agent/API workflows.
- Env: `KARSABASE_DATA_DIR` overrides DB directory for app and CLI (db file `karsabase.db`); CLI also honors `KARSABASE_DB_PATH`, `KARSABASE_API_KEY`, `--db`, `--api-key`, `--space`, `--json`.

## Code map / entrypoints

- `src/main.ts` -> `src/App.svelte` (main orchestrator: tabs, history, space switching, auto-save `flushPendingEdits`, `PRAGMA data_version` polling, global shortcuts, local-API/vault event handling).
- `src/lib/workspace.ts` — single bridge to Tauri `invoke` calls, shared TS types, and markdown/folder/table parsers. Add new commands here plus a `#[tauri::command]` in `src-tauri/src/lib.rs` and register it in `generate_handler!`.
- `src/lib/settings.svelte.ts`, `src/lib/board/store.svelte.ts` — reactive `.svelte.ts` stores using Svelte 5 runes (`$state`, `$derived`).
- `src/lib/components/board/BoardView.svelte` (~100 KB) + `src/lib/board/*` (board element types, ops, geometry, clipboard, export). `src/lib/components/SettingsModal.svelte` and `BlockEditor.svelte` are large; grep before editing.
- `src-tauri/src/lib.rs` — all Tauri commands, `DbState(Mutex<Connection>)`, app setup/watcher/API startup.
- `src-tauri/src/db/` — schema/migrations, seed, CRUD (`objects`, `blocks`, `folders`, `views`, `spaces`, `boards`, `search`, `linked`, `markdown`); tests in `db/tests/`.
- `src-tauri/src/vault.rs` — folder scanning, path jail (`resolve_jailed_*`, `validate_relative_path`), frontmatter split/join verbatim, atomic writes, recycle-bin deletes, canonical board JSON.
- `src-tauri/src/watcher.rs` — `notify` watcher for linked folders with debounce + self-write tracker.
- `src-tauri/src/local_api/` — HTTP routes (`/v1/spaces...`, `/v1/objects/:id`, `/v1/boards/:id/mutate`), pairing + API key auth.
- `src-tauri/src/mcp.rs` — JSON-RPC MCP server (`initialize`, `tools/list`, `tools/call`), tools: `list_spaces`, `list_objects`, `search_objects`, `get_document`, `create_document`, `create_board`, `update_document`, `delete_object`, `inspect_board`, `mutate_board`.
- `src-tauri/src/board_ops.rs` — shared board mutations used by CLI/API. `auth.rs` — API keys (`krt_` prefix, hashed). `agent_ops.rs` / `agent_connect.rs` — agent integration.
- `src-tauri/src/update_check.rs` — GitHub Release update check (`check_for_update_cmd` / `open_release_page_cmd`): fixed `api.github.com/.../releases/latest` request, 24h cache in SQLite `settings` key `update_check`, semver comparison, allowlisted release URLs. `App.svelte` calls it on mount and passes `availableUpdateVersion` to `Sidebar.svelte`, which renders the bottom update button only when a newer version exists.
- `src-tauri/src/bin/karsabase-cli/` — CLI (`status`, `space`, `doc`, `board`, `key`, `mcp`). Entrypoint `main.rs`, subcommand parsing `commands.rs`.

## Gotchas / conventions

- **Schema changes**: `db/schema.rs` migrations must be idempotent (`CREATE TABLE IF NOT EXISTS` + `ensure_column_exists` for new columns on existing DBs). `run_migrations` also ensures the `board` object type exists for every `db` space. Tests call `run_migrations` + `seed_defaults_if_empty` on in-memory DBs.
- **FTS5**: `objects_fts` is maintained manually in DB code, not by triggers. Update it wherever objects are created/updated/deleted/imported/synced.
- **Linked folder spaces**:
  - All disk writes must use `vault::atomic_write_text` (temp file + rename) and register in the self-write tracker when needed to avoid watcher loops.
  - Save paths check stored `file_hash`; hash/mtime are persisted on `objects`. `frontmatter_raw` is preserved verbatim and re-joined on save.
  - Board disk JSON is canonicalized (sorted keys, pretty, trailing newline) with `viewport` stripped to keep files Git-friendly; `viewport_json` lives only in SQLite and is re-merged on read (`vault::canonicalize_board_disk_json` / `merge_board_disk_json_with_viewport`).
  - Every relative path must pass `vault` jail validation; never join user paths directly.
  - Deleting linked objects moves files to recycle bin, not hard delete.
- **Validation enums** live in Rust: block types in `db/blocks.rs`, property data types in `db/objects.rs`, view types in `db/views.rs` — keep frontend `workspace.ts` in sync.
- **Tauri command naming**: several commands have `_cmd` suffix (e.g. `get_object_detail_cmd`) while DB functions lack it; invoke arg keys are camelCase in TS, snake_case params in Rust.
- **CSP is strict** (`script-src 'self'`), set in `src-tauri/tauri.conf.json`; window uses `decorations: false` with custom `TitleBar.svelte` (window controls need capabilities in `src-tauri/capabilities/default.json`). `src-tauri/gen/schemas` is generated.
- **External changes**: the app polls `PRAGMA data_version` and subscribes to local-API/vault events; after mutations in one surface, other surfaces pick up changes through these channels rather than reloading the whole app. Flush pending editor edits (`flushPendingEdits`) before switching context.
- **Security / audit** (see `SECURITY.md`):
  - `audit_log` table is written via `db::record_audit(conn, &NewAuditLog)` / `db::record_local_event(...)`; mutations are logged centrally in `agent_ops.rs` wrappers, auth/pairing events in `local_api/server.rs`, `mcp.rs`, and `lib.rs` (key management, agent connect/disconnect, Local API toggle). Never put tokens/secrets in audit `detail`; retention is 30 days / 5000 rows. Listing uses `AuditLogFilter` with `(ts, id)` cursor + `action_prefix`/`result` filters; export JSON/CSV via `db::export_audit_log`.
  - `file_hash` uses SHA-256 (`vault::content_hash_hex`, `atomic_write_text`, scan/sync). Legacy 16-hex FNV-1a hashes are still accepted via `vault::stored_hash_matches` and upgraded on next write/sync — keep this fallback until all linked spaces are migrated.
  - Local API responses include `X-Content-Type-Options: nosniff` + `Cache-Control: no-store`; failed Bearer auth is rate-limited in `AuthFailureLimiter` (30 failures/60s → 30s lockout + `Retry-After`); HTTP/MCP auth errors are generic (`invalid or expired API key`), details go to `audit_log`.
  - `vault::restrict_file_permissions` sets `0600` on Unix and an owner-only DACL on Windows (via target-specific `windows-sys`); it returns `Result` so secret-file permission failures surface. `connect_agent` removes `.karsabase.bak` after a successful write.
  - Linked-folder filesystem access must go through `vault`: `resolve_jailed_path` rejects symlink components via `symlink_metadata`; writes use `atomic_write_jailed(root, rel, content)` (revalidates before create/write/rename, temp file `create_new`); dirs via `create_jailed_dir_all`; reads via `read_file_nofollow` (`O_NOFOLLOW` on Unix). Do not add raw `fs::write`/`fs::read` on user-controlled linked paths; residual TOCTOU without `cap-std` is documented as accepted local risk.
  - Security tests live in `src-tauri/src/db/tests/security.rs` and `src-tauri/src/local_api/tests.rs`; CI (`.github/workflows/ci.yml`) runs `npm run check`, `npm run build`, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, Rust tests, `npm audit`, and `cargo audit`. Dependabot config is in `.github/dependabot.yml`.
  - Release config: `bundle.active: true` with generated icons in `src-tauri/icons/`; no auto-updater/signing configured by design (see `SECURITY.md`). The only outbound network call is the read-only update check in `update_check.rs` (once per 24h, cached in `settings`) and the release-page button opens a validated `https://github.com/ghifarizuhir/karsabase/releases/...` URL via `open_release_page_cmd`. The NSIS installer also bundles `karsabase-cli` automatically (Tauri bundles every Cargo `[[bin]]` target) and runs `src-tauri/nsis/installer-hooks.nsh` (`bundle.windows.nsis.installerHooks`) to add the install dir to the user `PATH` on install and remove it on uninstall (`currentUser` install mode; keep the hook in sync if `installMode` changes).
- UI dependencies: `mermaid`, `perfect-freehand` (board strokes), `dompurify` (sanitize rendered markdown); Mermaid rendering lives in `src/lib/mermaid.ts` and components.
