use crate::auth::AccessContext;
use crate::board_ops::{apply_board_ops, inspect_board_summary, BoardMutationOp};
use crate::db::{
    create_object, delete_object, delete_property_value, export_object_markdown, get_board,
    get_object_backlinks, get_object_detail, load_workspace_snapshot, parse_markdown_to_blocks,
    record_audit, save_board, save_object_blocks, search_objects, set_property_value,
    update_object, CreateObjectInput, NewAuditLog, ObjectSummary, PropertyDef, SaveBlocksInput,
    SaveBoardInput, SetPropertyValueInput, Space, UpdateObjectInput,
};
use crate::vault::split_frontmatter_verbatim;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgentOpErrorKind {
    NotFound,
    Forbidden,
    BadRequest,
    Conflict,
    Internal,
}

#[derive(Debug, Clone)]
pub struct AgentOpError {
    kind: AgentOpErrorKind,
    code: &'static str,
    message: String,
    hint: Option<String>,
}

impl AgentOpError {
    fn new(kind: AgentOpErrorKind, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            kind,
            code,
            message: message.into(),
            hint: None,
        }
    }

    pub fn not_found(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::NotFound, code, message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::Forbidden, "forbidden", message)
    }

    pub fn bad_request(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::BadRequest, code, message)
    }

    pub fn conflict(code: &'static str, message: impl Into<String>) -> Self {
        Self::new(AgentOpErrorKind::Conflict, code, message)
    }

    /// Internal errors are logged server-side; clients receive a generic message.
    pub fn internal(detail: impl Into<String>) -> Self {
        eprintln!("[agent_ops] internal error: {}", detail.into());
        Self::new(
            AgentOpErrorKind::Internal,
            "internal_error",
            "internal server error",
        )
    }

    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub fn kind(&self) -> AgentOpErrorKind {
        self.kind
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn hint(&self) -> Option<&str> {
        self.hint.as_deref()
    }

    pub fn into_message(self) -> String {
        self.message
    }

    pub fn http_status(&self) -> (u16, &'static str) {
        match self.kind {
            AgentOpErrorKind::NotFound => (404, "Not Found"),
            AgentOpErrorKind::Forbidden => (403, "Forbidden"),
            AgentOpErrorKind::BadRequest => (400, "Bad Request"),
            AgentOpErrorKind::Conflict => (409, "Conflict"),
            AgentOpErrorKind::Internal => (500, "Internal Server Error"),
        }
    }
}

impl From<AgentOpError> for String {
    fn from(err: AgentOpError) -> Self {
        err.into_message()
    }
}

pub type OpResult<T> = Result<T, AgentOpError>;

#[derive(Debug, Clone)]
pub struct ObjectLookup {
    pub id: String,
    pub space_id: String,
    pub title: String,
    pub file_rel_path: Option<String>,
    pub type_key: String,
    pub type_name: String,
    pub layout: String,
    pub icon: String,
}

/// Accepts any UUID representation accepted by the `uuid` crate and canonicalizes it to
/// lowercase hyphenated form. Invalid input never echoes back raw bytes.
pub fn normalize_uuid(raw: &str, resource: &str) -> OpResult<String> {
    Uuid::parse_str(raw).map(|u| u.to_string()).map_err(|_| {
        AgentOpError::bad_request(
            "invalid_uuid",
            format!("invalid {} id: expected a UUID", resource),
        )
        .with_hint("IDs are UUID strings, e.g. 8ac022e8-88a5-466b-a944-06329ccb1ad8")
    })
}

fn lookup_space(conn: &Connection, space_id: &str) -> OpResult<Space> {
    let space_id = normalize_uuid(space_id, "space")?;
    conn.query_row(
        "SELECT id, name, icon, source_kind, root_path, created_at, updated_at
         FROM spaces WHERE id = ?1",
        [&space_id],
        |row| {
            Ok(Space {
                id: row.get(0)?,
                name: row.get(1)?,
                icon: row.get(2)?,
                source_kind: row.get(3)?,
                root_path: row.get(4)?,
                created_at: row.get(5)?,
                updated_at: row.get(6)?,
            })
        },
    )
    .map_err(|err| match err {
        rusqlite::Error::QueryReturnedNoRows => {
            AgentOpError::not_found("space_not_found", format!("space '{}' not found", space_id))
        }
        other => AgentOpError::internal(other.to_string()),
    })
}

pub fn lookup_object_meta(conn: &Connection, object_id: &str) -> OpResult<ObjectLookup> {
    let object_id = normalize_uuid(object_id, "object")?;
    conn.query_row(
        "SELECT o.id, o.space_id, o.title, o.file_rel_path, o.icon,
                t.key, t.name, t.layout
         FROM objects o
         JOIN object_types t ON t.id = o.type_id
         WHERE o.id = ?1",
        [&object_id],
        |r| {
            Ok(ObjectLookup {
                id: r.get(0)?,
                space_id: r.get(1)?,
                title: r.get(2)?,
                file_rel_path: r.get(3)?,
                icon: r.get(4)?,
                type_key: r.get(5)?,
                type_name: r.get(6)?,
                layout: r.get(7)?,
            })
        },
    )
    .map_err(|err| match err {
        rusqlite::Error::QueryReturnedNoRows => AgentOpError::not_found(
            "object_not_found",
            format!("object '{}' not found", object_id),
        ),
        other => AgentOpError::internal(other.to_string()),
    })
}

