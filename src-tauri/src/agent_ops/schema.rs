use super::access::require_accessible_space;
use super::error::{AgentOpError, OpResult};
use crate::auth::AccessContext;
use crate::db::PropertyDef;
use rusqlite::Connection;
use serde_json::json;
use serde_json::Map;
use serde_json::Value;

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

pub fn load_space_property_defs(conn: &Connection, space_id: &str) -> OpResult<Vec<PropertyDef>> {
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

pub fn parse_string_options(options_json: &str) -> Vec<String> {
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

pub fn build_properties_map(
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
