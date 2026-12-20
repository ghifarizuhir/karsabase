use super::*;
use rusqlite::{params, Connection, Result};
use uuid::Uuid;

const VALID_VIEW_TYPES: &[&str] = &["table", "kanban", "list", "gallery"];

fn validate_json_array(label: &str, raw: &str) -> Result<()> {
    let val: serde_json::Value = serde_json::from_str(raw)
        .map_err(|err| invalid_input(format!("invalid {}: {}", label, err)))?;
    if !val.is_array() {
        return Err(invalid_input(format!("{} must be a JSON array", label)));
    }
    Ok(())
}

pub fn list_views(
    conn: &Connection,
    space_id: &str,
    source_type_id: Option<&str>,
) -> Result<Vec<ViewDef>> {
    if let Some(tid) = source_type_id.filter(|s| !s.trim().is_empty()) {
        let mut stmt = conn.prepare(
            "SELECT id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json
             FROM views
             WHERE space_id = ?1 AND source_type_id = ?2
             ORDER BY rowid ASC",
        )?;
        let rows = stmt
            .query_map(params![space_id, tid], |row| {
                Ok(ViewDef {
                    id: row.get(0)?,
                    space_id: row.get(1)?,
                    source_type_id: row.get(2)?,
                    name: row.get(3)?,
                    view_type: row.get(4)?,
                    filters_json: row.get(5)?,
                    sorts_json: row.get(6)?,
                    group_by_property_id: row.get(7)?,
                    visible_properties_json: row.get(8)?,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        return Ok(rows);
    }

    let mut stmt = conn.prepare(
        "SELECT id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json
         FROM views
         WHERE space_id = ?1
         ORDER BY rowid ASC",
    )?;
    let rows = stmt
        .query_map([space_id], |row| {
            Ok(ViewDef {
                id: row.get(0)?,
                space_id: row.get(1)?,
                source_type_id: row.get(2)?,
                name: row.get(3)?,
                view_type: row.get(4)?,
                filters_json: row.get(5)?,
                sorts_json: row.get(6)?,
                group_by_property_id: row.get(7)?,
                visible_properties_json: row.get(8)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn create_view(conn: &Connection, input: CreateViewInput) -> Result<ViewDef> {
    let name = input.name.trim().to_string();
    if name.is_empty() {
        return Err(invalid_input("view name cannot be empty"));
    }
    let view_type = input.view_type.trim().to_string();
    if !VALID_VIEW_TYPES.contains(&view_type.as_str()) {
        return Err(invalid_input(format!(
            "unsupported view_type: {}",
            view_type
        )));
    }

    let filters_json = input.filters_json.unwrap_or_else(|| "[]".to_string());
    let sorts_json = input.sorts_json.unwrap_or_else(|| "[]".to_string());
    let visible_properties_json = input
        .visible_properties_json
        .unwrap_or_else(|| "[]".to_string());

    validate_json_array("filters_json", &filters_json)?;
    validate_json_array("sorts_json", &sorts_json)?;
    validate_json_array("visible_properties_json", &visible_properties_json)?;

    let id = Uuid::new_v4().to_string();
    let source_type_id = input
        .source_type_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let group_by_property_id = input
        .group_by_property_id
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    conn.execute(
        "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            input.space_id,
            source_type_id,
            name,
            view_type,
            filters_json,
            sorts_json,
            group_by_property_id,
            visible_properties_json
        ],
    )?;

    Ok(ViewDef {
        id,
        space_id: input.space_id,
        source_type_id,
        name,
        view_type,
        filters_json,
        sorts_json,
        group_by_property_id,
        visible_properties_json,
    })
}

pub fn update_view(conn: &Connection, input: UpdateViewInput) -> Result<ViewDef> {
    let existing = conn.query_row(
        "SELECT id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json
         FROM views
         WHERE id = ?1",
        [&input.id],
        |row| {
            Ok(ViewDef {
                id: row.get(0)?,
                space_id: row.get(1)?,
                source_type_id: row.get(2)?,
                name: row.get(3)?,
                view_type: row.get(4)?,
                filters_json: row.get(5)?,
                sorts_json: row.get(6)?,
                group_by_property_id: row.get(7)?,
                visible_properties_json: row.get(8)?,
            })
        },
    )?;

    let name = input
        .name
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.name);
    if name.is_empty() {
        return Err(invalid_input("view name cannot be empty"));
    }
    let view_type = input
        .view_type
        .map(|s| s.trim().to_string())
        .unwrap_or(existing.view_type);
    if !VALID_VIEW_TYPES.contains(&view_type.as_str()) {
        return Err(invalid_input(format!(
            "unsupported view_type: {}",
            view_type
        )));
    }
    let filters_json = input.filters_json.unwrap_or(existing.filters_json);
    let sorts_json = input.sorts_json.unwrap_or(existing.sorts_json);
    let visible_properties_json = input
        .visible_properties_json
        .unwrap_or(existing.visible_properties_json);

    validate_json_array("filters_json", &filters_json)?;
    validate_json_array("sorts_json", &sorts_json)?;
    validate_json_array("visible_properties_json", &visible_properties_json)?;

    let group_by_property_id = match input.group_by_property_id {
        Some(raw) => {
            let t = raw.trim().to_string();
            if t.is_empty() {
                None
            } else {
                Some(t)
            }
        }
        None => existing.group_by_property_id,
    };

    conn.execute(
        "UPDATE views
         SET name = ?1, view_type = ?2, filters_json = ?3, sorts_json = ?4, group_by_property_id = ?5, visible_properties_json = ?6
         WHERE id = ?7",
        params![
            name,
            view_type,
            filters_json,
            sorts_json,
            group_by_property_id,
            visible_properties_json,
            existing.id
        ],
    )?;

    Ok(ViewDef {
        id: existing.id,
        space_id: existing.space_id,
        source_type_id: existing.source_type_id,
        name,
        view_type,
        filters_json,
        sorts_json,
        group_by_property_id,
        visible_properties_json,
    })
}

pub fn delete_view(conn: &Connection, view_id: &str) -> Result<()> {
    let changed = conn.execute("DELETE FROM views WHERE id = ?1", [view_id])?;
    if changed == 0 {
        return Err(rusqlite::Error::QueryReturnedNoRows);
    }
    Ok(())
}
