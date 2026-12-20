use super::*;
use rusqlite::{params, Connection, Result};

pub fn sync_object_fts(conn: &Connection, object_id: &str) -> Result<()> {
    conn.execute("DELETE FROM objects_fts WHERE object_id = ?1", [object_id])?;

    let row: Option<(String, i64)> = conn
        .query_row(
            "SELECT title, is_archived FROM objects WHERE id = ?1",
            [object_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();

    if let Some((title, is_archived)) = row {
        if is_archived == 0 {
            let body = extract_object_body_text(conn, object_id)?;
            conn.execute(
                "INSERT INTO objects_fts (object_id, title, body) VALUES (?1, ?2, ?3)",
                params![object_id, title, body],
            )?;
        }
    }

    Ok(())
}

fn build_fts_prefix_query(raw: &str) -> Option<String> {
    let mut terms: Vec<String> = Vec::new();
    for part in raw.split_whitespace() {
        let mut current = String::new();
        for ch in part.chars() {
            if ch.is_alphanumeric() || ch == '_' {
                current.push(ch);
            } else if !current.is_empty() {
                terms.push(format!("\"{}\"*", current));
                current.clear();
            }
        }
        if !current.is_empty() {
            terms.push(format!("\"{}\"*", current));
        }
    }
    if terms.is_empty() {
        None
    } else {
        Some(terms.join(" "))
    }
}

fn row_to_search_result(
    row: &rusqlite::Row<'_>,
    snippet_col: Option<usize>,
    updated_col: usize,
) -> Result<SearchResult> {
    let object_id: String = row.get(0)?;
    let snippet = match snippet_col {
        Some(idx) => row.get::<_, Option<String>>(idx)?.unwrap_or_default(),
        None => String::new(),
    };
    Ok(SearchResult {
        id: object_id.clone(),
        object_id,
        space_id: row.get(4)?,
        title: row.get(1)?,
        type_id: row.get(2)?,
        type_key: row.get(5)?,
        type_name: row.get(6)?,
        layout: row.get(7)?,
        icon: row.get(3)?,
        folder_path: row.get(8)?,
        snippet,
        updated_at: row.get(updated_col)?,
    })
}

pub fn search_objects(
    conn: &Connection,
    space_id: &str,
    query: &str,
    limit: Option<i64>,
) -> Result<Vec<SearchResult>> {
    // Upper bound allows local_api to fetch `limit + 1` rows to compute has_more.
    let safe_limit = limit.unwrap_or(20).clamp(1, 51);
    let trimmed = query.trim();

    if trimmed.is_empty() {
        let mut stmt = conn.prepare(
            "SELECT o.id, o.title, o.type_id, o.icon, o.space_id, t.key, t.name, t.layout, o.folder_path, o.updated_at
             FROM objects o
             JOIN object_types t ON t.id = o.type_id
             WHERE o.space_id = ?1 AND o.is_archived = 0
             ORDER BY o.updated_at DESC, o.rowid DESC
             LIMIT ?2",
        )?;
        let rows = stmt
            .query_map(params![space_id, safe_limit], |row| {
                row_to_search_result(row, None, 9)
            })?
            .collect::<Result<Vec<_>>>()?;
        return Ok(rows);
    }

    if let Some(fts_query) = build_fts_prefix_query(trimmed) {
        let mut stmt = conn.prepare(
            "SELECT o.id, o.title, o.type_id, o.icon, o.space_id, t.key, t.name, t.layout, o.folder_path,
                    snippet(objects_fts, 2, '[', ']', '…', 16),
                    o.updated_at
             FROM objects_fts
             JOIN objects o ON o.id = objects_fts.object_id
             JOIN object_types t ON t.id = o.type_id
             WHERE objects_fts MATCH ?1 AND o.space_id = ?2 AND o.is_archived = 0
             ORDER BY bm25(objects_fts, 0.0, 5.0, 1.0), o.updated_at DESC
             LIMIT ?3",
        )?;
        let rows = stmt
            .query_map(params![fts_query, space_id, safe_limit], |row| {
                row_to_search_result(row, Some(9), 10)
            })?
            .collect::<Result<Vec<_>>>()?;
        return Ok(rows);
    }

    // Punctuation-only fallback via LIKE on title.
    let pattern = format!("%{}%", trimmed);
    let mut stmt = conn.prepare(
        "SELECT o.id, o.title, o.type_id, o.icon, o.space_id, t.key, t.name, t.layout, o.folder_path, o.updated_at
         FROM objects o
         JOIN object_types t ON t.id = o.type_id
         WHERE o.space_id = ?1 AND o.is_archived = 0 AND o.title LIKE ?2
         ORDER BY o.updated_at DESC, o.rowid DESC
         LIMIT ?3",
    )?;
    let rows = stmt
        .query_map(params![space_id, pattern, safe_limit], |row| {
            row_to_search_result(row, None, 9)
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn list_objects_with_properties(
    conn: &Connection,
    space_id: &str,
    type_id: Option<&str>,
) -> Result<Vec<ObjectWithProperties>> {
    let objects: Vec<(ObjectSummary, String)>;
    if let Some(tid) = type_id.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn.prepare(
            "SELECT id, space_id, type_id, title, icon, cover, folder_path, file_rel_path, is_archived, created_at, updated_at
             FROM objects
             WHERE space_id = ?1 AND type_id = ?2 AND is_archived = 0
             ORDER BY updated_at DESC, rowid DESC",
        )?;
        objects = stmt
            .query_map(params![space_id, tid], |row| {
                Ok((
                    ObjectSummary {
                        id: row.get(0)?,
                        space_id: row.get(1)?,
                        type_id: row.get(2)?,
                        title: row.get(3)?,
                        icon: row.get(4)?,
                        folder_path: row.get(6)?,
                        file_rel_path: row.get(7)?,
                        is_archived: row.get::<_, i64>(8)? != 0,
                        created_at: row.get(9)?,
                        updated_at: row.get(10)?,
                    },
                    row.get::<_, String>(5)?,
                ))
            })?
            .collect::<Result<Vec<_>>>()?;
    } else {
        let mut stmt = conn.prepare(
            "SELECT id, space_id, type_id, title, icon, cover, folder_path, file_rel_path, is_archived, created_at, updated_at
             FROM objects
             WHERE space_id = ?1 AND is_archived = 0
             ORDER BY updated_at DESC, rowid DESC",
        )?;
        objects = stmt
            .query_map([space_id], |row| {
                Ok((
                    ObjectSummary {
                        id: row.get(0)?,
                        space_id: row.get(1)?,
                        type_id: row.get(2)?,
                        title: row.get(3)?,
                        icon: row.get(4)?,
                        folder_path: row.get(6)?,
                        file_rel_path: row.get(7)?,
                        is_archived: row.get::<_, i64>(8)? != 0,
                        created_at: row.get(9)?,
                        updated_at: row.get(10)?,
                    },
                    row.get::<_, String>(5)?,
                ))
            })?
            .collect::<Result<Vec<_>>>()?;
    }

    let mut pv_map: std::collections::HashMap<String, Vec<PropertyValue>> =
        std::collections::HashMap::new();

    if let Some(tid) = type_id.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn.prepare(
            "SELECT pv.object_id, pv.property_id, pv.value_json
             FROM property_values pv
             JOIN objects o ON o.id = pv.object_id
             WHERE o.space_id = ?1 AND o.type_id = ?2 AND o.is_archived = 0",
        )?;
        let rows = stmt.query_map(params![space_id, tid], |row| {
            Ok(PropertyValue {
                object_id: row.get(0)?,
                property_id: row.get(1)?,
                value_json: row.get(2)?,
            })
        })?;
        for r in rows {
            let pv = r?;
            pv_map.entry(pv.object_id.clone()).or_default().push(pv);
        }
    } else {
        let mut stmt = conn.prepare(
            "SELECT pv.object_id, pv.property_id, pv.value_json
             FROM property_values pv
             JOIN objects o ON o.id = pv.object_id
             WHERE o.space_id = ?1 AND o.is_archived = 0",
        )?;
        let rows = stmt.query_map([space_id], |row| {
            Ok(PropertyValue {
                object_id: row.get(0)?,
                property_id: row.get(1)?,
                value_json: row.get(2)?,
            })
        })?;
        for r in rows {
            let pv = r?;
            pv_map.entry(pv.object_id.clone()).or_default().push(pv);
        }
    }

    let result = objects
        .into_iter()
        .map(|(object, cover)| {
            let property_values = pv_map.remove(&object.id).unwrap_or_default();
            ObjectWithProperties {
                object,
                cover,
                property_values,
            }
        })
        .collect();

    Ok(result)
}
