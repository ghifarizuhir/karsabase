# karsabase — Product & Brand Brief

Single source of truth for **`karsabase-web`** (landing page & public docs) and **`karsabase-video`** (launch video & animations). Copy this file (plus `src-tauri/icons/icon.svg`) into companion repos when working outside the main repository.

---

## 1. Identity & Positioning

- **Name:** `karsabase` (lowercase wordmark)
- **One-liner:** Local-first Project Blueprint Cockpit for AI-assisted solo builders — built with Tauri v2, Svelte 5, and SQLite.
- **Short tagline options:**
  - *Visual blueprints & phased roadmaps for AI-assisted solo builders.*
  - *Idea → Architecture Board → Roadmap → Code, right next to your repo.*
  - *Local-first. Git-native `.karsabase/`. Powered by your own coding agents.*
- **Audience:** Solo developers and indie builders using local AI coding agents (**Antigravity CLI**, **OpenCode**, **Claude Code**, **Codex CLI**) who want clear architecture, specs, and phased task execution before writing code.
- **License:** Apache-2.0 (`Copyright 2026 Karsalabs`)
- **Current Release:** `v0.3.0`

---

## 2. Core Value Pillars (Exact Features in v0.2.0)

1. **Linked Folder Spaces — Your Files, Your Folder**
   - Backed by plain directories on disk: Markdown (`.md`) documents and canonical, Git-friendly board JSON (`.kboard.json`).
   - SQLite (WAL + FTS5) acts purely as a fast, rebuildable local cache/index.
   - Frontmatter is preserved verbatim on save; conflict detection uses SHA-256 `file_hash`; writes are atomic (temp file + rename); deletes go to the OS recycle bin; path-jail validation blocks symlink escapes.
   - Live filesystem watcher syncs external edits automatically.
2. **Structured Objects & Multi-View Collections**
   - Define **Object Types** (document/board layout, custom default properties) and **Objects** (title, icon, folder path, frontmatter, backlinks). Canonical types: Page, Task, Bookmark, Board, with cross-type Tags.
   - Switch seamlessly across **Table**, **Kanban**, **List**, and **Gallery** views.
   - Instant full-text search via SQLite FTS5 (`Ctrl+K`).
3. **Block Editor, Code, Mermaid & Infinite Boards**
   - Block-based Markdown editor with `/` slash commands, `@` mentions, heading outline, inline image blocks (drag-and-drop, paste, `/image`), and 16-language syntax-highlighted code blocks.
   - Built-in **Mermaid v13** diagram blocks (`Code | Split | Preview`, zoom `Fit`/`100%`, theme sync, strict sanitization via DOMPurify).
   - Infinite **boards** with freehand strokes (`perfect-freehand`), cards, object cards, minimap, and export. Viewport state stays in SQLite so `.kboard.json` stays clean in Git.
4. **Safe AI Agent Access (Default Off)**
   - **Local HTTP API** (`http://127.0.0.1:31019`) — disabled by default; enable in **Settings → AI & Integrations**.
   - Pairing approval flow, scoped per-space `read` / `read_write` API keys (`krt_` prefix, SHA-256 hashed), auth-failure rate limiting, and persistent `audit_log` (30 days / 5,000 rows, JSON/CSV export) in **Settings → Audit log**.
   - **`karsabase-cli`** helper for local scripts and agents: `status`, `space`, `doc`, `board`, `key` (supports `--api-key` for scoped access).
   - **Update notifications**: launch-time read-only GitHub Release check (max once per 24h, cached) with a sidebar button linking to the release page for manual download; no automatic install.

---

## 3. Trust & Security Claims (Verified in `SECURITY.md`)

- **Local-first & offline** — no cloud account required; no telemetry.
- **Strict CSP** — `script-src 'self'`, no `unsafe-eval`, `object-src 'none'`, `frame-ancestors 'none'`.
- **Loopback-only Local API** — binds to `127.0.0.1`, Host allowlist, rejects browser `Origin` headers (CSRF / DNS-rebinding defense).
- **Scoped agent keys** — per-space permissions + revocable + audited on every mutation.
- **Important disclosure for download page:** `v0.2.0` binaries are **not yet code-signed** and do **not** include an auto-updater; users should verify downloads against the published `SHA-256` checksum.

---

## 4. Brand & Design Tokens (from `src/app.css`)

### Logo
- Source SVG: `src-tauri/icons/icon.svg`
- PNG / ICO / ICNS: `src-tauri/icons/icon.png`, `icon.ico`, `icon.icns`, `32x32.png`, `128x128.png`, `128x128@2x.png`
- Rounded black squircle (`#0C0C0E` → `#000000`) with matte white/silver beveled mark (`#FFFFFF` → `#E4E4E7` → `#9F9FA8`).

