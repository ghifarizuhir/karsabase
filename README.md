# karsabase

**Local-first Project Blueprint Cockpit for AI-assisted solo builders** — built with **Tauri v2**, **Svelte 5**, and **SQLite**.

Turn rough app ideas into visual architecture boards, Feature Specs, ADRs, and a phased Task roadmap — stored as Git-friendly files inside `.karsabase/` and executed step by step with your own local coding agents (**Antigravity CLI**, **OpenCode**, **Claude Code**, **Codex CLI**).

> **Demo workspace:** see [`samples/launch-demo/`](samples/launch-demo/) for the workspace used in screenshots and walkthroughs.

## Features

- **Project Repo Spaces (`.karsabase/`, no lock-in)** — Open any project repo to store blueprints inside `<repo_root>/.karsabase/` (`specs/`, `tasks/`, `decisions/`, `boards/`), keeping root repo docs like `README.md` untouched. Two-way YAML frontmatter sync keeps `type`, `status`, `phase`, `priority`, and relative-path `relation` fields synced between Markdown files and SQLite/Kanban.
- **Stage-Gated Vibecoding Flows** — Go from idea to code with explicit human review gates:
  1. **Gate 1 · Kickstart Interview** — Describe your idea; your agent asks structured clarifying questions, writes a `Project Brief`, and draws an `Architecture Map` board.
  2. **Gate 2 · Roadmap & Specs** — Adjust the visual board, then click **Generate Roadmap** to create ADRs, linked Feature Specs, and phased Tasks.
  3. **Gate 3 · Scoped Task Build** — Click **▶ Run** on a `Ready` Kanban card to run your agent with strictly scoped context (Task + linked Spec + Accepted ADRs + Board summary), then review `git diff --stat` and **Approve → Done** or **Request Revision**.
- **Built-in Agent Runner (BYO-Harness & Optional BYOK)** — Drives locally installed **Antigravity CLI (`agy`)**, **OpenCode (`opencode`)**, **Claude Code (`claude`)**, and **Codex CLI (`codex`)** with live event streaming, session resume, clean process-tree kill (`Job Object` / `killpg`), ephemeral single-space `krt_` keys, and optional owner-only BYOK keys (`agent_secrets.json`).
- **Blueprint Objects & Multi-View Roadmap** — Canonical `Brief`, `Board`, `Spec`, `Task`, and `Decision` (ADR) types with `Roadmap Board`, `By Phase`, and `All Tasks` views.
- **Documents, Mermaid & Git-Friendly Infinite Boards** — Block-based editor with inline images, Mermaid v13 rendering (sanitized via DOMPurify), syntax-highlighted code blocks, and infinite boards saved as canonical `.kboard.json` with automatic group layout & auto-grow.
- **Safe Local HTTP API (default off)** — Loopback API (`127.0.0.1:31019`) with pairing, scoped `read`/`read_write` keys, rate limits, and audit log.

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
