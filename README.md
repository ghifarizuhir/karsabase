# karsabase

**Local-first, object-based knowledge workspace** — built with **Tauri v2**, **Svelte 5**, and **SQLite**.

Combine structured objects and views, Markdown documents, infinite freehand boards, Mermaid diagrams, and scoped AI agent access in one fast desktop app where your files stay on disk.

> **Demo workspace:** see [`samples/launch-demo/`](samples/launch-demo/) for the workspace used in screenshots and walkthroughs.

## Features

- **Linked Folder Spaces (no lock-in)** — Point karsabase at any local folder. Documents are plain `.md` files (with frontmatter preserved verbatim) and boards are Git-friendly `.kboard.json` files. SQLite is a fast, rebuildable index.
- **Structured objects & views** — Define object types with custom properties and backlinks, then switch seamlessly between **Table**, **Kanban**, **List**, and **Gallery** views.
- **Documents & Mermaid diagrams** — Block-based editor with inline image blocks (drag-and-drop, paste, `/image`), built-in Mermaid rendering (sanitized via DOMPurify), and 16-language syntax-highlighted code blocks.
- **Infinite boards** — Freehand drawing, shapes, and diagrams saved as canonical JSON (viewport state kept separately in SQLite to avoid noisy diffs).
- **Safe AI agent access (default off)** — Connect agents through the local HTTP API (`127.0.0.1:31019`) with per-space `read`/`read_write` API keys, pairing approval, rate limits, and audit logs. Manage keys and pairing in **Settings → AI & Integrations**; review activity in **Settings → Audit log**.
- **Local-first & offline** — No cloud account required. Strict CSP and minimal Tauri capabilities.
- **Update notifications** — On launch (at most once every 24 hours) karsabase checks the latest GitHub Release and shows an **Update available** button at the bottom of the sidebar when a newer version exists. The button opens the release page for a manual download; updates are never installed automatically.

## Download

Pre-built binaries for `v0.2.0` are available on [GitHub Releases](https://github.com/ghifarizuhir/karsabase/releases/tag/v0.2.0):

- **Windows installer (x64, NSIS):** [`karsabase_0.2.0_x64-setup.exe`](https://github.com/ghifarizuhir/karsabase/releases/download/v0.2.0/karsabase_0.2.0_x64-setup.exe) (5.08 MiB)
- **CLI helper:** [`karsabase-cli.exe`](https://github.com/ghifarizuhir/karsabase/releases/download/v0.2.0/karsabase-cli.exe) (2.93 MiB)
- Verify downloads against the published [`SHA256SUMS.txt`](https://github.com/ghifarizuhir/karsabase/releases/download/v0.2.0/SHA256SUMS.txt) (`SHA-256` checksums).
- _Note:_ Release binaries are not yet code-signed and do not auto-install updates. The app only checks GitHub Releases for a newer version (at most once per 24 hours) and links to the release page (see [`SECURITY.md`](SECURITY.md)).

The Windows installer also installs `karsabase-cli.exe` next to `karsabase.exe` and adds that folder to the user `PATH` (removed again on uninstall). After installing, open a new terminal and run `karsabase-cli status`. The standalone `karsabase-cli.exe` download above is optional (same binary) for machines without the desktop app or manual placement on `PATH`.

## Development

Prerequisites: Node.js 20+, Rust (stable), and [Tauri v2 prerequisites](https://v2.tauri.app/start/prerequisites/).

```bash
npm install
npm run check          # svelte-check + TypeScript
npm test               # Vitest unit/contract tests
npm run build          # Vite production build to dist/
npm run tauri dev      # Desktop app (Vite port 1440)
cargo test --manifest-path src-tauri/Cargo.toml
```

Build the CLI helper:

```bash
cargo build --manifest-path src-tauri/Cargo.toml --bin karsabase-cli
```

- Vite dev server port: `1440` (override with `KARSABASE_VITE_PORT`; note `tauri.conf.json` `devUrl` uses `1440`).
- Database location: AppData `karsabase.db` (override directory with `KARSABASE_DATA_DIR`).

## Local HTTP API

The Local API runs on `http://127.0.0.1:31019` (disabled by default; enable in **Settings → AI & Integrations**, pairing and API keys are managed in the same page).

- Full endpoint, pairing, error format, and client docs: [`docs/LOCAL_API.md`](docs/LOCAL_API.md)
- Machine-readable index: `GET /v1`
- Security model & OWASP checklist: [`SECURITY.md`](SECURITY.md)

## Contributing & Feedback

- Found a bug or have an idea? Open an issue using the repository issue templates.
- Changes are tracked in [`CHANGELOG.md`](CHANGELOG.md).

## License

Licensed under the [Apache License, Version 2.0](LICENSE). Copyright 2026 Karsalabs.
