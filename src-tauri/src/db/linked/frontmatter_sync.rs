use crate::db::*;
use crate::vault::{parse_frontmatter_entries, upsert_frontmatter_fields, FrontmatterValue};
use rusqlite::{params, Connection, Result};
use std::collections::HashMap;
use std::path::Path;

pub(crate) fn resolve_default_doc_type_id(conn: &Connection, space_id: &str) -> Result<String> {
    conn.query_row(
        "SELECT id FROM object_types WHERE space_id = ?1 AND layout != 'board'
         ORDER BY CASE key
             WHEN 'spec' THEN 0
             WHEN 'brief' THEN 1
             WHEN 'page' THEN 2
             ELSE 3
         END
         LIMIT 1",
        [space_id],
        |row| row.get(0),
    )
}

pub(crate) struct SpaceTypeLookup {
    pub default_doc_type_id: String,
    by_key_or_name: HashMap<String, String>,
}

impl SpaceTypeLookup {
    pub(crate) fn load(conn: &Connection, space_id: &str) -> Result<Self> {
        let default_doc_type_id = resolve_default_doc_type_id(conn, space_id)?;
        let mut stmt =
            conn.prepare("SELECT id, key, name, layout FROM object_types WHERE space_id = ?1")?;
        let mut by_key_or_name = HashMap::new();
        let rows = stmt
            .query_map([space_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                ))
            })?
            .collect::<Result<Vec<_>>>()?;
        for (id, key, name, layout) in rows {
            if layout == "board" {
                continue;
            }
            by_key_or_name.insert(key.trim().to_ascii_lowercase(), id.clone());
            by_key_or_name.insert(name.trim().to_ascii_lowercase(), id);
        }
        Ok(Self {
            default_doc_type_id,
            by_key_or_name,
        })
    }

    pub(crate) fn resolve(&self, frontmatter_raw: &str) -> String {
        for (k, v) in parse_frontmatter_entries(frontmatter_raw) {
            if k.eq_ignore_ascii_case("type") {
                if let Some(s) = v.as_str() {
                    let norm = s.trim().to_ascii_lowercase();
                    if let Some(id) = self.by_key_or_name.get(&norm) {
                        return id.clone();
                    }
                }
            }
        }
        self.default_doc_type_id.clone()
    }
}

pub(crate) struct DeferredRelation {
    pub object_id: String,
    pub property_id: String,
    pub raw_target: String,
}

