use super::*;
use rusqlite::{params, Connection, Result};
use std::path::Path;
use uuid::Uuid;

fn is_ignored_import_dir(segment: &str) -> bool {
    if segment.starts_with('.') {
        return true;
    }
    matches!(
        segment.to_ascii_lowercase().as_str(),
        "node_modules" | "target" | "dist" | "build" | "__pycache__"
    )
}

fn is_supported_import_filename(filename: &str) -> bool {
    let lower = filename.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown") || lower.ends_with(".txt")
}

fn strip_supported_extension(filename: &str) -> String {
    let lower = filename.to_ascii_lowercase();
    let trimmed = if lower.ends_with(".markdown") {
        &filename[..filename.len() - 9]
    } else if lower.ends_with(".txt") {
        &filename[..filename.len() - 4]
    } else if lower.ends_with(".md") {
        &filename[..filename.len() - 3]
    } else {
        filename
    };
    let clean = trimmed.trim();
    if clean.is_empty() {
        "Untitled".to_string()
    } else {
        clean.to_string()
    }
}

/// Atomically creates a new Space seeded with defaults and imports all supported
/// Markdown/text files from the supplied folder entries, recording subfolder paths
/// in the `tags` property and synchronizing FTS5.
pub fn import_space_from_folder(
    conn: &mut Connection,
    input: ImportSpaceFromFolderInput,
) -> Result<ImportSpaceFromFolderResult> {
    let space_name = input.space_name.trim().to_string();
    if space_name.is_empty() {
        return Err(invalid_input("space name cannot be empty"));
    }
    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("📁")
        .to_string();

    struct PreparedFile {
        sort_key: String,
        title: String,
        folder_tag: Option<String>,
        content: String,
    }

    let mut accepted: Vec<PreparedFile> = Vec::new();
    let mut skipped_count: usize = 0;

    for file in input.files {
        let normalized = file.relative_path.replace('\\', "/");
        let segments: Vec<&str> = normalized
            .split('/')
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != ".")
            .collect();
        if segments.is_empty() {
            skipped_count += 1;
            continue;
        }
        let filename = segments[segments.len() - 1];
        let dir_parts = &segments[..segments.len() - 1];
        if dir_parts.iter().any(|seg| is_ignored_import_dir(seg))
            || !is_supported_import_filename(filename)
            || dir_parts.contains(&"..")
        {
            skipped_count += 1;
            continue;
        }

        let folder_tag = if dir_parts.is_empty() {
            None
        } else {
            Some(dir_parts.join("/"))
        };
        accepted.push(PreparedFile {
            sort_key: segments.join("/").to_ascii_lowercase(),
            title: strip_supported_extension(filename),
            folder_tag,
            content: file.content,
        });
    }

    if accepted.is_empty() {
        return Err(invalid_input(
            "no supported markdown or text files found in folder",
        ));
    }

    accepted.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));

    let now = now_epoch_secs();
    let space_id = Uuid::new_v4().to_string();
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO spaces (id, name, icon, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![space_id, space_name, icon, now, now],
    )?;

    let page_type_id = seed_space_defaults(&tx, &space_id)?;

    let mut first_object_id: Option<String> = None;
    let imported_count = accepted.len();

    for (idx, item) in accepted.into_iter().enumerate() {
        let object_id = Uuid::new_v4().to_string();
        if first_object_id.is_none() {
            first_object_id = Some(object_id.clone());
        }
        // Give earlier sorted items slightly higher updated_at so ordering stays intuitive.
        let ts = now + (imported_count.saturating_sub(idx) as i64);
        let folder_path = item.folder_tag.unwrap_or_default();

        for anc in collect_ancestor_paths(&folder_path) {
            tx.execute(
                "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![Uuid::new_v4().to_string(), space_id, anc, now],
            )?;
        }

        tx.execute(
            "INSERT INTO objects (id, space_id, type_id, title, icon, cover, folder_path, is_archived, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, '', ?6, 0, ?7, ?8)",
            params![object_id, space_id, page_type_id, item.title, "📄", folder_path, ts, ts],
        )?;

        let blocks = parse_markdown_to_blocks(&item.content);
        for (pos, b) in blocks.into_iter().enumerate() {
            let block_id = Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    block_id,
                    object_id,
                    b.parent_block_id,
                    pos as i64,
                    b.block_type,
                    b.content_json,
                    b.props_json
                ],
            )?;
        }

        sync_object_fts(&tx, &object_id)?;
    }

    tx.commit()?;

    Ok(ImportSpaceFromFolderResult {
        space: Space {
            id: space_id,
            name: space_name,
            icon,
            source_kind: "db".to_string(),
            root_path: None,
            created_at: now,
            updated_at: now,
        },
        imported_count,
        skipped_count,
        first_object_id,
    })
}

