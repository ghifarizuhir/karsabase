use crate::db::*;
use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use std::path::Path;
use uuid::Uuid;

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
    let type_lookup = SpaceTypeLookup::load(conn, space_id)?;
    let prop_map = load_prop_defs_map(conn, space_id)?;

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
    let mut deferred_relations: Vec<DeferredRelation> = Vec::new();

    for file in &scan.files {
        seen_rels.insert(file.rel_path.clone());
        let resolved_type_id = type_lookup.resolve(&file.frontmatter_raw);
        let resolved_title =
            extract_frontmatter_title(&file.frontmatter_raw).unwrap_or_else(|| file.title.clone());
        let obj_id = if let Some((existing_id, old_mtime, old_hash)) =
            existing_by_rel.get(&file.rel_path)
        {
            let unchanged = old_hash.as_deref() == Some(file.hash.as_str())
                && *old_mtime == Some(file.mtime_ms);
            let is_preserved = preserve_object_id == Some(existing_id.as_str());
            if !unchanged && !is_preserved {
                tx.execute(
                    "UPDATE objects
                     SET type_id = ?1, title = ?2, folder_path = ?3, file_mtime_ms = ?4, file_hash = ?5, frontmatter_raw = ?6, is_archived = 0, updated_at = ?7
                     WHERE id = ?8",
                    params![
                        resolved_type_id,
                        resolved_title,
                        file.folder_path,
                        file.mtime_ms,
                        file.hash,
                        file.frontmatter_raw,
                        now,
                        existing_id
                    ],
                )?;
                let mut rels = apply_frontmatter_props_tx(
                    &tx,
                    space_id,
                    existing_id,
                    &file.frontmatter_raw,
                    &prop_map,
                )?;
                deferred_relations.append(&mut rels);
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
                "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, file_rel_path, file_mtime_ms, file_hash, frontmatter_raw, is_archived, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, '', ?5, ?6, ?7, ?8, ?9, 0, ?10, ?11)",
                params![
                    new_id,
                    space_id,
                    resolved_type_id,
                    resolved_title,
                    file.folder_path,
                    file.rel_path,
                    file.mtime_ms,
                    file.hash,
                    file.frontmatter_raw,
                    now,
                    now
                ],
            )?;
            let mut rels = apply_frontmatter_props_tx(
                &tx,
                space_id,
                &new_id,
                &file.frontmatter_raw,
                &prop_map,
            )?;
            deferred_relations.append(&mut rels);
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

    // Pass 2: resolve frontmatter relation paths once all objects in the space exist.
    resolve_deferred_relations_tx(&tx, space_id, &deferred_relations)?;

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
                "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, file_rel_path, file_mtime_ms, file_hash, frontmatter_raw, is_archived, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 'layout-dashboard', ?5, ?6, ?7, ?8, '', 0, ?9, ?10)",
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
