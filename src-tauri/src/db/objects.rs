use super::*;
use rusqlite::{params, Connection, Result};
use std::path::Path;
use uuid::Uuid;

pub fn get_object_file_rel_path(conn: &Connection, object_id: &str) -> Option<String> {
    conn.query_row(
        "SELECT file_rel_path FROM objects WHERE id = ?1",
        [object_id],
        |r| r.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
}

fn fetch_object_summary(conn: &Connection, object_id: &str) -> Result<ObjectSummary> {
    conn.query_row(
        "SELECT id, space_id, type_id, title, icon, folder_path, file_rel_path, is_archived, created_at, updated_at
         FROM objects
         WHERE id = ?1",
        [object_id],
        |row| {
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
        },
    )
}

pub fn get_object_detail(conn: &Connection, object_id: &str) -> Result<ObjectDetail> {
    let (object, file_mtime_ms, file_hash, frontmatter_raw) = conn.query_row(
        "SELECT id, space_id, type_id, title, icon, folder_path, file_rel_path, file_mtime_ms, file_hash, frontmatter_raw, is_archived, created_at, updated_at
         FROM objects
         WHERE id = ?1",
        [object_id],
        |row| {
            Ok((
                ObjectSummary {
                    id: row.get(0)?,
                    space_id: row.get(1)?,
                    type_id: row.get(2)?,
                    title: row.get(3)?,
                    icon: row.get(4)?,
                    folder_path: row.get(5)?,
                    file_rel_path: row.get(6)?,
                    is_archived: row.get::<_, i64>(10)? != 0,
                    created_at: row.get(11)?,
                    updated_at: row.get(12)?,
                },
                row.get::<_, Option<i64>>(7)?,
                row.get::<_, Option<String>>(8)?,
                row.get::<_, String>(9)?,
            ))
        },
    )?;

    let mut pv_stmt = conn.prepare(
        "SELECT object_id, property_id, value_json
         FROM property_values
         WHERE object_id = ?1",
    )?;
    let property_values = pv_stmt
        .query_map([object_id], |row| {
            Ok(PropertyValue {
                object_id: row.get(0)?,
                property_id: row.get(1)?,
                value_json: row.get(2)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;

    let mut block_stmt = conn.prepare(
        "SELECT id, object_id, parent_block_id, position, block_type, content_json, props_json
         FROM blocks
         WHERE object_id = ?1
         ORDER BY position ASC, rowid ASC",
    )?;
    let blocks = block_stmt
        .query_map([object_id], |row| {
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

    Ok(ObjectDetail {
        object,
        property_values,
        blocks,
        file_mtime_ms,
        file_hash,
        has_frontmatter: !frontmatter_raw.is_empty(),
    })
}

pub fn create_object(conn: &Connection, input: CreateObjectInput) -> Result<ObjectDetail> {
    let (type_icon, type_layout): (String, String) = conn.query_row(
        "SELECT icon, layout FROM object_types WHERE id = ?1 AND space_id = ?2",
        params![input.type_id, input.space_id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let is_board = type_layout == "board";

    let now = now_epoch_secs();
    let object_id = Uuid::new_v4().to_string();
    let title = input.title.unwrap_or_default();
    let icon = input.icon.unwrap_or(type_icon);
    let folder_path = input
        .folder_path
        .as_deref()
        .map(normalize_folder_path)
        .unwrap_or_default();

    let (source_kind, root_path) = get_space_source(conn, &input.space_id)?;
    let (file_rel_path, file_mtime_ms, file_hash, initial_blocks_body): (
        Option<String>,
        Option<i64>,
        Option<String>,
        String,
    ) = if source_kind == "folder" {
        let root = root_path
            .as_deref()
            .ok_or_else(|| invalid_input("linked space is missing root_path"))?;
        let (target_dir, norm_dir) =
            crate::vault::create_jailed_dir_all(Path::new(root), &folder_path)
                .map_err(invalid_input)?;
        let base_title = if title.trim().is_empty() {
            if is_board {
                "Untitled Board"
            } else {
                "Untitled"
            }
        } else {
            title.trim()
        };
        let filename = if is_board {
            crate::vault::pick_unique_board_filename(&target_dir, base_title)
        } else {
            crate::vault::pick_unique_markdown_filename(&target_dir, base_title)
        };
        let rel = if norm_dir.is_empty() {
            filename.clone()
        } else {
            format!("{}/{}", norm_dir, filename)
        };
        let (_resolved_file, norm_rel) =
            crate::vault::resolve_jailed_vault_file(Path::new(root), &rel)
                .map_err(invalid_input)?;
        let initial_content = if is_board {
            let (canonical, _) = crate::vault::canonicalize_board_disk_json("", base_title, 1)
                .map_err(invalid_input)?;
            canonical
        } else if title.trim().is_empty() {
            String::new()
        } else {
            format!("# {}\n\n", title.trim())
        };
        let (mtime_ms, hash) =
            crate::vault::atomic_write_jailed(Path::new(root), &norm_rel, &initial_content)
                .map_err(invalid_input)?;
        (Some(norm_rel), Some(mtime_ms), Some(hash), initial_content)
    } else {
        (None, None, None, String::new())
    };

    let effective_title = if source_kind == "folder" && title.trim().is_empty() {
        file_rel_path
            .as_deref()
            .and_then(|r| r.rsplit('/').next())
            .map(|name| {
                if is_board {
                    crate::vault::strip_board_extension(name)
                } else {
                    crate::vault::strip_markdown_extension(name)
                }
            })
            .unwrap_or_else(|| "Untitled".to_string())
    } else {
        title
    };

    conn.execute(
        "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, file_rel_path, file_mtime_ms, file_hash, frontmatter_raw, is_archived, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, '', 0, ?10, ?11)",
        params![
            object_id,
            input.space_id,
            input.type_id,
            effective_title,
            icon,
            folder_path,
            file_rel_path,
            file_mtime_ms,
            file_hash,
            now,
            now
        ],
    )?;

    for anc in collect_ancestor_paths(&folder_path) {
        conn.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), input.space_id, anc, now],
        )?;
    }

    if is_board {
        let board_doc = if source_kind == "folder" && !initial_blocks_body.is_empty() {
            initial_blocks_body
        } else {
            String::new()
        };
        conn.execute(
            "INSERT INTO boards (object_id, doc_json, schema_version, updated_at, viewport_json)
             VALUES (?1, ?2, 1, ?3, '')",
            params![object_id, board_doc, now],
        )?;
    } else if source_kind == "folder" && !initial_blocks_body.is_empty() {
        let blocks = parse_markdown_to_blocks(&initial_blocks_body);
        for (pos, b) in blocks.into_iter().enumerate() {
            conn.execute(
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
    } else {
        conn.execute(
            "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
             VALUES (?1, ?2, NULL, 0, 'paragraph', '[]', '{}')",
            params![Uuid::new_v4().to_string(), object_id],
        )?;
    }

    sync_object_fts(conn, &object_id)?;
    if source_kind == "folder" && !is_board {
        sync_object_frontmatter_to_disk(conn, &object_id)?;
    }
    get_object_detail(conn, &object_id)
}

pub fn update_object(conn: &Connection, input: UpdateObjectInput) -> Result<ObjectSummary> {
    let existing = get_object_detail(conn, &input.id)?;
    let title_changed = input
        .title
        .as_deref()
        .is_some_and(|t| t != existing.object.title);
    let type_changed = input
        .type_id
        .as_deref()
        .is_some_and(|t| t != existing.object.type_id);
    let title = input.title.unwrap_or(existing.object.title);
    let icon = input.icon.unwrap_or(existing.object.icon);
    let type_id = input.type_id.unwrap_or(existing.object.type_id);
    let folder_path = input
        .folder_path
        .as_deref()
        .map(normalize_folder_path)
        .unwrap_or_else(|| existing.object.folder_path.clone());
    let now = now_epoch_secs();

    let mut next_file_rel_path = existing.object.file_rel_path.clone();
    let mut next_mtime_ms = existing.file_mtime_ms;
    if folder_path != existing.object.folder_path {
        let (source_kind, root_path) = get_space_source(conn, &existing.object.space_id)?;
        if source_kind == "folder" {
            if let (Some(root), Some(old_rel)) = (
                root_path.as_deref(),
                existing.object.file_rel_path.as_deref(),
            ) {
                let (old_abs, _) =
                    crate::vault::resolve_jailed_vault_file(Path::new(root), old_rel)
                        .map_err(invalid_input)?;
                let filename = old_rel.rsplit('/').next().unwrap_or(old_rel);
                let new_rel = if folder_path.is_empty() {
                    filename.to_string()
                } else {
                    format!("{}/{}", folder_path, filename)
                };
                let (new_abs, new_norm_rel) =
                    crate::vault::resolve_jailed_vault_file(Path::new(root), &new_rel)
                        .map_err(invalid_input)?;
                if new_abs != old_abs {
                    if new_abs.exists() {
                        return Err(invalid_input(format!(
                            "A file named '{}' already exists in '{}'",
                            filename,
                            if folder_path.is_empty() {
                                "root"
                            } else {
                                &folder_path
                            }
                        )));
                    }
                    crate::vault::create_jailed_dir_all(Path::new(root), &folder_path)
                        .map_err(invalid_input)?;
                    std::fs::rename(&old_abs, &new_abs).map_err(|err| {
                        invalid_input(format!("failed to move file on disk: {}", err))
                    })?;
                    next_file_rel_path = Some(new_norm_rel);
                    next_mtime_ms = Some(crate::vault::file_mtime_ms(&new_abs));
                }
            }
        }
    }

    conn.execute(
        "UPDATE objects
         SET title = ?1, icon = ?2, type_id = ?3, folder_path = ?4, file_rel_path = ?5, file_mtime_ms = ?6, updated_at = ?7
         WHERE id = ?8",
        params![
            title,
            icon,
            type_id,
            folder_path,
            next_file_rel_path,
            next_mtime_ms,
            now,
            input.id
        ],
    )?;

    for anc in collect_ancestor_paths(&folder_path) {
        conn.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), existing.object.space_id, anc, now],
        )?;
    }

    sync_object_fts(conn, &input.id)?;
    if title_changed || type_changed {
        sync_object_frontmatter_to_disk(conn, &input.id)?;
    }
    fetch_object_summary(conn, &input.id)
}

pub fn archive_object(conn: &Connection, object_id: &str, archived: bool) -> Result<ObjectSummary> {
    let now = now_epoch_secs();
    let changed = conn.execute(
        "UPDATE objects SET is_archived = ?1, updated_at = ?2 WHERE id = ?3",
        params![if archived { 1 } else { 0 }, now, object_id],
    )?;
    if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }

    sync_object_fts(conn, object_id)?;
    fetch_object_summary(conn, object_id)
}

pub fn delete_object(conn: &Connection, object_id: &str) -> Result<()> {
    let row: Option<(String, Option<String>)> = conn
        .query_row(
            "SELECT space_id, file_rel_path FROM objects WHERE id = ?1",
            [object_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();
    let Some((space_id, rel_opt)) = row else {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    };

    let (source_kind, root_path) = get_space_source(conn, &space_id)?;
    if source_kind == "folder" {
        if let (Some(root), Some(rel)) = (root_path.as_deref(), rel_opt.as_deref()) {
            let (resolved, _) = crate::vault::resolve_jailed_vault_file(Path::new(root), rel)
                .map_err(invalid_input)?;
            if resolved.exists() {
                crate::vault::move_to_recycle_bin(&resolved).map_err(invalid_input)?;
            }
        }
    }

    conn.execute("DELETE FROM objects_fts WHERE object_id = ?1", [object_id])?;
    let changed = conn.execute("DELETE FROM objects WHERE id = ?1", [object_id])?;
    if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}

pub fn set_property_value(
    conn: &Connection,
    input: SetPropertyValueInput,
) -> Result<PropertyValue> {
    serde_json::from_str::<serde_json::Value>(&input.value_json)
        .map_err(|err| invalid_input(format!("invalid value_json: {}", err)))?;

    let now = now_epoch_secs();
    conn.execute(
        "INSERT INTO property_values (object_id, property_id, value_json)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(object_id, property_id)
         DO UPDATE SET value_json = excluded.value_json",
        params![input.object_id, input.property_id, input.value_json],
    )?;

    conn.execute(
        "UPDATE objects SET updated_at = ?1 WHERE id = ?2",
        params![now, input.object_id],
    )?;

    sync_object_frontmatter_to_disk(conn, &input.object_id)?;

    Ok(PropertyValue {
        object_id: input.object_id,
        property_id: input.property_id,
        value_json: input.value_json,
    })
}

pub fn delete_property_value(conn: &Connection, object_id: &str, property_id: &str) -> Result<()> {
    let now = now_epoch_secs();
    conn.execute(
        "DELETE FROM property_values WHERE object_id = ?1 AND property_id = ?2",
        params![object_id, property_id],
    )?;
    conn.execute(
        "UPDATE objects SET updated_at = ?1 WHERE id = ?2",
        params![now, object_id],
    )?;
    sync_object_frontmatter_to_disk(conn, object_id)?;
    Ok(())
}

pub fn create_object_type(conn: &Connection, input: CreateObjectTypeInput) -> Result<ObjectType> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(invalid_input("object type name cannot be empty"));
    }

    let raw_key = input
        .key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&name);
    let base_key = slugify_key(raw_key);
    let key = unique_key(conn, "object_types", &input.space_id, &base_key)?;

    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("file")
        .to_string();

    let layout = input
        .layout
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("document")
        .to_string();

    let default_properties_json = input
        .default_properties_json
        .unwrap_or_else(|| "[]".to_string());
    let parsed_defaults: serde_json::Value = serde_json::from_str(&default_properties_json)
        .map_err(|err| invalid_input(format!("invalid default_properties_json: {}", err)))?;
    if !parsed_defaults.is_array() {
        return Err(invalid_input(
            "default_properties_json must be a JSON array",
        ));
    }

    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO object_types (id, space_id, key, name, icon, default_properties_json, layout)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            input.space_id,
            key,
            name,
            icon,
            default_properties_json,
            layout
        ],
    )?;

    Ok(ObjectType {
        id,
        space_id: input.space_id,
        key,
        name,
        icon,
        default_properties_json,
        layout,
    })
}

const VALID_PROPERTY_TYPES: &[&str] = &[
    "text",
    "number",
    "checkbox",
    "select",
    "multi_select",
    "date",
    "url",
    "relation",
];

pub fn create_property_def(
    conn: &Connection,
    input: CreatePropertyDefInput,
) -> Result<PropertyDef> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(invalid_input("property name cannot be empty"));
    }

    let data_type = input.data_type.trim().to_string();
    if !VALID_PROPERTY_TYPES.contains(&data_type.as_str()) {
        return Err(invalid_input(format!(
            "unsupported property data_type: {}",
            data_type
        )));
    }

    let raw_key = input
        .key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&name);
    let base_key = slugify_key(raw_key);
    let key = unique_key(conn, "property_defs", &input.space_id, &base_key)?;

    let options_json = input.options_json.unwrap_or_else(|| "[]".to_string());
    let parsed_options: serde_json::Value = serde_json::from_str(&options_json)
        .map_err(|err| invalid_input(format!("invalid options_json: {}", err)))?;
    if !parsed_options.is_array() {
        return Err(invalid_input("options_json must be a JSON array"));
    }

    let id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO property_defs (id, space_id, key, name, data_type, options_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, input.space_id, key, name, data_type, options_json],
    )?;

    if let Some(type_id) = input.attach_to_type_id.as_deref().filter(|s| !s.is_empty()) {
        let existing_json: Option<String> = conn
            .query_row(
                "SELECT default_properties_json FROM object_types WHERE id = ?1 AND space_id = ?2",
                params![type_id, input.space_id],
                |row| row.get(0),
            )
            .ok();

        if let Some(raw) = existing_json {
            let mut prop_ids: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
            if !prop_ids.iter().any(|existing| existing == &id) {
                prop_ids.push(id.clone());
                let updated_json =
                    serde_json::to_string(&prop_ids).unwrap_or_else(|_| "[]".to_string());
                conn.execute(
                    "UPDATE object_types SET default_properties_json = ?1 WHERE id = ?2",
                    params![updated_json, type_id],
                )?;
            }
        }
    }

    Ok(PropertyDef {
        id,
        space_id: input.space_id,
        key,
        name,
        data_type,
        options_json,
    })
}

pub fn list_archived_objects(conn: &Connection, space_id: &str) -> Result<Vec<ObjectSummary>> {
    let mut stmt = conn.prepare(
        "SELECT id, space_id, type_id, title, icon, folder_path, file_rel_path, is_archived, created_at, updated_at
         FROM objects
         WHERE space_id = ?1 AND is_archived = 1
         ORDER BY updated_at DESC, rowid DESC",
    )?;
    let rows = stmt
        .query_map([space_id], |row| {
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
    Ok(rows)
}
