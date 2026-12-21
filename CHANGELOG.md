# Changelog

All notable changes to **karsabase** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.0] - 2026-12-22

### Added
- **Update available button in the sidebar**: on launch, karsabase checks the latest GitHub Release at most once every 24 hours (cached in SQLite `settings`) and compares it with the running version. When a newer version exists, an **Update available · vX.Y.Z** button appears at the bottom of the sidebar and opens the GitHub release page for manual download. When up to date (or offline with no known update), no button is shown. Updates are never downloaded or installed automatically.
- **Inline image blocks**: add images to documents via drag-and-drop, clipboard paste, or the `/image` slash command; images are stored as attachments and rendered in the block editor.
- **AI & Integrations settings + separate Audit log page**: Local API keys, pairing approvals, and port settings now live under **Settings → AI & Integrations**; audit history moved to its own **Settings → Audit log** page with filters, cursor pagination, and JSON/CSV export.

### Changed
- **Standardized object types & tags**: canonical Page, Task, Bookmark, and Board types with Tags; cross-type tag filter bar in collection views; spaces use initials and type SVG icons instead of emoji; simplified New Workspace dialog (create new, sync with folder, or copy from folder); bundled fonts and unified adaptive code/diagram themes.
- **Local API token efficiency**: compact discovery via `GET /v1?format=compact` (or `Accept: text/plain`) and leaner agent-oriented responses.
- **Documentation**: refreshed README, Local API guide, security checklist, and product brief for the current feature set and settings labels.
- **Internal refactor**: feature-first frontend layout with `WorkspaceStore`, `SyncController`, and `WorkspaceCanvas`; modular Rust modules (`commands/`, `agent_ops/`, `vault/`, `db/*`, `board_ops/`, `local_api/`); Vitest suite (154 tests) covering pure logic, stores/controllers, architecture boundaries, and TS↔Rust command contracts; lazy-loaded preview backend chunks.

### Removed
- MCP stdio server (`karsabase-cli mcp`) and AI app auto-connect integration; agents now connect through the Local HTTP API using scoped API keys and pairing.
- Space templates, the object cover feature (UI, API, and schema), dead SpacesRail code, POC scripts/examples, and stale docs.

### Fixed
- Local API port input now handles numeric drafts correctly when saving.

## [0.1.1] - 2026-12-21

### Added
- **Windows installer PATH integration**: the NSIS installer now adds the install directory (containing `karsabase-cli.exe`) to the user `PATH` and removes it on uninstall, so `karsabase-cli` works from any new terminal after installation without manual setup.

## [0.1.0] - 2026-12-20 (MVP Launch Baseline)

### Added
- **Local-first object-based workspace** built with Tauri v2, Svelte 5, and SQLite (WAL + FTS5).
- **Linked Folder Spaces** backed by plain files on disk (`.md` documents + `.kboard.json` boards) with verbatim frontmatter preservation, SHA-256 conflict guards, atomic writes, path-jail enforcement, and recycle-bin deletes.
- **Structured Object Types & Views**: custom properties, backlinks (`object_links`), and Table, Kanban, List, and Gallery views.
- **Block editor & Mermaid diagrams**: strict Mermaid rendering with DOMPurify sanitization.
- **Infinite boards**: freehand drawing (`perfect-freehand`), board elements, and canonical Git-friendly JSON (viewport stored separately in SQLite).
- **Local HTTP API (`127.0.0.1:31019`) & MCP stdio server**: default off, pairing flow, scoped per-space `read`/`read_write` API keys (`krt_` prefix), rate limiting, and persistent audit logging.
- **`karsabase-cli`** binary (`status`, `space`, `doc`, `board`, `key`, `mcp`) and agent-connect helpers.
- **CI & security baselines**: GitHub Actions CI, Dependabot config, OWASP Top 10 checklist (`SECURITY.md`), and Tauri CSP hardening.