fn load_prop_defs_by_key(
    conn: &Connection,
    space_id: &str,
) -> Result<HashMap<String, (String, String)>> {
    let mut stmt =
        conn.prepare("SELECT id, key, data_type FROM property_defs WHERE space_id = ?1")?;
    let rows = stmt
        .query_map([space_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>>>()?;
    let mut map = HashMap::new();
    for (id, key, data_type) in rows {
        map.insert(key.to_ascii_lowercase(), (id, data_type));
    }
    Ok(map)
}

/// Applies parsed YAML frontmatter fields to an object's `property_values` in SQLite.
/// Clears previously synced values for known non-relation property keys missing from frontmatter.
/// Returns deferred `relation` entries to resolve in Pass 2 after all files are indexed.
pub(crate) fn apply_frontmatter_props_tx(
    tx: &Connection,
    _space_id: &str,
    object_id: &str,
    frontmatter_raw: &str,
    prop_map: &HashMap<String, (String, String)>,
) -> Result<Vec<DeferredRelation>> {
    let entries = parse_frontmatter_entries(frontmatter_raw);

    // Clear existing managed property values for this object so removals on disk propagate.
    tx.execute(
        "DELETE FROM property_values WHERE object_id = ?1",
        [object_id],
    )?;

    let mut deferred = Vec::new();
    for (raw_key, val) in entries {
        let key = raw_key.trim().to_ascii_lowercase();
        if key == "title" || key == "type" {
            continue;
        }
        let Some((prop_id, data_type)) = prop_map.get(&key) else {
            continue;
        };
        if data_type == "relation" {
            if let Some(target) = val.as_str() {
                if !target.trim().is_empty() {
                    deferred.push(DeferredRelation {
                        object_id: object_id.to_string(),
                        property_id: prop_id.clone(),
                        raw_target: target.trim().to_string(),
                    });
                }
            }
            continue;
        }
        let json_val = match data_type.as_str() {
            "multi_select" => match val {
                FrontmatterValue::Array(items) => serde_json::json!(items),
                FrontmatterValue::String(s) => serde_json::json!([s]),
                other => other.to_json_value(),
            },
            _ => val.to_json_value(),
        };
        let value_json = json_val.to_string();
        tx.execute(
            "INSERT INTO property_values (object_id, property_id, value_json)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(object_id, property_id) DO UPDATE SET value_json = excluded.value_json",
            params![object_id, prop_id, value_json],
        )?;
    }

    Ok(deferred)
}

/// Resolves deferred `relation` frontmatter entries (stored as relative file paths in YAML)
/// into target `object_id` UUIDs in `property_values`.
pub(crate) fn resolve_deferred_relations_tx(
    tx: &Connection,
    space_id: &str,
    deferred: &[DeferredRelation],
) -> Result<()> {
    if deferred.is_empty() {
        return Ok(());
    }
    let mut stmt = tx.prepare(
        "SELECT id, file_rel_path FROM objects WHERE space_id = ?1 AND file_rel_path IS NOT NULL",
    )?;
    let rows = stmt
        .query_map([space_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut by_rel: HashMap<String, String> = HashMap::new();
    for (id, rel) in rows {
        let norm = rel.replace('\\', "/").to_ascii_lowercase();
        by_rel.insert(norm, id);
    }

    for item in deferred {
        let norm_target = item
            .raw_target
            .replace('\\', "/")
            .trim_start_matches("./")
            .to_ascii_lowercase();
        let target_id = by_rel
            .get(&norm_target)
            .or_else(|| by_rel.get(&format!("{}.md", norm_target)))
            .cloned();
        if let Some(tid) = target_id {
            let value_json = serde_json::json!(tid).to_string();
            tx.execute(
                "INSERT INTO property_values (object_id, property_id, value_json)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(object_id, property_id) DO UPDATE SET value_json = excluded.value_json",
                params![item.object_id, item.property_id, value_json],
            )?;
        }
    }
    Ok(())
}

pub(crate) fn extract_frontmatter_title(frontmatter_raw: &str) -> Option<String> {
    for (k, v) in parse_frontmatter_entries(frontmatter_raw) {
        if k.eq_ignore_ascii_case("title") {
            if let Some(s) = v.as_str() {
                let trimmed = s.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }
    None
}

pub(crate) fn load_prop_defs_map(
    conn: &Connection,
    space_id: &str,
) -> Result<HashMap<String, (String, String)>> {
    load_prop_defs_by_key(conn, space_id)
}

/// Writes an object's managed metadata (`title`, `type`, and `property_values`) back to the
/// YAML frontmatter of its `.md` file on disk in a Linked Folder Space, preserving unknown keys
/// and updating `frontmatter_raw`, `file_mtime_ms`, and `file_hash` in SQLite.
///
/// No-op for DB spaces or board (`.kboard.json`) objects.
pub(crate) fn sync_object_frontmatter_to_disk(conn: &Connection, object_id: &str) -> Result<()> {
    let meta: Option<(String, String, String, Option<String>, String)> = conn
        .query_row(
            "SELECT space_id, type_id, title, file_rel_path, frontmatter_raw FROM objects WHERE id = ?1",
            [object_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )
        .ok();
    let Some((space_id, type_id, title, Some(rel), stored_fm)) = meta else {
        return Ok(());
    };
    if !crate::vault::is_supported_markdown_filename(&rel) {
        return Ok(());
    }
    let (source_kind, root_path) = get_space_source(conn, &space_id)?;
    if source_kind != "folder" {
        return Ok(());
    }
    let Some(root) = root_path.as_deref() else {
        return Ok(());
    };
    let (target, norm_rel) =
        crate::vault::resolve_jailed_markdown_file(Path::new(root), &rel).map_err(invalid_input)?;
    if !target.exists() {
        return Ok(());
    }

    let type_key: String = conn.query_row(
        "SELECT key FROM object_types WHERE id = ?1",
        [&type_id],
        |r| r.get(0),
    )?;

    let mut defs_stmt = conn.prepare(
        "SELECT id, key, data_type FROM property_defs WHERE space_id = ?1 ORDER BY rowid ASC",
    )?;
    let defs = defs_stmt
        .query_map([&space_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut pv_stmt =
        conn.prepare("SELECT property_id, value_json FROM property_values WHERE object_id = ?1")?;
    let pv_map: HashMap<String, String> = pv_stmt
        .query_map([object_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .collect();

    let mut updates: Vec<(String, Option<FrontmatterValue>)> = Vec::with_capacity(defs.len() + 2);
    if !title.trim().is_empty() {
        updates.push((
            "title".to_string(),
            Some(FrontmatterValue::String(title.clone())),
        ));
    }
    updates.push(("type".to_string(), Some(FrontmatterValue::String(type_key))));

    for (prop_id, prop_key, data_type) in defs {
        let Some(raw_json) = pv_map.get(&prop_id) else {
            updates.push((prop_key, None));
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(raw_json) else {
            updates.push((prop_key, None));
            continue;
        };
        if data_type == "relation" {
            let target_rel = val.as_str().and_then(|tid| {
                conn.query_row(
                    "SELECT file_rel_path FROM objects WHERE id = ?1",
                    [tid],
                    |r| r.get::<_, Option<String>>(0),
                )
                .ok()
                .flatten()
            });
            updates.push((prop_key, target_rel.map(FrontmatterValue::String)));
        } else {
            updates.push((prop_key, FrontmatterValue::from_json_value(&val)));
        }
    }

    let disk_text = crate::vault::read_file_nofollow(&target)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .unwrap_or_default();
    let (disk_fm, disk_body) = crate::vault::split_frontmatter_verbatim(&disk_text);
    let base_fm = if !disk_fm.is_empty() {
        &disk_fm
    } else {
        &stored_fm
    };
    let next_fm = upsert_frontmatter_fields(base_fm, &updates);
    let next_full = crate::vault::join_frontmatter_and_body(&next_fm, &disk_body);

    let (mtime_ms, hash) =
        crate::vault::atomic_write_jailed(Path::new(root), &norm_rel, &next_full)
            .map_err(invalid_input)?;
    conn.execute(
        "UPDATE objects SET frontmatter_raw = ?1, file_mtime_ms = ?2, file_hash = ?3 WHERE id = ?4",
        params![next_fm, mtime_ms, hash, object_id],
    )?;

    Ok(())
}
