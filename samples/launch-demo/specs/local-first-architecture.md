---
title: "Local-First Sync Architecture"
type: "Spec"
status: "Approved"
tags: ["architecture", "local-first"]
---

# Local-First Sync Architecture

Every Linked Folder Space keeps **plain files on disk** as the source of truth and uses SQLite (WAL + FTS5) as a fast, rebuildable local index.

```mermaid
flowchart LR
    Disk["Linked Folder (.md / .kboard.json)"] <-->|Atomic write + SHA-256 guard| Vault["Rust Vault Layer"]
    Vault <--> DB[("SQLite + FTS5")]
    DB <--> UI["Svelte 5 Desktop App"]
    DB <--> Agent["Local HTTP API / MCP (default off)"]
```

## Guarantees
- [x] Frontmatter preserved verbatim on save
- [x] Conflict detection via SHA-256 `file_hash`
- [x] Path-jail validation rejects symlink escapes
- [x] Viewport state stays in SQLite so `.kboard.json` diffs remain clean
