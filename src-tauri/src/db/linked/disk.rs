use crate::db::*;
use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use std::path::Path;
use uuid::Uuid;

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
    let type_lookup = SpaceTypeLookup::load(conn, &space_id)?;
    let prop_map = load_prop_defs_map(conn, &space_id)?;
    let resolved_type_id = type_lookup.resolve(&frontmatter_raw);
    let resolved_title = extract_frontmatter_title(&frontmatter_raw);

    let tx = conn.transaction()?;
    if let Some(ref title) = resolved_title {
        tx.execute(
            "UPDATE objects SET type_id = ?1, title = ?2, file_mtime_ms = ?3, file_hash = ?4, frontmatter_raw = ?5, updated_at = ?6 WHERE id = ?7",
            params![resolved_type_id, title, mtime_ms, hash, frontmatter_raw, now, object_id],
        )?;
    } else {
        tx.execute(
            "UPDATE objects SET type_id = ?1, file_mtime_ms = ?2, file_hash = ?3, frontmatter_raw = ?4, updated_at = ?5 WHERE id = ?6",
            params![resolved_type_id, mtime_ms, hash, frontmatter_raw, now, object_id],
        )?;
    }
    let deferred =
        apply_frontmatter_props_tx(&tx, &space_id, object_id, &frontmatter_raw, &prop_map)?;
    resolve_deferred_relations_tx(&tx, &space_id, &deferred)?;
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