fn require_read(access: Option<&AccessContext>, space_id: &str) -> OpResult<()> {
    if let Some(ctx) = access {
        ctx.require_space_read(space_id)
            .map_err(AgentOpError::forbidden)?;
    }
    Ok(())
}

fn require_write(access: Option<&AccessContext>, space_id: &str) -> OpResult<()> {
    if let Some(ctx) = access {
        ctx.require_space_write(space_id)
            .map_err(AgentOpError::forbidden)?;
    }
    Ok(())
}

/// Canonicalizes the space ID, enforces key scope (403/400), then verifies the
/// space exists (404). Returns the canonical lowercase space ID.
fn require_accessible_space(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
    write: bool,
) -> OpResult<String> {
    let canonical = normalize_uuid(space_id, "space")?;
    if write {
        require_write(access, &canonical)?;
    } else {
        require_read(access, &canonical)?;
    }
    lookup_space(conn, &canonical)?;
    Ok(canonical)
}

fn audit_actor(access: Option<&AccessContext>) -> (String, Option<String>, Option<String>) {
    match access {
        Some(ctx) => (
            "api_key".to_string(),
            Some(ctx.key_id.clone()),
            Some(ctx.name.clone()),
        ),
        None => ("local".to_string(), None, None),
    }
}

/// Records a mutating operation's outcome in `audit_log` (best-effort; never blocks the op).
fn log_op<T>(
    conn: &Connection,
    access: Option<&AccessContext>,
    action: &str,
    space_id: Option<&str>,
    object_id: Option<&str>,
    outcome: &OpResult<T>,
) {
    let (actor_kind, actor_id, actor_name) = audit_actor(access);
    let (result, detail) = match outcome {
        Ok(_) => ("ok".to_string(), json!({})),
        Err(err) if err.kind() == AgentOpErrorKind::Forbidden => (
            "denied".to_string(),
            json!({ "reason": err.message(), "code": err.code() }),
        ),
        Err(err) => (
            "error".to_string(),
            json!({ "reason": err.message(), "code": err.code() }),
        ),
    };
    let mut entry = NewAuditLog::new(&actor_kind, action, &result);
    entry.actor_id = actor_id;
    entry.actor_name = actor_name;
    entry.space_id = space_id.map(String::from);
    entry.object_id = object_id.map(String::from);
    entry.detail = detail;
    let _ = record_audit(conn, &entry);
}

pub fn list_accessible_spaces(
    conn: &Connection,
    access: Option<&AccessContext>,
) -> OpResult<Vec<Space>> {
    let snap = load_workspace_snapshot(conn).map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(snap
        .spaces
        .into_iter()
        .filter(|s| match access {
            Some(ctx) => ctx.can_access_space(&s.id),
            None => true,
        })
        .collect())
}

pub fn list_space_types(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
) -> OpResult<Vec<Value>> {
    let space_id = require_accessible_space(conn, access, space_id, false)?;
    let mut stmt = conn
        .prepare(
            "SELECT id, space_id, key, name, icon, layout
             FROM object_types
             WHERE space_id = ?1
             ORDER BY rowid ASC",
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let types = stmt
        .query_map([&space_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "space_id": r.get::<_, String>(1)?,
                "key": r.get::<_, String>(2)?,
                "name": r.get::<_, String>(3)?,
                "icon": r.get::<_, String>(4)?,
                "layout": r.get::<_, String>(5)?,
            }))
        })
        .map_err(|e| AgentOpError::internal(e.to_string()))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(types)
}

#[derive(Debug, Clone)]
struct PreparedPropertyOp {
    property_id: String,
    /// `None` clears/deletes the property value.
    value_json: Option<String>,
}

