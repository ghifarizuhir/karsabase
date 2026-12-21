use super::access::{lookup_object_meta, normalize_uuid, require_accessible_space};
use super::error::{AgentOpError, OpResult};
use super::schema::{build_properties_map, load_space_property_defs};
use crate::auth::AccessContext;
use crate::db::get_object_detail;
use crate::db::search_objects;
use crate::db::ObjectSummary;
use rusqlite::Connection;
use serde_json::json;
use serde_json::Value;

/// Resolves the absolute disk path for an object in a linked folder space.
pub fn resolve_object_file_path(
    conn: &Connection,
    space_id: &str,
    file_rel_path: Option<&str>,
) -> Option<String> {
    let rel = file_rel_path?.trim();
    if rel.is_empty() {
        return None;
    }
    let root: Option<String> = conn
        .query_row(
            "SELECT root_path FROM spaces WHERE id = ?1",
            [space_id],
            |row| row.get(0),
        )
        .ok()
        .flatten();
    let root = root?;
    if root.trim().is_empty() {
        return None;
    }
    let mut path = std::path::PathBuf::from(root);
    for part in rel.split(['/', '\\']) {
        if !part.is_empty() {
            path.push(part);
        }
    }
    Some(path.to_string_lossy().to_string())
}

/// Serializes an `ObjectSummary` enriched with `type_key`, `type_name`, `layout`, `file_path`, and
/// human-readable `properties` map (`key -> parsed value`).
pub fn object_summary_payload(conn: &Connection, summary: &ObjectSummary) -> OpResult<Value> {
    let mut val =
        serde_json::to_value(summary).map_err(|e| AgentOpError::internal(e.to_string()))?;
    if let Value::Object(ref mut map) = val {
        map.insert("object_id".to_string(), json!(summary.id));
        let file_path =
            resolve_object_file_path(conn, &summary.space_id, summary.file_rel_path.as_deref());
        map.insert("file_path".to_string(), json!(file_path));
        if let Ok(meta) = lookup_object_meta(conn, &summary.id) {
            map.insert("type_key".to_string(), json!(meta.type_key));
            map.insert("type_name".to_string(), json!(meta.type_name));
            map.insert("layout".to_string(), json!(meta.layout));
        }
        let defs = load_space_property_defs(conn, &summary.space_id)?;
        let detail = get_object_detail(conn, &summary.id)
            .map_err(|e| AgentOpError::internal(e.to_string()))?;
        let properties = build_properties_map(&defs, &detail.property_values);
        map.insert("properties".to_string(), Value::Object(properties));
    }
    Ok(val)
}

pub fn query_space_objects(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
    filter: &SpaceObjectFilter<'_>,
) -> OpResult<Vec<Value>> {
    let space_id = require_accessible_space(conn, access, space_id, false)?;
    let kind = filter.kind.unwrap_or("all");
    if !matches!(kind, "all" | "board" | "doc") {
        return Err(
            AgentOpError::bad_request("invalid_query", format!("invalid kind '{}'", kind))
                .with_hint("valid values: all, board, doc"),
        );
    }
    let type_id_filter = match filter.type_id {
        Some(raw) => Some(normalize_uuid(raw, "type")?),
        None => None,
    };

    let mut stmt = conn
        .prepare(
            "SELECT o.id, o.space_id, o.type_id, t.key, t.name, o.title, o.icon, t.layout,
                    o.folder_path, o.file_rel_path, o.is_archived, o.created_at, o.updated_at
             FROM objects o
             JOIN object_types t ON t.id = o.type_id
             WHERE o.space_id = ?1 AND o.is_archived = 0
             ORDER BY o.folder_path ASC, o.title ASC",
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;

    let items: Vec<Value> = stmt
        .query_map([&space_id], |r| {
            let id: String = r.get(0)?;
            Ok(json!({
                "id": id,
                "object_id": id,
                "space_id": r.get::<_, String>(1)?,
                "type_id": r.get::<_, String>(2)?,
                "type_key": r.get::<_, String>(3)?,
                "type_name": r.get::<_, String>(4)?,
                "title": r.get::<_, String>(5)?,
                "icon": r.get::<_, String>(6)?,
                "layout": r.get::<_, String>(7)?,
                "folder_path": r.get::<_, String>(8)?,
                "file_rel_path": r.get::<_, Option<String>>(9)?,
                "is_archived": r.get::<_, i64>(10)? != 0,
                "created_at": r.get::<_, i64>(11)?,
                "updated_at": r.get::<_, i64>(12)?,
            }))
        })
        .map_err(|e| AgentOpError::internal(e.to_string()))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AgentOpError::internal(e.to_string()))?
        .into_iter()
        .filter(|v| {
            let layout = v["layout"].as_str().unwrap_or("");
            match kind {
                "board" if layout != "board" => return false,
                "doc" if layout == "board" => return false,
                _ => {}
            }
            if let Some(f) = filter.folder_path {
                if v["folder_path"].as_str().unwrap_or("") != f {
                    return false;
                }
            }
            if let Some(tk) = filter.type_key {
                if v["type_key"].as_str().unwrap_or("") != tk {
                    return false;
                }
            }
            if let Some(tid) = type_id_filter.as_deref() {
                if v["type_id"].as_str().unwrap_or("") != tid {
                    return false;
                }
            }
            true
        })
        .collect();

    Ok(items)
}