/// Opens a local directory as a hybrid Linked Folder Space (files on disk are the
/// single source of truth; SQLite holds the FTS5/tree/UI cache).
pub fn open_linked_folder_space(
    conn: &mut Connection,
    input: OpenLinkedFolderInput,
) -> Result<LinkedSyncResult> {
    let raw_path = input.root_path.trim();
    if raw_path.is_empty() {
        return Err(invalid_input("folder path cannot be empty"));
    }
    let canonical = std::fs::canonicalize(raw_path)
        .map_err(|err| invalid_input(format!("failed to open folder: {}", err)))?;
    if !canonical.is_dir() {
        return Err(invalid_input("selected path is not a directory"));
    }
    let display_root = crate::vault::normalize_root_display(&canonical);

    // Reuse existing linked space if the same root folder is already mounted.
    let existing_id: Option<String> = {
        let mut stmt = conn.prepare(
            "SELECT id, root_path FROM spaces WHERE source_kind = 'folder' AND root_path IS NOT NULL",
        )?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>>>()?;
        rows.into_iter()
            .find(|(_, rp)| rp.eq_ignore_ascii_case(&display_root))
            .map(|(id, _)| id)
    };

    let space_id = if let Some(id) = existing_id {
        id
    } else {
        let name = input
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| crate::vault::folder_basename(&canonical));
        let icon = input
            .icon
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("📂")
            .to_string();
        let now = now_epoch_secs();
        let id = Uuid::new_v4().to_string();

        conn.execute(
            "INSERT INTO spaces (id, name, icon, source_kind, root_path, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'folder', ?4, ?5, ?6)",
            params![id, name, icon, display_root, now, now],
        )?;
        seed_space_defaults(conn, &id)?;
        id
    };

    sync_linked_space(conn, &space_id, None)
}