fn load_space_property_defs(conn: &Connection, space_id: &str) -> OpResult<Vec<PropertyDef>> {
    let mut stmt = conn
        .prepare(
            "SELECT id, space_id, key, name, data_type, options_json
             FROM property_defs
             WHERE space_id = ?1
             ORDER BY rowid ASC",
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let defs = stmt
        .query_map([space_id], |r| {
            Ok(PropertyDef {
                id: r.get(0)?,
                space_id: r.get(1)?,
                key: r.get(2)?,
                name: r.get(3)?,
                data_type: r.get(4)?,
                options_json: r.get(5)?,
            })
        })
        .map_err(|e| AgentOpError::internal(e.to_string()))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(defs)
}

fn parse_string_options(options_json: &str) -> Vec<String> {
    serde_json::from_str::<Value>(options_json)
        .ok()
        .and_then(|v| v.as_array().cloned())
        .map(|arr| {
            arr.into_iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn build_properties_map(
    defs: &[PropertyDef],
    values: &[crate::db::PropertyValue],
) -> Map<String, Value> {
    let mut key_by_id = std::collections::HashMap::<&str, &str>::with_capacity(defs.len());
    for d in defs {
        key_by_id.insert(d.id.as_str(), d.key.as_str());
    }
    let mut out = Map::new();
    for pv in values {
        let key = key_by_id
            .get(pv.property_id.as_str())
            .copied()
            .unwrap_or(pv.property_id.as_str());
        let parsed = serde_json::from_str::<Value>(&pv.value_json)
            .unwrap_or_else(|_| Value::String(pv.value_json.clone()));
        out.insert(key.to_string(), parsed);
    }
    out
}

pub fn get_space_schema(
    conn: &Connection,
    access: Option<&AccessContext>,
    space_id: &str,
) -> OpResult<Value> {
    let space_id = require_accessible_space(conn, access, space_id, false)?;
    let prop_defs = load_space_property_defs(conn, &space_id)?;
    let mut prop_key_by_id =
        std::collections::HashMap::<String, String>::with_capacity(prop_defs.len());
    for p in &prop_defs {
        prop_key_by_id.insert(p.id.clone(), p.key.clone());
    }

    let mut stmt = conn
        .prepare(
            "SELECT id, key, name, icon, layout, default_properties_json
             FROM object_types
             WHERE space_id = ?1
             ORDER BY rowid ASC",
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let mut used_by_prop_id = std::collections::HashMap::<String, Vec<String>>::new();
    let object_types = stmt
        .query_map([&space_id], |r| {
            let type_key: String = r.get(1)?;
            let default_raw: String = r.get(5)?;
            let default_ids: Vec<String> = serde_json::from_str(&default_raw).unwrap_or_default();
            let default_keys: Vec<String> = default_ids
                .iter()
                .filter_map(|id| prop_key_by_id.get(id).cloned())
                .collect();
            Ok((
                type_key.clone(),
                default_ids.clone(),
                json!({
                    "id": r.get::<_, String>(0)?,
                    "key": type_key,
                    "name": r.get::<_, String>(2)?,
                    "icon": r.get::<_, String>(3)?,
                    "layout": r.get::<_, String>(4)?,
                    "default_property_ids": default_ids,
                    "default_property_keys": default_keys,
                }),
            ))
        })
        .map_err(|e| AgentOpError::internal(e.to_string()))?
        .collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| AgentOpError::internal(e.to_string()))?;

    let mut object_types_val = Vec::with_capacity(object_types.len());
    for (type_key, default_ids, val) in object_types {
        for pid in default_ids {
            used_by_prop_id
                .entry(pid)
                .or_default()
                .push(type_key.clone());
        }
        object_types_val.push(val);
    }

    let properties_val: Vec<Value> = prop_defs
        .iter()
        .map(|p| {
            let options = parse_string_options(&p.options_json);
            let used_by = used_by_prop_id.get(&p.id).cloned().unwrap_or_default();
            json!({
                "id": p.id,
                "key": p.key,
                "name": p.name,
                "data_type": p.data_type,
                "options": options,
                "used_by_type_keys": used_by,
            })
        })
        .collect();

    Ok(json!({
        "space_id": space_id,
        "object_types": object_types_val,
        "properties": properties_val,
    }))
}

fn resolve_document_type_id(
    conn: &Connection,
    space_id: &str,
    type_key: Option<&str>,
) -> OpResult<String> {
    if let Some(raw_key) = type_key.map(str::trim).filter(|s| !s.is_empty()) {
        let row: Option<(String, String)> = conn
            .query_row(
                "SELECT id, layout FROM object_types WHERE space_id = ?1 AND key = ?2 LIMIT 1",
                rusqlite::params![space_id, raw_key],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .ok();
        let Some((id, layout)) = row else {
            return Err(AgentOpError::bad_request(
                "unknown_type",
                format!(
                    "object type '{}' not found in space '{}'",
                    raw_key, space_id
                ),
            )
            .with_hint("call get_space_schema to inspect available object_types and keys"));
        };
        if layout == "board" {
            return Err(AgentOpError::bad_request(
                "invalid_type",
                format!(
                    "object type '{}' has layout 'board' and cannot be used with create_document",
                    raw_key
                ),
            )
            .with_hint("use create_board / POST /v1/spaces/:id/boards for board objects"));
        }
        return Ok(id);
    }

    conn.query_row(
        "SELECT id FROM object_types WHERE space_id = ?1 AND layout != 'board' ORDER BY CASE WHEN key='page' THEN 0 ELSE 1 END LIMIT 1",
        [space_id],
        |r| r.get(0),
    )
    .map_err(|_| {
        AgentOpError::bad_request("missing_document_type", "no document type found in space")
            .with_hint("create a non-board object type in this space first")
    })
}

fn select_option_error_hint(
    defs: &[PropertyDef],
    target: &PropertyDef,
    options: &[String],
) -> String {
    let mut hint = format!("valid options: {}", options.join(", "));
    let siblings: Vec<&str> = defs
        .iter()
        .filter(|d| d.id != target.id && d.name.eq_ignore_ascii_case(&target.name))
        .map(|d| d.key.as_str())
        .collect();
    if !siblings.is_empty() {
        hint.push_str(&format!(
            "; note: other property key(s) named '{}' exist: {}",
            target.name,
            siblings.join(", ")
        ));
    }
    hint
}

fn validate_and_prepare_properties(
    conn: &Connection,
    space_id: &str,
    props: &Map<String, Value>,
) -> OpResult<Vec<PreparedPropertyOp>> {
    if props.is_empty() {
        return Ok(Vec::new());
    }
    let defs = load_space_property_defs(conn, space_id)?;
    let available_keys: Vec<&str> = defs.iter().map(|d| d.key.as_str()).collect();
    let mut prepared = Vec::with_capacity(props.len());

    for (raw_key, value) in props {
        let lookup = raw_key.trim();
        let def = defs
            .iter()
            .find(|d| d.key == lookup || d.id.eq_ignore_ascii_case(lookup))
            .ok_or_else(|| {
                let hint = if available_keys.is_empty() {
                    "this space has no property definitions yet".to_string()
                } else {
                    format!("available property keys: {}", available_keys.join(", "))
                };
                AgentOpError::bad_request(
                    "unknown_property",
                    format!("property '{}' not found in space '{}'", lookup, space_id),
                )
                .with_hint(hint)
            })?;

        if value.is_null() {
            prepared.push(PreparedPropertyOp {
                property_id: def.id.clone(),
                value_json: None,
            });
            continue;
        }

        let normalized = match def.data_type.as_str() {
            "text" | "date" | "url" => {
                if !value.is_string() {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!(
                            "property '{}' ({}) expects a string value",
                            def.key, def.data_type
                        ),
                    ));
                }
                value.clone()
            }
            "number" => {
                if !value.is_number() {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!("property '{}' (number) expects a JSON number", def.key),
                    ));
                }
                value.clone()
            }
            "checkbox" => {
                if !value.is_boolean() {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!("property '{}' (checkbox) expects a boolean", def.key),
                    ));
                }
                value.clone()
            }
            "select" => {
                let Some(choice) = value.as_str() else {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!("property '{}' (select) expects a string option", def.key),
                    ));
                };
                let options = parse_string_options(&def.options_json);
                if !options.is_empty() && !options.iter().any(|o| o == choice) {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!(
                            "invalid option '{}' for select property '{}'",
                            choice, def.key
                        ),
                    )
                    .with_hint(select_option_error_hint(&defs, def, &options)));
                }
                value.clone()
            }
            "multi_select" => {
                let Some(arr) = value.as_array() else {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!(
                            "property '{}' (multi_select) expects an array of strings",
                            def.key
                        ),
                    ));
                };
                let options = parse_string_options(&def.options_json);
                let mut out_arr = Vec::with_capacity(arr.len());
                for item in arr {
                    let Some(choice) = item.as_str() else {
                        return Err(AgentOpError::bad_request(
                            "invalid_property_value",
                            format!(
                                "property '{}' (multi_select) elements must be strings",
                                def.key
                            ),
                        ));
                    };
                    if !options.is_empty() && !options.iter().any(|o| o == choice) {
                        return Err(AgentOpError::bad_request(
                            "invalid_property_value",
                            format!(
                                "invalid option '{}' for multi_select property '{}'",
                                choice, def.key
                            ),
                        )
                        .with_hint(select_option_error_hint(&defs, def, &options)));
                    }
                    out_arr.push(Value::String(choice.to_string()));
                }
                Value::Array(out_arr)
            }
            "relation" => {
                let raw_ids: Vec<&str> = if let Some(single) = value.as_str() {
                    if single.trim().is_empty() {
                        Vec::new()
                    } else {
                        vec![single]
                    }
                } else if let Some(arr) = value.as_array() {
                    let mut ids = Vec::with_capacity(arr.len());
                    for item in arr {
                        let Some(s) = item.as_str() else {
                            return Err(AgentOpError::bad_request(
                                "invalid_property_value",
                                format!(
                                    "property '{}' (relation) expects object UUID string(s)",
                                    def.key
                                ),
                            ));
                        };
                        ids.push(s);
                    }
                    ids
                } else {
                    return Err(AgentOpError::bad_request(
                        "invalid_property_value",
                        format!(
                            "property '{}' (relation) expects a string UUID or array of UUIDs",
                            def.key
                        ),
                    ));
                };

                let mut canonical_ids = Vec::with_capacity(raw_ids.len());
                for raw_id in raw_ids {
                    let cid = normalize_uuid(raw_id, "relation target")?;
                    let target_meta = lookup_object_meta(conn, &cid)?;
                    if target_meta.space_id != space_id {
                        return Err(AgentOpError::bad_request(
                            "invalid_property_value",
                            format!("relation target '{}' belongs to a different space", cid),
                        ));
                    }
                    if !canonical_ids.contains(&cid) {
                        canonical_ids.push(cid);
                    }
                }
                json!(canonical_ids)
            }
            _ => value.clone(),
        };

        let value_json = serde_json::to_string(&normalized)
            .map_err(|e| AgentOpError::internal(e.to_string()))?;
        prepared.push(PreparedPropertyOp {
            property_id: def.id.clone(),
            value_json: Some(value_json),
        });
    }

    Ok(prepared)
}

