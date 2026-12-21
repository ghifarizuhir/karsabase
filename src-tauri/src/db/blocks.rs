use super::*;
use rusqlite::{params, Connection, Result};
use std::path::Path;
use uuid::Uuid;

const VALID_BLOCK_TYPES: &[&str] = &[
    "paragraph",
    "heading_1",
    "heading_2",
    "heading_3",
    "todo",
    "bullet_list",
    "numbered_list",
    "quote",
    "code",
    "divider",
    "table",
    "image",
];

pub(super) fn extract_span_plain_text(content_json: &str) -> String {
    let mut block_text = String::new();
    if let Ok(serde_json::Value::Array(spans)) =
        serde_json::from_str::<serde_json::Value>(content_json)
    {
        for span in spans {
            if span.get("type").and_then(|v| v.as_str()) == Some("mention") {
                if let Some(label) = span.get("label").and_then(|v| v.as_str()) {
                    if !block_text.is_empty() && !block_text.ends_with(char::is_whitespace) {
                        block_text.push(' ');
                    }
                    block_text.push('@');
                    block_text.push_str(label);
                }
            } else if let Some(t) = span.get("text").and_then(|v| v.as_str()) {
                block_text.push_str(t);
            }
        }
    }
    block_text
}

fn extract_mention_target_ids(content_json: &str) -> Vec<String> {
    let mut targets: Vec<String> = Vec::new();
    if let Ok(serde_json::Value::Array(spans)) =
        serde_json::from_str::<serde_json::Value>(content_json)
    {
        for span in spans {
            if span.get("type").and_then(|v| v.as_str()) == Some("mention") {
                if let Some(obj_id) = span.get("object_id").and_then(|v| v.as_str()) {
                    let trimmed = obj_id.trim();
                    if !trimmed.is_empty() && !targets.iter().any(|existing| existing == trimmed) {
                        targets.push(trimmed.to_string());
                    }
                }
            }
        }
    }
    targets
}

fn extract_table_plain_text(props_json: &str) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Ok(props) = serde_json::from_str::<serde_json::Value>(props_json) {
        if let Some(headers) = props.get("headers").and_then(|v| v.as_array()) {
            let h_texts: Vec<&str> = headers
                .iter()
                .filter_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()))
                .collect();
            if !h_texts.is_empty() {
                parts.push(h_texts.join(" "));
            }
        }
        if let Some(rows) = props.get("rows").and_then(|v| v.as_array()) {
            for row in rows {
                if let Some(cells) = row.as_array() {
                    let c_texts: Vec<&str> = cells
                        .iter()
                        .filter_map(|v| v.as_str().map(str::trim).filter(|s| !s.is_empty()))
                        .collect();
                    if !c_texts.is_empty() {
                        parts.push(c_texts.join(" "));
                    }
                }
            }
        }
    }
    parts.join("\n")
}

