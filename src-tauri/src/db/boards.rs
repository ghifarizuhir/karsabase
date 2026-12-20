use super::*;
use rusqlite::{params, Connection, Result};
use std::path::Path;

pub fn get_board(conn: &Connection, object_id: &str) -> Result<BoardData> {
    let row = conn.query_row(
        "SELECT doc_json, schema_version, updated_at, viewport_json FROM boards WHERE object_id = ?1",
        params![object_id],
        |row| {
            let doc_json: String = row.get(0)?;
            let schema_version: i64 = row.get(1)?;
            let updated_at: i64 = row.get(2)?;
            let viewport_json: String = row.get(3)?;
            Ok((doc_json, schema_version, updated_at, viewport_json))
        },
    );
    match row {
        Ok((doc_json, schema_version, updated_at, viewport_json)) => {
            let merged =
                crate::vault::merge_board_disk_json_with_viewport(&doc_json, &viewport_json);
            Ok(BoardData {
                object_id: object_id.to_string(),
                doc_json: merged,
                schema_version,
                updated_at,
            })
        }
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            // Make sure the object exists so we do not hand out phantom boards.
            conn.query_row(
                "SELECT 1 FROM objects WHERE id = ?1",
                params![object_id],
                |_| Ok(()),
            )?;
            Ok(BoardData {
                object_id: object_id.to_string(),
                doc_json: String::new(),
                schema_version: 1,
                updated_at: 0,
            })
        }
        Err(err) => Err(err),
    }
}

pub fn save_board(conn: &Connection, input: SaveBoardInput) -> Result<BoardData> {
    let now = now_epoch_secs();
    let version = input.schema_version.unwrap_or(1);

    let (space_id, title, file_rel_path): (String, String, Option<String>) = conn.query_row(
        "SELECT space_id, title, file_rel_path FROM objects WHERE id = ?1",
        params![input.object_id],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
    )?;

    let existing_viewport: String = conn
        .query_row(
            "SELECT viewport_json FROM boards WHERE object_id = ?1",
            params![input.object_id],
            |row| row.get(0),
        )
        .unwrap_or_default();

    let (canonical_doc_json, extracted_vp) =
        crate::vault::canonicalize_board_disk_json(&input.doc_json, &title, version)
            .map_err(invalid_input)?;
    let viewport_json = extracted_vp.unwrap_or(existing_viewport);

    // Mirror canonical board JSON to disk for Linked Folder Spaces.
    let (source_kind, root_path) = get_space_source(conn, &space_id)?;
    let mut disk_update: Option<(i64, String)> = None;
    if source_kind == "folder" {
        if let (Some(root), Some(rel)) = (root_path.as_deref(), file_rel_path.as_deref()) {
            if crate::vault::is_supported_board_filename(rel) {
                crate::vault::resolve_jailed_vault_file(Path::new(root), rel)
                    .map_err(invalid_input)?;
                let (mtime_ms, hash) =
                    crate::vault::atomic_write_jailed(Path::new(root), rel, &canonical_doc_json)
                        .map_err(invalid_input)?;
                disk_update = Some((mtime_ms, hash));
            }
        }
    }

    conn.execute(
        "INSERT INTO boards (object_id, doc_json, schema_version, updated_at, viewport_json)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(object_id) DO UPDATE SET
            doc_json = excluded.doc_json,
            schema_version = excluded.schema_version,
            updated_at = excluded.updated_at,
            viewport_json = excluded.viewport_json",
        params![
            input.object_id,
            canonical_doc_json,
            version,
            now,
            viewport_json
        ],
    )?;

    if let Some((mtime_ms, hash)) = disk_update {
        conn.execute(
            "UPDATE objects SET file_mtime_ms = ?1, file_hash = ?2, updated_at = ?3 WHERE id = ?4",
            params![mtime_ms, hash, now, input.object_id],
        )?;
    } else {
        conn.execute(
            "UPDATE objects SET updated_at = ?1 WHERE id = ?2",
            params![now, input.object_id],
        )?;
    }

    let merged =
        crate::vault::merge_board_disk_json_with_viewport(&canonical_doc_json, &viewport_json);
    Ok(BoardData {
        object_id: input.object_id,
        doc_json: merged,
        schema_version: version,
        updated_at: now,
    })
}