fn apply_prepared_properties(
    conn: &Connection,
    object_id: &str,
    ops: &[PreparedPropertyOp],
) -> OpResult<()> {
    for op in ops {
        match op.value_json {
            Some(ref value_json) => {
                set_property_value(
                    conn,
                    SetPropertyValueInput {
                        object_id: object_id.to_string(),
                        property_id: op.property_id.clone(),
                        value_json: value_json.clone(),
                    },
                )
                .map_err(|e| AgentOpError::internal(e.to_string()))?;
            }
            None => {
                delete_property_value(conn, object_id, &op.property_id)
                    .map_err(|e| AgentOpError::internal(e.to_string()))?;
            }
        }
    }
    Ok(())
}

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

struct SpaceObjectFilter<'a> {
    kind: Option<&'a str>,
    folder_path: Option<&'a str>,
    type_key: Option<&'a str>,
    type_id: Option<&'a str>,
}

fn query_space_objects(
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

#[derive(Debug, Clone, Copy, Default)]
pub struct DocumentPayloadOptions {
    pub full: bool,
    pub include_blocks: bool,
    pub include_property_values: bool,
    pub include_backlinks: bool,
}

impl DocumentPayloadOptions {
    pub fn full() -> Self {
        Self {
            full: true,
            include_blocks: true,
            include_property_values: true,
            include_backlinks: true,
        }
    }
}

pub fn get_document_payload(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<Value> {
    get_document_payload_with_options(conn, access, object_id, DocumentPayloadOptions::full())
}

pub fn get_document_payload_with_options(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
    opts: DocumentPayloadOptions,
) -> OpResult<Value> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_read(access, &meta.space_id)?;
    let detail =
        get_object_detail(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let markdown = export_object_markdown(conn, &meta.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let prop_defs = load_space_property_defs(conn, &meta.space_id)?;
    let properties = build_properties_map(&prop_defs, &detail.property_values);
    let file_path =
        resolve_object_file_path(conn, &meta.space_id, detail.object.file_rel_path.as_deref());
    let mut object_val =
        serde_json::to_value(&detail.object).map_err(|e| AgentOpError::internal(e.to_string()))?;
    if let Value::Object(ref mut map) = object_val {
        map.insert("type_key".to_string(), json!(meta.type_key));
        map.insert("type_name".to_string(), json!(meta.type_name));
        map.insert("layout".to_string(), json!(meta.layout));
        map.insert("file_path".to_string(), json!(file_path));
    }

    let mut payload = json!({
        "object": object_val,
        "markdown": markdown,
        "properties": Value::Object(properties),
        "file_hash": detail.file_hash,
    });

    if let Value::Object(ref mut map) = payload {
        if opts.full {
            let (frontmatter_raw, body_after) = split_frontmatter_verbatim(&markdown);
            let body_markdown = body_after
                .strip_prefix("\r\n")
                .or_else(|| body_after.strip_prefix('\n'))
                .unwrap_or(&body_after)
                .to_string();
            let has_frontmatter = detail.has_frontmatter || !frontmatter_raw.is_empty();
            map.insert("body_markdown".to_string(), json!(body_markdown));
            map.insert("frontmatter_raw".to_string(), json!(frontmatter_raw));
            map.insert("has_frontmatter".to_string(), json!(has_frontmatter));
            map.insert("file_mtime_ms".to_string(), json!(detail.file_mtime_ms));
        }
        if opts.full || opts.include_blocks {
            map.insert("blocks".to_string(), json!(detail.blocks));
        }
        if opts.full || opts.include_property_values {
            map.insert("property_values".to_string(), json!(detail.property_values));
        }
        if opts.full || opts.include_backlinks {
            let backlinks = get_object_backlinks(conn, &meta.id)
                .map_err(|e| AgentOpError::internal(e.to_string()))?;
            map.insert("backlinks".to_string(), json!(backlinks));
        }
    }
    Ok(payload)
}

pub fn get_document_raw_markdown(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<(ObjectLookup, String, Option<String>, Option<String>)> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_read(access, &meta.space_id)?;
    let detail =
        get_object_detail(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let markdown = export_object_markdown(conn, &meta.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let file_path =
        resolve_object_file_path(conn, &meta.space_id, detail.object.file_rel_path.as_deref());
    Ok((meta, markdown, detail.file_hash, file_path))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDocParams {
    pub space_id: String,
    pub title: String,
    pub folder_path: Option<String>,
    pub markdown: Option<String>,
    #[serde(default)]
    pub type_key: Option<String>,
    #[serde(default)]
    pub properties: Option<Map<String, Value>>,
}

pub fn create_document_op(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: CreateDocParams,
) -> OpResult<ObjectSummary> {
    let space_id = params.space_id.clone();
    let result = create_document_op_inner(conn, access, params);
    let object_id = result.as_ref().ok().map(|o| o.id.clone());
    log_op(
        conn,
        access,
        "doc.create",
        Some(&space_id),
        object_id.as_deref(),
        &result,
    );
    result
}

fn create_document_op_inner(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: CreateDocParams,
) -> OpResult<ObjectSummary> {
    let title = params.title.trim();
    if title.is_empty() {
        return Err(AgentOpError::bad_request("missing_title", "missing title"));
    }
    let space_id = require_accessible_space(conn, access, &params.space_id, true)?;

    // Validate type_key and properties BEFORE creating the object so errors leave no orphans.
    let target_type_id = resolve_document_type_id(conn, &space_id, params.type_key.as_deref())?;
    let prepared_props = match params.properties.as_ref() {
        Some(map) => validate_and_prepare_properties(conn, &space_id, map)?,
        None => Vec::new(),
    };

    let created = create_object(
        conn,
        CreateObjectInput {
            space_id,
            type_id: target_type_id,
            title: Some(title.to_string()),
            icon: None,
            folder_path: params.folder_path,
        },
    )
    .map_err(|e| AgentOpError::internal(e.to_string()))?;

    apply_prepared_properties(conn, &created.object.id, &prepared_props)?;

    if let Some(md) = params.markdown.as_deref() {
        save_object_blocks(
            conn,
            SaveBlocksInput {
                object_id: created.object.id.clone(),
                blocks: parse_markdown_to_blocks(md),
                expected_hash: None,
                force_overwrite: Some(true),
            },
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    }

    let refreshed = get_object_detail(conn, &created.object.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(refreshed.object)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBoardParams {
    pub space_id: String,
    pub title: String,
    pub folder_path: Option<String>,
}

pub fn create_board_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    params: CreateBoardParams,
) -> OpResult<ObjectSummary> {
    let space_id = params.space_id.clone();
    let result = create_board_op_inner(conn, access, params);
    let object_id = result.as_ref().ok().map(|o| o.id.clone());
    log_op(
        conn,
        access,
        "board.create",
        Some(&space_id),
        object_id.as_deref(),
        &result,
    );
    result
}

fn create_board_op_inner(
    conn: &Connection,
    access: Option<&AccessContext>,
    params: CreateBoardParams,
) -> OpResult<ObjectSummary> {
    let title = params.title.trim();
    if title.is_empty() {
        return Err(AgentOpError::bad_request("missing_title", "missing title"));
    }
    let space_id = require_accessible_space(conn, access, &params.space_id, true)?;

    let board_type_id: String = conn
        .query_row(
            "SELECT id FROM object_types WHERE space_id = ?1 AND layout = 'board' ORDER BY CASE WHEN key='board' THEN 0 ELSE 1 END LIMIT 1",
            [&space_id],
            |r| r.get(0),
        )
        .map_err(|_| {
            AgentOpError::bad_request("missing_board_type", "no board type found in space")
                .with_hint("create a board object type in this space first")
        })?;

    let created = create_object(
        conn,
        CreateObjectInput {
            space_id,
            type_id: board_type_id,
            title: Some(title.to_string()),
            icon: None,
            folder_path: params.folder_path,
        },
    )
    .map_err(|e| AgentOpError::internal(e.to_string()))?;

    let refreshed = get_object_detail(conn, &created.object.id)
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    Ok(refreshed.object)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TextEdit {
    pub old_text: String,
    pub new_text: String,
    #[serde(default)]
    pub replace_all: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateDocParams {
    pub object_id: String,
    pub title: Option<String>,
    pub markdown: Option<String>,
    #[serde(default)]
    pub edits: Option<Vec<TextEdit>>,
    #[serde(default)]
    pub append_markdown: Option<String>,
    pub folder_path: Option<String>,
    pub expected_hash: Option<String>,
    #[serde(default)]
    pub type_key: Option<String>,
    #[serde(default)]
    pub properties: Option<Map<String, Value>>,
}

fn apply_text_edits(markdown: &str, edits: &[TextEdit]) -> OpResult<String> {
    let mut content = markdown.to_string();
    for (idx, edit) in edits.iter().enumerate() {
        if edit.old_text.is_empty() {
            return Err(AgentOpError::bad_request(
                "invalid_edit",
                format!("edit[{}].old_text must not be empty", idx),
            ));
        }
        let matches = content.matches(&edit.old_text).count();
        if matches == 0 {
            return Err(AgentOpError::conflict(
                "edit_not_found",
                format!("edit[{}].old_text was not found in document", idx),
            )
            .with_hint("read the current document and ensure old_text matches verbatim"));
        }
        if matches > 1 && !edit.replace_all {
            return Err(AgentOpError::conflict(
                "edit_ambiguous",
                format!(
                    "edit[{}].old_text matched {} times; provide more context or set replace_all: true",
                    idx, matches
                ),
            ));
        }
        if edit.replace_all {
            content = content.replace(&edit.old_text, &edit.new_text);
        } else {
            content = content.replacen(&edit.old_text, &edit.new_text, 1);
        }
    }
    Ok(content)
}

pub fn update_document_op(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: UpdateDocParams,
) -> OpResult<(ObjectSummary, ObjectLookup)> {
    let object_id = params.object_id.clone();
    let space_hint = lookup_object_meta(conn, &object_id)
        .ok()
        .map(|meta| meta.space_id);
    let result = update_document_op_inner(conn, access, params);
    let space_id = result
        .as_ref()
        .ok()
        .map(|(_, meta)| meta.space_id.clone())
        .or(space_hint);
    log_op(
        conn,
        access,
        "doc.update",
        space_id.as_deref(),
        Some(&object_id),
        &result,
    );
    result
}

fn update_document_op_inner(
    conn: &mut Connection,
    access: Option<&AccessContext>,
    params: UpdateDocParams,
) -> OpResult<(ObjectSummary, ObjectLookup)> {
    let meta = lookup_object_meta(conn, &params.object_id)?;
    require_write(access, &meta.space_id)?;
    let object_id = meta.id.clone();

    // Check optimistic concurrency BEFORE modifying title/folder_path/type/properties too.
    if let Some(ref expected) = params.expected_hash {
        let current = get_object_detail(conn, &object_id)
            .map_err(|e| AgentOpError::internal(e.to_string()))?;
        if let Some(ref cur_hash) = current.file_hash {
            if cur_hash != expected {
                return Err(AgentOpError::conflict(
                    "hash_conflict",
                    format!(
                        "document '{}' has changed on disk (expected hash {}, current hash {})",
                        object_id, expected, cur_hash
                    ),
                ));
            }
        }
    }

    // Validate type_key and properties BEFORE applying any mutations (all-or-nothing).
    let next_type_id = match params.type_key.as_deref() {
        Some(raw) if !raw.trim().is_empty() => {
            if meta.layout == "board" {
                return Err(AgentOpError::bad_request(
                    "invalid_type",
                    "cannot change a board object into a document type",
                ));
            }
            Some(resolve_document_type_id(conn, &meta.space_id, Some(raw))?)
        }
        _ => None,
    };
    let prepared_props = match params.properties.as_ref() {
        Some(map) => validate_and_prepare_properties(conn, &meta.space_id, map)?,
        None => Vec::new(),
    };

    // Reject combining full markdown replacement with partial edits/append.
    let has_partial = params.edits.as_ref().is_some_and(|e| !e.is_empty())
        || params.append_markdown.is_some();
    if params.markdown.is_some() && has_partial {
        return Err(AgentOpError::bad_request(
            "conflicting_edit_fields",
            "cannot combine 'markdown' with 'edits' or 'append_markdown'",
        )
        .with_hint("send either 'markdown' (full replace), 'edits' (targeted patch), or 'append_markdown'"));
    }

    // Resolve target markdown BEFORE mutating metadata so patch errors remain all-or-nothing.
    let next_markdown: Option<String> = if let Some(md) = params.markdown.clone() {
        Some(md)
    } else if has_partial {
        let current_md = export_object_markdown(conn, &object_id)
            .map_err(|e| AgentOpError::internal(e.to_string()))?;
        let (_, body_after) = split_frontmatter_verbatim(&current_md);
        let mut working = body_after
            .strip_prefix("\r\n")
            .or_else(|| body_after.strip_prefix('\n'))
            .unwrap_or(&body_after)
            .to_string();
        if let Some(ref edits) = params.edits {
            working = apply_text_edits(&working, edits)?;
        }
        if let Some(ref append) = params.append_markdown {
            if !working.is_empty() && !working.ends_with('\n') && !append.starts_with('\n') {
                working.push('\n');
            }
            working.push_str(append);
        }
        Some(working)
    } else {
        None
    };

    if params.title.is_some() || params.folder_path.is_some() || next_type_id.is_some() {
        update_object(
            conn,
            UpdateObjectInput {
                id: object_id.clone(),
                title: params.title,
                icon: None,
                type_id: next_type_id,
                folder_path: params.folder_path,
            },
        )
        .map_err(|e| AgentOpError::internal(e.to_string()))?;
    }

    apply_prepared_properties(conn, &object_id, &prepared_props)?;

    if let Some(md) = next_markdown.as_deref() {
        let use_force = params.expected_hash.is_none();
        save_object_blocks(
            conn,
            SaveBlocksInput {
                object_id: object_id.clone(),
                blocks: parse_markdown_to_blocks(md),
                expected_hash: params.expected_hash,
                force_overwrite: Some(use_force),
            },
        )
        .map_err(|e| {
            let msg = e.to_string();
            if msg.to_ascii_lowercase().contains("conflict") {
                AgentOpError::conflict("hash_conflict", msg)
            } else {
                AgentOpError::internal(msg)
            }
        })?;
    }

    let refreshed =
        get_object_detail(conn, &object_id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let refreshed_meta = lookup_object_meta(conn, &object_id)?;
    Ok((refreshed.object, refreshed_meta))
}

pub fn delete_object_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<ObjectLookup> {
    let space_hint = lookup_object_meta(conn, object_id)
        .ok()
        .map(|meta| meta.space_id);
    let result = delete_object_op_inner(conn, access, object_id);
    let space_id = result
        .as_ref()
        .ok()
        .map(|meta| meta.space_id.clone())
        .or(space_hint);
    log_op(
        conn,
        access,
        "object.delete",
        space_id.as_deref(),
        Some(object_id),
        &result,
    );
    result
}

fn delete_object_op_inner(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<ObjectLookup> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_write(access, &meta.space_id)?;
    delete_object(conn, &meta.id).map_err(|e| {
        let msg = e.to_string();
        if msg.contains("failed to move file to Recycle Bin") {
            eprintln!("[agent_ops] recycle bin error: {}", msg);
            AgentOpError::conflict(
                "recycle_bin_unavailable",
                "could not move linked file to Recycle Bin",
            )
            .with_hint(
                "delete this linked object from the desktop UI or check OS Recycle Bin access",
            )
        } else {
            AgentOpError::internal(msg)
        }
    })?;
    Ok(meta)
}

pub fn inspect_board_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
) -> OpResult<(ObjectLookup, Value)> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_read(access, &meta.space_id)?;
    if meta.layout != "board" {
        return Err(AgentOpError::bad_request(
            "not_a_board",
            format!(
                "object '{}' is not a board (layout: {})",
                meta.id, meta.layout
            ),
        )
        .with_hint("use GET /v1/objects/:id to read document objects"));
    }
    let board = get_board(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let summary = inspect_board_summary(&board.doc_json, &meta.title, board.schema_version)
        .map_err(AgentOpError::internal)?;
    let payload = json!({
        "id": meta.id,
        "object_id": meta.id,
        "layout": meta.layout,
        "title": meta.title,
        "summary": summary,
    });
    Ok((meta, payload))
}

pub fn mutate_board_op(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
    ops: &[BoardMutationOp],
) -> OpResult<(ObjectLookup, Value)> {
    let space_hint = lookup_object_meta(conn, object_id)
        .ok()
        .map(|meta| meta.space_id);
    let result = mutate_board_op_inner(conn, access, object_id, ops);
    let space_id = result
        .as_ref()
        .ok()
        .map(|(meta, _)| meta.space_id.clone())
        .or(space_hint);
    log_op(
        conn,
        access,
        "board.mutate",
        space_id.as_deref(),
        Some(object_id),
        &result,
    );
    result
}

fn mutate_board_op_inner(
    conn: &Connection,
    access: Option<&AccessContext>,
    object_id: &str,
    ops: &[BoardMutationOp],
) -> OpResult<(ObjectLookup, Value)> {
    let meta = lookup_object_meta(conn, object_id)?;
    require_write(access, &meta.space_id)?;
    if meta.layout != "board" {
        return Err(AgentOpError::bad_request(
            "not_a_board",
            format!(
                "object '{}' is not a board (layout: {})",
                meta.id, meta.layout
            ),
        )
        .with_hint("use PATCH /v1/objects/:id for document objects"));
    }
    let current = get_board(conn, &meta.id).map_err(|e| AgentOpError::internal(e.to_string()))?;
    let (next_doc, touched) =
        apply_board_ops(&current.doc_json, &meta.title, current.schema_version, ops)
            .map_err(|e| AgentOpError::bad_request("invalid_ops", e))?;
    let saved = save_board(
        conn,
        SaveBoardInput {
            object_id: meta.id.clone(),
            doc_json: next_doc,
            schema_version: Some(current.schema_version),
        },
    )
    .map_err(|e| AgentOpError::internal(e.to_string()))?;
    let payload = json!({
        "id": meta.id,
        "object_id": meta.id,
        "updated_at": saved.updated_at,
        "element_ids": touched,
    });
    Ok((meta, payload))
}