/// Extracts plain text across all blocks belonging to an object for FTS5 indexing.
pub fn extract_object_body_text(conn: &Connection, object_id: &str) -> Result<String> {
    let mut stmt = conn.prepare(
        "SELECT block_type, content_json, props_json FROM blocks WHERE object_id = ?1 ORDER BY position ASC, rowid ASC",
    )?;
    let rows = stmt
        .query_map([object_id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut parts: Vec<String> = Vec::new();
    for (block_type, content_json, props_json) in rows {
        let block_text = if block_type == "table" {
            extract_table_plain_text(&props_json)
        } else {
            extract_span_plain_text(&content_json)
        };
        if !block_text.trim().is_empty() {
            parts.push(block_text);
        }
    }
    Ok(parts.join("\n"))
}

/// Keeps `objects_fts` synchronized with the object's current title, archive state, and block text.
pub fn save_object_blocks(conn: &mut Connection, input: SaveBlocksInput) -> Result<Vec<Block>> {
    // Verify the parent object exists and read linked-folder metadata before rewriting.
    let meta: Option<(String, Option<String>, Option<String>, String)> = conn
        .query_row(
            "SELECT space_id, file_rel_path, file_hash, frontmatter_raw FROM objects WHERE id = ?1",
            [&input.object_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .ok();
    let Some((space_id, file_rel_path, stored_hash, frontmatter_raw)) = meta else {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    };

    // Validate all incoming blocks before mutating anything.
    for b in &input.blocks {
        if !VALID_BLOCK_TYPES.contains(&b.block_type.as_str()) {
            return Err(invalid_input(format!(
                "unsupported block_type: {}",
                b.block_type
            )));
        }
        let parsed_content: serde_json::Value = serde_json::from_str(&b.content_json)
            .map_err(|err| invalid_input(format!("invalid content_json: {}", err)))?;
        if !parsed_content.is_array() {
            return Err(invalid_input("content_json must be a JSON array"));
        }
        let parsed_props: serde_json::Value = serde_json::from_str(&b.props_json)
            .map_err(|err| invalid_input(format!("invalid props_json: {}", err)))?;
        if !parsed_props.is_object() {
            return Err(invalid_input("props_json must be a JSON object"));
        }
    }

    let (source_kind, root_path) = get_space_source(conn, &space_id)?;
    let mut disk_update: Option<(i64, String)> = None;
    if source_kind == "folder" {
        if let (Some(root), Some(rel)) = (root_path.as_deref(), file_rel_path.as_deref()) {
            let (target, _) = crate::vault::resolve_jailed_markdown_file(Path::new(root), rel)
                .map_err(invalid_input)?;
            let force = input.force_overwrite.unwrap_or(false);
            if !force && target.exists() {
                if let Ok(existing_bytes) = crate::vault::read_file_nofollow(&target) {
                    let expected = input.expected_hash.as_deref().or(stored_hash.as_deref());
                    if let Some(exp) = expected {
                        if !crate::vault::stored_hash_matches(exp, &existing_bytes) {
                            return Err(invalid_input(
                                "CONFLICT: File was modified outside karsabase. Reload or overwrite to continue.",
                            ));
                        }
                    }
                }
            }
            let tuples: Vec<(String, String, String)> = input
                .blocks
                .iter()
                .map(|b| {
                    (
                        b.block_type.clone(),
                        b.content_json.clone(),
                        b.props_json.clone(),
                    )
                })
                .collect();
            let rendered = render_markdown_body(&tuples);
            let body = if rendered.is_empty() {
                String::new()
            } else {
                format!("{}\n", rendered)
            };
            let full_md = crate::vault::join_frontmatter_and_body(&frontmatter_raw, &body);
            disk_update = Some(
                crate::vault::atomic_write_jailed(Path::new(root), rel, &full_md)
                    .map_err(invalid_input)?,
            );
        }
    }

    let now = now_epoch_secs();
    let tx = conn.transaction()?;

    tx.execute(
        "DELETE FROM object_links WHERE source_object_id = ?1",
        [&input.object_id],
    )?;
    tx.execute(
        "DELETE FROM blocks WHERE object_id = ?1",
        [&input.object_id],
    )?;

    for (pos, b) in input.blocks.into_iter().enumerate() {
        let block_id =
            b.id.map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| Uuid::new_v4().to_string());

        tx.execute(
            "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                block_id,
                input.object_id,
                b.parent_block_id,
                pos as i64,
                b.block_type,
                b.content_json,
                b.props_json
            ],
        )?;

        for target_id in extract_mention_target_ids(&b.content_json) {
            if target_id == input.object_id {
                continue;
            }
            let target_exists: i64 = tx.query_row(
                "SELECT COUNT(*) FROM objects WHERE id = ?1",
                [&target_id],
                |row| row.get(0),
            )?;
            if target_exists > 0 {
                tx.execute(
                    "INSERT OR IGNORE INTO object_links (source_object_id, target_object_id, source_block_id)
                     VALUES (?1, ?2, ?3)",
                    params![input.object_id, target_id, block_id],
                )?;
            }
        }
    }

    if let Some((mtime_ms, hash)) = disk_update {
        tx.execute(
            "UPDATE objects SET updated_at = ?1, file_mtime_ms = ?2, file_hash = ?3 WHERE id = ?4",
            params![now, mtime_ms, hash, input.object_id],
        )?;
    } else {
        tx.execute(
            "UPDATE objects SET updated_at = ?1 WHERE id = ?2",
            params![now, input.object_id],
        )?;
    }

    sync_object_fts(&tx, &input.object_id)?;
    tx.commit()?;

    let mut stmt = conn.prepare(
        "SELECT id, object_id, parent_block_id, position, block_type, content_json, props_json
         FROM blocks
         WHERE object_id = ?1
         ORDER BY position ASC, rowid ASC",
    )?;
    let blocks = stmt
        .query_map([&input.object_id], |row| {
            Ok(Block {
                id: row.get(0)?,
                object_id: row.get(1)?,
                parent_block_id: row.get(2)?,
                position: row.get(3)?,
                block_type: row.get(4)?,
                content_json: row.get(5)?,
                props_json: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(blocks)
}

pub fn get_object_backlinks(
    conn: &Connection,
    target_object_id: &str,
) -> Result<Vec<BacklinkItem>> {
    let mut stmt = conn.prepare(
        "SELECT l.source_object_id, o.title, o.type_id, l.source_block_id, b.content_json
         FROM object_links l
         JOIN objects o ON o.id = l.source_object_id
         JOIN blocks b ON b.id = l.source_block_id
         WHERE l.target_object_id = ?1 AND o.is_archived = 0
         ORDER BY o.updated_at DESC, b.position ASC",
    )?;

    let items = stmt
        .query_map([target_object_id], |row| {
            let content_json: String = row.get(4)?;
            let raw_text = extract_span_plain_text(&content_json);
            let trimmed = raw_text.trim();
            let snippet = if trimmed.chars().count() > 140 {
                let truncated: String = trimmed.chars().take(140).collect();
                format!("{}…", truncated.trim_end())
            } else {
                trimmed.to_string()
            };

            Ok(BacklinkItem {
                source_object_id: row.get(0)?,
                source_title: row.get(1)?,
                source_type_id: row.get(2)?,
                source_block_id: row.get(3)?,
                snippet,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    Ok(items)
}