### Color Palette — Dark Mode (primary hero aesthetic)
| Token | Value | Use |
| --- | --- | --- |
| `--bg-frame` | `#101010` | Outer frame / page background |
| `--bg-canvas` | `#171717` | Main canvas / hero mockup surface |
| `--bg-sidebar` | `#101010` | Sidebar / rail |
| `--bg-card` | `#1a1a1a` | Feature cards |
| `--bg-surface` | `#222222` | Interactive pills / buttons |
| `--bg-surface-hover` | `#2a2a2a` | Hover state |
| `--border-subtle` | `rgba(255, 255, 255, 0.065)` | Hairline borders |
| `--border-strong` | `rgba(255, 255, 255, 0.13)` | Active / elevated borders |
| `--text-primary` | `#ececec` | Headlines & body |
| `--text-secondary` | `#9b9b9b` | Subtitles & descriptions |
| `--text-muted` | `#666666` | Captions / metadata |
| `--accent-blue` | `#3b82f6` | Primary accent |
| `--accent-violet` | `#a78bfa` | Secondary accent (boards / diagrams) |
| `--accent-green` | `#4ade80` | Success / local-first / security badge |
| `--inline-code-color` | `#f3d2a2` | Code chips |

### Color Palette — Light Mode
| Token | Value |
| --- | --- |
| `--bg-frame` | `#f2f2f3` |
| `--bg-canvas` | `#ffffff` |
| `--bg-card` | `#f8f8fa` |
| `--text-primary` | `#18181b` |
| `--text-secondary` | `#52525b` |
| `--accent-blue` | `#2563eb` |
| `--accent-violet` | `#7c3aed` |
| `--accent-green` | `#16a34a` |

### Typography, Radii & Motion
- **Sans:** `"Inter", "Segoe UI", system-ui, -apple-system, sans-serif`
- **Mono:** `"JetBrains Mono", "Cascadia Code", Consolas, monospace`
- **Radii:** `--radius-sm: 6px`, `--radius-md: 10px`, `--radius-panel: 14px`
- **Motion curves:** `--ease-out: cubic-bezier(0.2, 0, 0, 1)`, `--ease-spring: cubic-bezier(0.22, 1, 0.36, 1)`
- **Timing:** fast `110ms`, med `180ms`, slow `240ms`

---

## 5. Current Release Metadata (`v0.2.0`)

- **Windows installer (NSIS):** `karsabase_0.2.0_x64-setup.exe` (`5.08 MiB`)
- **Installer SHA-256:** `913C11BC8C8F142C956DBB3E7D9D6996824D96ACAE19E339E175BEE1E628F64C`
- **CLI binary:** `karsabase-cli.exe` (`2.93 MiB`, SHA-256 `3274B229D9103817436BF5855D5719BD15A4B0E5B6D22B41DA57505ED46F8C31`)
- **Checksums file:** `SHA256SUMS.txt`
- **Demo workspace for screenshots & video:** `samples/launch-demo/`

---

## 6. Landing Page Section Blueprint (`karsabase-web`)

1. **Navbar:** Logo + wordmark, Features, Local API, Security, GitHub, Download CTA.
2. **Hero:** Headline + 1-sentence subtitle + Download Windows (`v0.2.0`) & View on GitHub CTAs + high-contrast dark UI mockup or looping demo video.
3. **4 Value Pillars:** Linked Folder Spaces, Structured Objects & Views, Docs + Mermaid + Boards, Scoped Local AI Agents.
4. **Interactive / Visual Showcase:** Tabs flipping between *Table / Kanban / List / Gallery*, *Markdown + Mermaid*, *Infinite Board*, and *Folder on Disk ↔ Live Sync*.
5. **Security & Local-First Trust Strip:** Plain files, SQLite FTS5, default-off API, audit log, strict CSP, Apache-2.0.
6. **Download Section:** Installer link (`v0.2.0`), `SHA-256` copy button, SmartScreen note (unsigned MVP), link to `CHANGELOG.md` / GitHub Releases.
7. **Footer:** Docs (`LOCAL_API.md`, `SECURITY.md`), Issues, License (`Apache-2.0`), Copyright.

---

## 7. Launch Video Storyboard — 45s (`karsabase-video`)

Use `samples/launch-demo/` for all screen captures. Keep captions readable without sound.

| Time | Scene | Visual | On-Screen Text |
| --- | --- | --- | --- |
| `0–5s` | Hook | Cluttered cloud tabs / scattered `.md` + whiteboard tabs | *Scattered notes. Cloud lock-in.* |
| `5–12s` | Reveal | Dark matte `karsabase` icon & desktop window slide in (`#101010` / `#171717`) | *Meet karsabase.* |
| `12–22s` | Structured Views | Flip `Table → Kanban → List → Gallery` on `launch-demo` | *Structured objects. Four views.* |
| `22–32s` | Docs + Mermaid + Board | Open `local-first-architecture.md`, render Mermaid, jump to board with freehand strokes | *Write, diagram, sketch — in one place.* |
| `32–40s` | Local-First + AI Agent | Split view: `.md` file on disk updating live + Local API agent call + Audit Log entry | *Plain files on disk. Safe AI agent access.* |
| `40–45s` | CTA | Clean dark end-card with `karsabase` logo, URL, `v0.2.0 · Apache-2.0` | *Local-first. Fast. Yours.* |

**Export targets:** `16:9` (landing/YouTube/X), `1:1` or `4:5` (feed), `9:16` (Shorts/Reels), plus muted `10–15s` WebM/MP4 hero loop.
