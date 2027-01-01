use super::*;
use rusqlite::{params, Connection, Result};
use uuid::Uuid;

pub(super) fn get_space_source(
    conn: &Connection,
    space_id: &str,
) -> Result<(String, Option<String>)> {
    conn.query_row(
        "SELECT source_kind, root_path FROM spaces WHERE id = ?1",
        [space_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

pub fn get_linked_space_root(conn: &Connection, space_id: &str) -> Result<Option<String>> {
    let (kind, root) = get_space_source(conn, space_id)?;
    if kind == "folder" {
        Ok(root)
    } else {
        Ok(None)
    }
}

pub(super) fn fetch_space_by_id(conn: &Connection, space_id: &str) -> Result<Space> {
    conn.query_row(
        "SELECT id, name, icon, source_kind, root_path, repo_root, created_at, updated_at FROM spaces WHERE id = ?1",
        [space_id],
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
}

pub fn load_workspace_snapshot(conn: &Connection) -> Result<WorkspaceSnapshot> {
    load_workspace_snapshot_for_space(conn, None)
}

pub fn load_workspace_snapshot_for_space(
    conn: &Connection,
    requested_space_id: Option<&str>,
) -> Result<WorkspaceSnapshot> {
    let mut space_stmt = conn.prepare(
        "SELECT id, name, icon, source_kind, root_path, repo_root, created_at, updated_at FROM spaces ORDER BY created_at ASC, rowid ASC",
    )?;
    let spaces = space_stmt
        .query_map([], |row| {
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
        })?
        .collect::<Result<Vec<_>>>()?;

    let active_space_id = requested_space_id
        .and_then(|req| spaces.iter().find(|s| s.id == req).map(|s| s.id.clone()))
        .or_else(|| spaces.first().map(|s| s.id.clone()))
        .unwrap_or_default();

    let mut type_stmt = conn.prepare(
        "SELECT id, space_id, key, name, icon, default_properties_json, layout
         FROM object_types
         WHERE space_id = ?1
         ORDER BY rowid ASC",
    )?;
    let object_types = type_stmt
        .query_map([&active_space_id], |row| {
            Ok(ObjectType {
                id: row.get(0)?,
                space_id: row.get(1)?,
                key: row.get(2)?,
                name: row.get(3)?,
                icon: row.get(4)?,
                default_properties_json: row.get(5)?,
                layout: row.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut prop_stmt = conn.prepare(
        "SELECT id, space_id, key, name, data_type, options_json
         FROM property_defs
         WHERE space_id = ?1
         ORDER BY rowid ASC",
    )?;
    let property_defs = prop_stmt
        .query_map([&active_space_id], |row| {
            Ok(PropertyDef {
                id: row.get(0)?,
                space_id: row.get(1)?,
                key: row.get(2)?,
                name: row.get(3)?,
                data_type: row.get(4)?,
                options_json: row.get(5)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut obj_stmt = conn.prepare(
        "SELECT id, space_id, type_id, title, icon, folder_path, file_rel_path, is_archived, created_at, updated_at
         FROM objects
         WHERE space_id = ?1 AND is_archived = 0
         ORDER BY updated_at DESC, rowid DESC",
    )?;
    let objects = obj_stmt
        .query_map([&active_space_id], |row| {
            Ok(ObjectSummary {
                id: row.get(0)?,
                space_id: row.get(1)?,
                type_id: row.get(2)?,
                title: row.get(3)?,
                icon: row.get(4)?,
                folder_path: row.get(5)?,
                file_rel_path: row.get(6)?,
                is_archived: row.get::<_, i64>(7)? != 0,
                created_at: row.get(8)?,
                updated_at: row.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut folder_stmt =
        conn.prepare("SELECT path FROM folders WHERE space_id = ?1 ORDER BY lower(path) ASC")?;
    let mut folder_set = std::collections::BTreeMap::<String, String>::new();
    for path_res in folder_stmt.query_map([&active_space_id], |row| row.get::<_, String>(0))? {
        let normalized = normalize_folder_path(&path_res?);
        for anc in collect_ancestor_paths(&normalized) {
            folder_set.entry(anc.to_ascii_lowercase()).or_insert(anc);
        }
    }
    for obj in &objects {
        let normalized = normalize_folder_path(&obj.folder_path);
        for anc in collect_ancestor_paths(&normalized) {
            folder_set.entry(anc.to_ascii_lowercase()).or_insert(anc);
        }
    }
    let folders: Vec<String> = folder_set.into_values().collect();

    Ok(WorkspaceSnapshot {
        spaces,
        active_space_id,
        object_types,
        property_defs,
        objects,
        folders,
    })
}

pub fn create_space(conn: &mut Connection, input: CreateSpaceInput) -> Result<Space> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(invalid_input("space name cannot be empty"));
    }
    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("")
        .to_string();
    let now = now_epoch_secs();
    let id = Uuid::new_v4().to_string();

    let tx = conn.transaction()?;
    tx.execute(
        "INSERT INTO spaces (id, name, icon, source_kind, root_path, repo_root, created_at, updated_at) VALUES (?1, ?2, ?3, 'db', NULL, NULL, ?4, ?5)",
        params![id, name, icon, now, now],
    )?;

    seed_space_defaults(&tx, &id)?;
    tx.commit()?;

    Ok(Space {
        id,
        name,
        icon,
        source_kind: "db".to_string(),
        root_path: None,
        repo_root: None,
        created_at: now,
        updated_at: now,
    })
}

pub fn update_space(conn: &Connection, input: UpdateSpaceInput) -> Result<Space> {
    let existing = fetch_space_by_id(conn, &input.id)?;

    let name = input
        .name
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.name);
    if name.is_empty() {
        return Err(invalid_input("space name cannot be empty"));
    }
    let icon = input
        .icon
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(existing.icon);
    let now = now_epoch_secs();

    conn.execute(
        "UPDATE spaces SET name = ?1, icon = ?2, updated_at = ?3 WHERE id = ?4",
        params![name, icon, now, existing.id],
    )?;

    Ok(Space {
        id: existing.id,
        name,
        icon,
        source_kind: existing.source_kind,
        root_path: existing.root_path,
        repo_root: existing.repo_root,
        created_at: existing.created_at,
        updated_at: now,
    })
}

pub fn delete_space(conn: &Connection, space_id: &str) -> Result<()> {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM spaces", [], |row| row.get(0))?;
    if count <= 1 {
        return Err(invalid_input("cannot delete the last space"));
    }

    // Virtual table objects_fts does not enforce foreign keys, so clean it up first.
    conn.execute(
        "DELETE FROM objects_fts WHERE object_id IN (SELECT id FROM objects WHERE space_id = ?1)",
        [space_id],
    )?;

    let changed = conn.execute("DELETE FROM spaces WHERE id = ?1", [space_id])?;
    if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

pub fn get_setting(conn: &Connection, key: &str) -> Result<Option<String>> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err(invalid_input("setting key cannot be empty"));
    }
    let result = conn.query_row(
        "SELECT value_json FROM settings WHERE key = ?1",
        [trimmed],
        |row| row.get::<_, String>(0),
    );
    match result {
        Ok(val) => Ok(Some(val)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(err),
    }
}

pub fn set_setting(conn: &Connection, key: &str, value_json: &str) -> Result<()> {
    let trimmed = key.trim();
    if trimmed.is_empty() {
        return Err(invalid_input("setting key cannot be empty"));
    }
    serde_json::from_str::<serde_json::Value>(value_json)
        .map_err(|err| invalid_input(format!("invalid value_json: {}", err)))?;
    let now = now_epoch_secs();
    conn.execute(
        "INSERT INTO settings (key, value_json, updated_at)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(key)
         DO UPDATE SET value_json = excluded.value_json, updated_at = excluded.updated_at",
        params![trimmed, value_json, now],
    )?;
    Ok(())
}
