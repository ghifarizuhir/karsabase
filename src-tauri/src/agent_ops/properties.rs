use super::access::{lookup_object_meta, normalize_uuid};
use super::error::{AgentOpError, OpResult};
use super::schema::{load_space_property_defs, parse_string_options};
use crate::db::delete_property_value;
use crate::db::set_property_value;
use crate::db::PropertyDef;
use crate::db::SetPropertyValueInput;
use rusqlite::Connection;
use serde_json::json;
use serde_json::Map;
use serde_json::Value;

pub fn resolve_document_type_id(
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
        "SELECT id FROM object_types WHERE space_id = ?1 AND layout != 'board'
         ORDER BY CASE key
             WHEN 'spec' THEN 0
             WHEN 'brief' THEN 1
             WHEN 'page' THEN 2
             ELSE 3
         END
         LIMIT 1",
        [space_id],
        |r| r.get(0),
    )
    .map_err(|_| {
        AgentOpError::bad_request("missing_document_type", "no document type found in space")
            .with_hint("create a non-board object type in this space first")
    })
}

pub fn select_option_error_hint(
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

pub fn validate_and_prepare_properties(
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

pub fn apply_prepared_properties(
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

#[derive(Debug, Clone)]
pub struct PreparedPropertyOp {
    property_id: String,
    /// `None` clears/deletes the property value.
    value_json: Option<String>,
}