/// Re-scans a Linked Folder Space and reconciles SQLite cache (objects, blocks, folders, FTS5).
/// When `preserve_object_id` is supplied, that object's cached blocks and `file_hash` are left
/// untouched so an active dirty editor won't have its conflict guard silently overwritten.
pub fn sync_linked_space(
    conn: &mut Connection,
    space_id: &str,
    preserve_object_id: Option<&str>,
) -> Result<LinkedSyncResult> {
    let space = fetch_space_by_id(conn, space_id)?;
    if space.source_kind != "folder" {
        return Err(invalid_input("space is not a linked folder space"));
    }
    let root = space
        .root_path
        .as_deref()
        .ok_or_else(|| invalid_input("linked space is missing root_path"))?;

    let scan = crate::vault::scan_folder_markdown(Path::new(root)).map_err(invalid_input)?;
    let page_type_id: String = conn.query_row(
        "SELECT id FROM object_types WHERE space_id = ?1 AND key = 'page' LIMIT 1",
        [space_id],
        |row| row.get(0),
    )?;

    let existing_rows: Vec<(String, String, Option<i64>, Option<String>)> = {
        let mut stmt = conn.prepare(
            "SELECT id, file_rel_path, file_mtime_ms, file_hash
             FROM objects
             WHERE space_id = ?1 AND file_rel_path IS NOT NULL",
        )?;
        let rows = stmt
            .query_map([space_id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    let mut existing_by_rel =
        std::collections::HashMap::<String, (String, Option<i64>, Option<String>)>::new();
    for (id, rel, mtime, hash) in existing_rows {
        existing_by_rel.insert(rel, (id, mtime, hash));
    }

    let mut seen_rels = std::collections::HashSet::<String>::new();
    let mut added = 0usize;
    let mut updated = 0usize;
    let mut removed = 0usize;
    let mut first_object_id: Option<String> = None;

    let now = now_epoch_secs();
    let tx = conn.transaction()?;

    for file in &scan.files {
        seen_rels.insert(file.rel_path.clone());
        let obj_id = if let Some((existing_id, old_mtime, old_hash)) =
            existing_by_rel.get(&file.rel_path)
        {
            let unchanged = old_hash.as_deref() == Some(file.hash.as_str())
                && *old_mtime == Some(file.mtime_ms);
            let is_preserved = preserve_object_id == Some(existing_id.as_str());
            if !unchanged && !is_preserved {
                tx.execute(
                    "UPDATE objects
                     SET title = ?1, folder_path = ?2, file_mtime_ms = ?3, file_hash = ?4, frontmatter_raw = ?5, is_archived = 0, updated_at = ?6
                     WHERE id = ?7",
                    params![
                        file.title,
                        file.folder_path,
                        file.mtime_ms,
                        file.hash,
                        file.frontmatter_raw,
                        now,
                        existing_id
                    ],
                )?;
                tx.execute(
                    "DELETE FROM object_links WHERE source_object_id = ?1",
                    [existing_id],
                )?;
                tx.execute("DELETE FROM blocks WHERE object_id = ?1", [existing_id])?;
                let blocks = parse_markdown_to_blocks(&file.body);
                for (pos, b) in blocks.into_iter().enumerate() {
                    tx.execute(
                        "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                        params![
                            Uuid::new_v4().to_string(),
                            existing_id,
                            b.parent_block_id,
                            pos as i64,
                            b.block_type,
                            b.content_json,
                            b.props_json
                        ],
                    )?;
                }
                sync_object_fts(&tx, existing_id)?;
                updated += 1;
            }
            existing_id.clone()
        } else {
            let new_id = Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO objects (id, space_id, type_id, title, icon, cover, folder_path, file_rel_path, file_mtime_ms, file_hash, frontmatter_raw, is_archived, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, '📄', '', ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11)",
                params![
                    new_id,
                    space_id,
                    page_type_id,
                    file.title,
                    file.folder_path,
                    file.rel_path,
                    file.mtime_ms,
                    file.hash,
                    file.frontmatter_raw,
                    now,
                    now
                ],
            )?;
            let blocks = parse_markdown_to_blocks(&file.body);
            for (pos, b) in blocks.into_iter().enumerate() {
                tx.execute(
                    "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        Uuid::new_v4().to_string(),
                        new_id,
                        b.parent_block_id,
                        pos as i64,
                        b.block_type,
                        b.content_json,
                        b.props_json
                    ],
                )?;
            }
            sync_object_fts(&tx, &new_id)?;
            added += 1;
            new_id
        };

        if first_object_id.is_none() {
            first_object_id = Some(obj_id);
        }
    }

    let board_type_id: Option<String> = tx
        .query_row(
            "SELECT id FROM object_types WHERE space_id = ?1 AND layout = 'board' LIMIT 1",
            [space_id],
            |row| row.get(0),
        )
        .ok();

    for board in &scan.boards {
        seen_rels.insert(board.rel_path.clone());
        let obj_id = if let Some((existing_id, old_mtime, old_hash)) =
            existing_by_rel.get(&board.rel_path)
        {
            let unchanged = old_hash.as_deref() == Some(board.hash.as_str())
                && *old_mtime == Some(board.mtime_ms);
            let is_preserved = preserve_object_id == Some(existing_id.as_str());
            if !unchanged && !is_preserved {
                tx.execute(
                    "UPDATE objects
                     SET title = ?1, folder_path = ?2, file_mtime_ms = ?3, file_hash = ?4, is_archived = 0, updated_at = ?5
                     WHERE id = ?6",
                    params![
                        board.title,
                        board.folder_path,
                        board.mtime_ms,
                        board.hash,
                        now,
                        existing_id
                    ],
                )?;
                tx.execute(
                    "INSERT INTO boards (object_id, doc_json, schema_version, updated_at, viewport_json)
                     VALUES (?1, ?2, ?3, ?4, '')
                     ON CONFLICT(object_id) DO UPDATE SET
                        doc_json = excluded.doc_json,
                        schema_version = excluded.schema_version,
                        updated_at = excluded.updated_at",
                    params![existing_id, board.doc_json, board.schema_version, now],
                )?;
                sync_object_fts(&tx, existing_id)?;
                updated += 1;
            }
            existing_id.clone()
        } else {
            let Some(ref bt_id) = board_type_id else {
                continue;
            };
            let new_id = Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO objects (id, space_id, type_id, title, icon, cover, folder_path, file_rel_path, file_mtime_ms, file_hash, frontmatter_raw, is_archived, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 'layout-dashboard', '', ?5, ?6, ?7, ?8, '', 0, ?9, ?10)",
                params![
                    new_id,
                    space_id,
                    bt_id,
                    board.title,
                    board.folder_path,
                    board.rel_path,
                    board.mtime_ms,
                    board.hash,
                    now,
                    now
                ],
            )?;
            tx.execute(
                "INSERT INTO boards (object_id, doc_json, schema_version, updated_at, viewport_json)
                 VALUES (?1, ?2, ?3, ?4, '')",
                params![new_id, board.doc_json, board.schema_version, now],
            )?;
            sync_object_fts(&tx, &new_id)?;
            added += 1;
            new_id
        };

        if first_object_id.is_none() {
            first_object_id = Some(obj_id);
        }
    }

    for (rel, (id, _, _)) in existing_by_rel {
        if !seen_rels.contains(&rel) && preserve_object_id != Some(id.as_str()) {
            tx.execute("DELETE FROM objects_fts WHERE object_id = ?1", [&id])?;
            tx.execute("DELETE FROM objects WHERE id = ?1", [&id])?;
            removed += 1;
        }
    }

    // Reconcile folder index cleanly with actual directories present on disk.
    tx.execute("DELETE FROM folders WHERE space_id = ?1", [space_id])?;
    for f in &scan.folders {
        for anc in collect_ancestor_paths(f) {
            tx.execute(
                "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![Uuid::new_v4().to_string(), space_id, anc, now],
            )?;
        }
    }

    tx.execute(
        "UPDATE spaces SET updated_at = ?1 WHERE id = ?2",
        params![now, space_id],
    )?;
    tx.commit()?;

    Ok(LinkedSyncResult {
        space: fetch_space_by_id(conn, space_id)?,
        added,
        updated,
        removed,
        skipped_count: scan.skipped_count,
        truncated: scan.truncated,
        first_object_id,
    })
}

