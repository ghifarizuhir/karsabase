---
title: "ADR-001: Plain Files as Source of Truth"
type: "Decision"
status: "Accepted"
tags: ["adr", "storage"]
---

# ADR-001: Plain Files as Source of Truth

## Context
Cloud note apps lock user knowledge into proprietary formats. Developers and researchers want Git-friendly files they can inspect, back up, and edit anywhere.

## Decision
Store Linked Folder Space documents as standard Markdown (`.md`) with verbatim frontmatter, and boards as canonicalized JSON (`.kboard.json`) with viewport state separated into SQLite.

## Consequences
- Zero lock-in and clean `git diff` history.
- External edits sync automatically via the filesystem watcher.
- Safe AI agent mutations stay auditable in `audit_log`.
