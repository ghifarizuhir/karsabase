use karsabase_lib::agent_ops::list_accessible_spaces;
use karsabase_lib::auth::{verify_api_key, AccessContext};
use karsabase_lib::db::{ObjectSummary, Space};
use rusqlite::Connection;

pub(crate) fn resolve_access(
    conn: &Connection,
    api_key: Option<&str>,
) -> Result<Option<AccessContext>, String> {
    match api_key {
        Some(k) => verify_api_key(conn, k).map(Some),
        None => Ok(None),
    }
}

pub(crate) fn allowed_spaces(
    conn: &Connection,
    access: &Option<AccessContext>,
) -> Result<Vec<Space>, String> {
    list_accessible_spaces(conn, access.as_ref()).map_err(Into::into)
}

pub(crate) fn resolve_space_id(
    conn: &Connection,
    access: &Option<AccessContext>,
    selector: Option<&str>,
) -> Result<Space, String> {
    let spaces = allowed_spaces(conn, access)?;
    if spaces.is_empty() {
        return Err("no accessible spaces found".to_string());
    }
    if let Some(sel) = selector {
        let lower = sel.to_ascii_lowercase();
        let found = spaces
            .into_iter()
            .find(|s| s.id == sel || s.name.to_ascii_lowercase() == lower);
        return found.ok_or_else(|| format!("space '{}' not found or not permitted", sel));
    }
    Ok(spaces[0].clone())
}

pub(crate) fn resolve_object(
    conn: &Connection,
    access: &Option<AccessContext>,
    space_selector: Option<&str>,
    target: &str,
) -> Result<ObjectSummary, String> {
    let spaces = allowed_spaces(conn, access)?;
    let filter_space = match space_selector {
        Some(sel) => Some(resolve_space_id(conn, access, Some(sel))?.id),
        None => None,
    };

    for sp in &spaces {
        if let Some(ref only) = filter_space {
            if &sp.id != only {
                continue;
            }
        }
        let mut stmt = conn
            .prepare(
                "SELECT id, space_id, type_id, title, icon, folder_path, file_rel_path, is_archived, created_at, updated_at
                 FROM objects
                 WHERE space_id = ?1 AND (id = ?2 OR file_rel_path = ?2 OR lower(title) = lower(?2))
                 LIMIT 1",
            )
            .map_err(|e| e.to_string())?;
        let found: Option<ObjectSummary> = stmt
            .query_row(rusqlite::params![sp.id, target], |r| {
                Ok(ObjectSummary {
                    id: r.get(0)?,
                    space_id: r.get(1)?,
                    type_id: r.get(2)?,
                    title: r.get(3)?,
                    icon: r.get(4)?,
                    folder_path: r.get(5)?,
                    file_rel_path: r.get(6)?,
                    is_archived: r.get::<_, i64>(7)? != 0,
                    created_at: r.get(8)?,
                    updated_at: r.get(9)?,
                })
            })
            .ok();
        if let Some(obj) = found {
            return Ok(obj);
        }
    }
    Err(format!(
        "object '{}' not found in accessible spaces",
        target
    ))
}