pub fn check_object_disk_status(conn: &Connection, object_id: &str) -> Result<ObjectDiskStatus> {
    let row: (String, Option<String>, Option<i64>, Option<String>) = conn.query_row(
        "SELECT space_id, file_rel_path, file_mtime_ms, file_hash FROM objects WHERE id = ?1",
        [object_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )?;
    let (space_id, rel_opt, db_mtime_ms, db_hash) = row;
    let (source_kind, root_path) = get_space_source(conn, &space_id)?;
    if source_kind != "folder" {
        return Ok(ObjectDiskStatus {
            status: "db".to_string(),
            file_rel_path: None,
            disk_mtime_ms: None,
            db_mtime_ms: None,
        });
    }
    let (Some(root), Some(rel)) = (root_path.as_deref(), rel_opt.as_deref()) else {
        return Ok(ObjectDiskStatus {
            status: "missing".to_string(),
            file_rel_path: rel_opt,
            disk_mtime_ms: None,
            db_mtime_ms,
        });
    };
    let (target, norm_rel) =
        crate::vault::resolve_jailed_vault_file(Path::new(root), rel).map_err(invalid_input)?;
    if !target.exists() {
        return Ok(ObjectDiskStatus {
            status: "missing".to_string(),
            file_rel_path: Some(norm_rel),
            disk_mtime_ms: None,
            db_mtime_ms,
        });
    }
    let bytes = crate::vault::read_file_nofollow(&target)
        .map_err(|err| invalid_input(format!("failed to read file: {}", err)))?;
    let disk_mtime = crate::vault::file_mtime_ms(&target);
    let unchanged = db_hash
        .as_deref()
        .is_some_and(|stored| crate::vault::stored_hash_matches(stored, &bytes));
    let status = if unchanged { "unchanged" } else { "modified" };
    Ok(ObjectDiskStatus {
        status: status.to_string(),
        file_rel_path: Some(norm_rel),
        disk_mtime_ms: Some(disk_mtime),
        db_mtime_ms,
    })
}

pub fn reload_object_from_disk(conn: &mut Connection, object_id: &str) -> Result<ObjectDetail> {
    let (space_id, rel_opt): (String, Option<String>) = conn.query_row(
        "SELECT space_id, file_rel_path FROM objects WHERE id = ?1",
        [object_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (source_kind, root_path) = get_space_source(conn, &space_id)?;
    if source_kind != "folder" {
        return get_object_detail(conn, object_id);
    }
    let root = root_path
        .as_deref()
        .ok_or_else(|| invalid_input("linked space is missing root_path"))?;
    let rel = rel_opt.ok_or_else(|| invalid_input("object is not backed by a file"))?;
    let (target, _) =
        crate::vault::resolve_jailed_vault_file(Path::new(root), &rel).map_err(invalid_input)?;
    let text = crate::vault::read_file_nofollow(&target)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .ok_or_else(|| invalid_input("failed to read file from disk as UTF-8".to_string()))?;
    let hash = crate::vault::content_hash_hex(text.as_bytes());
    let mtime_ms = crate::vault::file_mtime_ms(&target);
    let now = now_epoch_secs();

    if crate::vault::is_supported_board_filename(&rel) {
        let fallback_title = rel
            .rsplit('/')
            .next()
            .map(crate::vault::strip_board_extension)
            .unwrap_or_else(|| "Untitled".to_string());
        let (title, schema_version, canonical_doc) =
            crate::vault::parse_board_disk_metadata(&text, &fallback_title)
                .map_err(invalid_input)?;
        let tx = conn.transaction()?;
        tx.execute(
            "UPDATE objects SET title = ?1, file_mtime_ms = ?2, file_hash = ?3, updated_at = ?4 WHERE id = ?5",
            params![title, mtime_ms, hash, now, object_id],
        )?;
        tx.execute(
            "INSERT INTO boards (object_id, doc_json, schema_version, updated_at, viewport_json)
             VALUES (?1, ?2, ?3, ?4, '')
             ON CONFLICT(object_id) DO UPDATE SET
                doc_json = excluded.doc_json,
                schema_version = excluded.schema_version,
                updated_at = excluded.updated_at",
            params![object_id, canonical_doc, schema_version, now],
        )?;
        sync_object_fts(&tx, object_id)?;
        tx.commit()?;
        return get_object_detail(conn, object_id);
    }

    let (frontmatter_raw, body) = crate::vault::split_frontmatter_verbatim(&text);

    let tx = conn.transaction()?;
    tx.execute(
        "UPDATE objects SET file_mtime_ms = ?1, file_hash = ?2, frontmatter_raw = ?3, updated_at = ?4 WHERE id = ?5",
        params![mtime_ms, hash, frontmatter_raw, now, object_id],
    )?;
    tx.execute(
        "DELETE FROM object_links WHERE source_object_id = ?1",
        [object_id],
    )?;
    tx.execute("DELETE FROM blocks WHERE object_id = ?1", [object_id])?;
    let blocks = parse_markdown_to_blocks(&body);
    for (pos, b) in blocks.into_iter().enumerate() {
        tx.execute(
            "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                Uuid::new_v4().to_string(),
                object_id,
                b.parent_block_id,
                pos as i64,
                b.block_type,
                b.content_json,
                b.props_json
            ],
        )?;
    }
    sync_object_fts(&tx, object_id)?;
    tx.commit()?;

    get_object_detail(conn, object_id)
}