pub fn list_space_objects(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
    kind: Option<&str>,
    folder_path: Option<&str>,
    type_key: Option<&str>,
) -> OpResult<Vec<Value>> {
    query_space_objects(
        conn,
        access,
        space_id,
        &SpaceObjectFilter {
            kind,
            folder_path,
            type_key,
            type_id: None,
        },
    )
}

#[derive(Debug, Clone, Copy)]
pub struct ListObjectsParams<'a> {
    pub space_id: &'a str,
    pub kind: Option<&'a str>,
    pub folder_path: Option<&'a str>,
    pub type_key: Option<&'a str>,
    pub type_id: Option<&'a str>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub fn list_space_objects_page(
    conn: &Connection,
    access: Option<&AccessContext>,
    params: ListObjectsParams<'_>,
) -> OpResult<Value> {
    let limit = params.limit.unwrap_or(100);
    let offset = params.offset.unwrap_or(0);
    if !(1..=500).contains(&limit) {
        return Err(AgentOpError::bad_request(
            "invalid_query",
            "limit must be an integer between 1 and 500",
        )
        .with_hint("omit limit for the default (100); offset must be >= 0"));
    }
    if offset < 0 {
        return Err(AgentOpError::bad_request(
            "invalid_query",
            "offset must be an integer >= 0",
        ));
    }

    let all = query_space_objects(
        conn,
        access,
        params.space_id,
        &SpaceObjectFilter {
            kind: params.kind,
            folder_path: params.folder_path,
            type_key: params.type_key,
            type_id: params.type_id,
        },
    )?;
    let total = all.len();
    let objects: Vec<Value> = all
        .into_iter()
        .skip(offset as usize)
        .take(limit as usize)
        .collect();
    let has_more = offset as usize + objects.len() < total;
    Ok(json!({
        "objects": objects,
        "total": total,
        "limit": limit,
        "offset": offset,
        "has_more": has_more,
    }))
}

pub fn search_space_objects(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
    query: &str,
    limit: Option<i64>,
) -> OpResult<Value> {
    let space_id = require_accessible_space(conn, access, space_id, false)?;
    let results = search_objects(conn, &space_id, query, limit)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    serde_json::to_value(results).map_err(|e| AgentOpError::internal(e.to_string()))
}

pub fn search_space_objects_page(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
    query: &str,
    limit: Option<i64>,
) -> OpResult<Value> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Err(
            AgentOpError::bad_request("missing_query", "missing search query 'q'")
                .with_hint("use GET /v1/spaces/:id/objects to list recent objects"),
        );
    }
    let effective_limit = match limit {
        None => 20,
        Some(l) if (1..=50).contains(&l) => l,
        Some(_) => {
            return Err(AgentOpError::bad_request(
                "invalid_limit",
                "limit must be an integer between 1 and 50",
            ))
        }
    };
    let space_id = require_accessible_space(conn, access, space_id, false)?;
    let mut results = search_objects(conn, &space_id, trimmed, Some(effective_limit + 1))
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let has_more = results.len() as i64 > effective_limit;
    if has_more {
        results.truncate(effective_limit as usize);
    }
    let results_val =
        serde_json::to_value(results).map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(json!({
        "results": results_val,
        "limit": effective_limit,
        "has_more": has_more,
        "query": trimmed,
    }))
}

pub struct SpaceObjectFilter<'a> {
    kind: Option<&'a str>,
    folder_path: Option<&'a str>,
    type_key: Option<&'a str>,
    type_id: Option<&'a str>,
}
