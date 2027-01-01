use super::error::{AgentOpError, AgentOpErrorKind, OpResult};
use crate::auth::AccessContext;
use crate::db::load_workspace_snapshot;
use crate::db::record_audit;
use crate::db::NewAuditLog;
use crate::db::Space;
use rusqlite::Connection;
use serde_json::json;
use uuid::Uuid;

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

pub fn lookup_space(conn: &Connection, space_id: &str) -> OpResult<Space> {
    let space_id = normalize_uuid(space_id, "space")?;
    conn.query_row(
        "SELECT id, name, icon, source_kind, root_path, repo_root, created_at, updated_at
         FROM spaces WHERE id = ?1",
        [&space_id],
        |row| {
            Ok(Space {
                id: row.get(0)?,
                name: row.get(1)?,
                icon: row.get(2)?,
                source_kind: row.get(3)?,
                root_path: row.get(4)?,
                repo_root: row.get(5)?,
                created_at: row.get(6)?,
                updated_at: row.get(7)?,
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

pub fn require_read(access: Option<&AccessContext>, space_id: &str) -> OpResult<()> {
    if let Some(ctx) = access {
        ctx.require_space_read(space_id)
            .map_err(AgentOpError::forbidden)?;
    }
    Ok(())
}

pub fn require_write(access: Option<&AccessContext>, space_id: &str) -> OpResult<()> {
    if let Some(ctx) = access {
        ctx.require_space_write(space_id)
            .map_err(AgentOpError::forbidden)?;
    }
    Ok(())
}

/// Canonicalizes the space ID, enforces key scope (403/400), then verifies the
/// space exists (404). Returns the canonical lowercase space ID.
pub fn require_accessible_space(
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

pub fn audit_actor(access: Option<&AccessContext>) -> (String, Option<String>, Option<String>) {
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
pub fn log_op<T>(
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
