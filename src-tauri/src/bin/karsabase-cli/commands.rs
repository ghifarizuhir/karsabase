use crate::args::{
    flag_f64, flag_i64, flag_value, flag_values, has_flag, print_output, read_body_arg,
};
use crate::context::{allowed_spaces, resolve_object, resolve_space_id};
use karsabase_lib::agent_ops::{
    create_board_op, create_document_op, delete_object_op, get_document_payload, get_space_schema,
    inspect_board_op, list_space_objects, mutate_board_op, object_summary_payload,
    search_space_objects, update_document_op, CreateBoardParams, CreateDocParams, UpdateDocParams,
};
use karsabase_lib::auth::{
    create_api_key, delete_api_key, list_api_keys, revoke_api_key, AccessContext, CreateApiKeyInput,
};
use karsabase_lib::board_ops::BoardMutationOp;
use rusqlite::Connection;
use serde_json::{json, Value};
use std::path::Path;

pub(crate) fn cmd_status(
    conn: &Connection,
    db_path: &Path,
    access: &Option<AccessContext>,
    json_mode: bool,
) -> Result<(), String> {
    let spaces = allowed_spaces(conn, access)?;
    let auth_mode = if let Some(ref ctx) = access {
        json!({
            "mode": "api_key",
            "key_name": ctx.name,
            "access": ctx.access,
            "allowed_space_ids": ctx.allowed_space_ids,
        })
    } else {
        json!({ "mode": "local" })
    };
    let val = json!({
        "db_path": db_path.to_string_lossy(),
        "auth": auth_mode,
        "space_count": spaces.len(),
        "spaces": spaces,
    });
    print_output(json_mode, val, |v| {
        format!(
            "DB: {}\nAuth: {}\nSpaces: {}",
            v["db_path"].as_str().unwrap_or(""),
            v["auth"]["mode"].as_str().unwrap_or(""),
            v["space_count"]
        )
    });
    Ok(())
}

pub(crate) fn cmd_space(
    conn: &Connection,
    sub: &str,
    access: &Option<AccessContext>,
    space: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    match sub {
        "list" => {
            let spaces = allowed_spaces(conn, access)?;
            let val = serde_json::to_value(&spaces).map_err(|e| e.to_string())?;
            print_output(json_mode, val, |_| {
                spaces
                    .iter()
                    .map(|s| {
                        format!(
                            "{}  [{}]  {} ({})",
                            s.id,
                            s.source_kind,
                            s.name,
                            s.root_path.as_deref().unwrap_or("db")
                        )
                    })
                    .collect::<Vec<_>>()
                    .join("\n")
            });
        }
        "schema" => {
            let sp = resolve_space_id(conn, access, space)?;
            let schema = get_space_schema(conn, access.as_ref(), &sp.id)?;
            print_output(json_mode, schema.clone(), |v| {
                serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".to_string())
            });
        }
        _ => return Err(format!("unknown command: space {}", sub)),
    }
    Ok(())
}

fn parse_props_json_flag(
    rest: &[String],
) -> Result<Option<serde_json::Map<String, Value>>, String> {
    let Some(raw) = flag_value(rest, "--props-json")? else {
        return Ok(None);
    };
    let parsed: Value =
        serde_json::from_str(&raw).map_err(|e| format!("invalid --props-json: {}", e))?;
    let Some(map) = parsed.as_object() else {
        return Err("--props-json must be a JSON object mapping property keys to values".into());
    };
    Ok(Some(map.clone()))
}

pub(crate) fn cmd_doc(
    conn: &mut Connection,
    sub: &str,
    rest: &[String],
    access: &Option<AccessContext>,
    space: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    match sub {
        "list" => {
            let space = resolve_space_id(conn, access, space)?;
            let folder_filter = flag_value(rest, "--folder")?;
            let type_filter = flag_value(rest, "--type")?;
            let filtered = list_space_objects(
                conn,
                access.as_ref(),
                &space.id,
                Some("doc"),
                folder_filter.as_deref(),
                type_filter.as_deref(),
            )?;
            let val = Value::Array(filtered.clone());
            print_output(json_mode, val, |_| {
                if filtered.is_empty() {
                    "No documents found.".to_string()
                } else {
                    filtered
                        .iter()
                        .map(|d| {
                            format!(
                                "{}  [{}]  {}",
                                d["id"].as_str().unwrap_or(""),
                                d["type_key"].as_str().unwrap_or(""),
                                d["file_rel_path"]
                                    .as_str()
                                    .unwrap_or_else(|| d["title"].as_str().unwrap_or(""))
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            });
        }
        "search" => {
            let query = rest
                .first()
                .ok_or_else(|| "usage: doc search <query>".to_string())?;
            let space = resolve_space_id(conn, access, space)?;
            let val = search_space_objects(conn, access.as_ref(), &space.id, query, Some(25))?;
            print_output(json_mode, val.clone(), |v| {
                let arr = v.as_array().cloned().unwrap_or_default();
                if arr.is_empty() {
                    "No matching objects.".to_string()
                } else {
                    arr.iter()
                        .map(|r| {
                            format!(
                                "{}  {}  — {}",
                                r["object_id"].as_str().unwrap_or(""),
                                r["title"].as_str().unwrap_or(""),
                                r["snippet"].as_str().unwrap_or("")
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            });
        }
        "get" => {
            let target = rest
                .first()
                .ok_or_else(|| "usage: doc get <id|path|title>".to_string())?;
            let obj = resolve_object(conn, access, space, target)?;
            let val = get_document_payload(conn, access.as_ref(), &obj.id)?;
            let md = val["markdown"].as_str().unwrap_or("").to_string();
            print_output(json_mode, val, |_| md);
        }
        "create" => {
            let space = resolve_space_id(conn, access, space)?;
            let title = flag_value(rest, "--title")?
                .ok_or_else(|| "missing required --title".to_string())?;
            let folder_path = flag_value(rest, "--folder")?;
            let type_key = flag_value(rest, "--type")?;
            let properties = parse_props_json_flag(rest)?;
            let body = read_body_arg(rest)?;
            let created = create_document_op(
                conn,
                access.as_ref(),
                CreateDocParams {
                    space_id: space.id,
                    title,
                    folder_path,
                    markdown: body,
                    type_key,
                    properties,
                },
            )?;
            let val = object_summary_payload(conn, &created)?;
            print_output(json_mode, val, |_| {
                format!(
                    "Created {} ({})",
                    created.id,
                    created.file_rel_path.as_deref().unwrap_or(&created.title)
                )
            });
        }
        "update" => {
            let target = rest
                .first()
                .ok_or_else(|| "usage: doc update <id|path|title>".to_string())?;
            let obj = resolve_object(conn, access, space, target)?;
            let title = flag_value(rest, "--title")?;
            let folder_path = flag_value(rest, "--folder")?;
            let type_key = flag_value(rest, "--type")?;
            let properties = parse_props_json_flag(rest)?;
            let expected_hash = flag_value(rest, "--expected-hash")?;
            let markdown = read_body_arg(rest)?;
            let (updated, _) = update_document_op(
                conn,
                access.as_ref(),
                UpdateDocParams {
                    object_id: obj.id.clone(),
                    title,
                    markdown,
                    folder_path,
                    expected_hash,
                    type_key,
                    properties,
                },
            )?;
            let val = object_summary_payload(conn, &updated)?;
            print_output(json_mode, val, |_| format!("Updated {}", updated.id));
        }
        "delete" => {
            let target = rest
                .first()
                .ok_or_else(|| "usage: doc delete <id|path|title>".to_string())?;
            let obj = resolve_object(conn, access, space, target)?;
            delete_object_op(conn, access.as_ref(), &obj.id)?;
            print_output(json_mode, json!({ "deleted": obj.id }), |_| {
                format!("Deleted {}", obj.id)
            });
        }
        _ => return Err(format!("unknown command: doc {}", sub)),
    }
    Ok(())
}

pub(crate) fn cmd_board(
    conn: &mut Connection,
    sub: &str,
    rest: &[String],
    access: &Option<AccessContext>,
    space: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    match sub {
        "list" => {
            let space = resolve_space_id(conn, access, space)?;
            let boards =
                list_space_objects(conn, access.as_ref(), &space.id, Some("board"), None, None)?;
            let val = Value::Array(boards.clone());
            print_output(json_mode, val, |_| {
                if boards.is_empty() {
                    "No boards found.".to_string()
                } else {
                    boards
                        .iter()
                        .map(|b| {
                            format!(
                                "{}  {}",
                                b["id"].as_str().unwrap_or(""),
                                b["file_rel_path"]
                                    .as_str()
                                    .unwrap_or_else(|| b["title"].as_str().unwrap_or(""))
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            });
        }
        "create" => {
            let space = resolve_space_id(conn, access, space)?;
            let title = flag_value(rest, "--title")?
                .ok_or_else(|| "missing required --title".to_string())?;
            let folder_path = flag_value(rest, "--folder")?;
            let created = create_board_op(
                conn,
                access.as_ref(),
                CreateBoardParams {
                    space_id: space.id,
                    title,
                    folder_path,
                },
            )?;
            let val = serde_json::to_value(&created).map_err(|e| e.to_string())?;
            print_output(json_mode, val, |_| {
                format!(
                    "Created board {} ({})",
                    created.id,
                    created.file_rel_path.as_deref().unwrap_or(&created.title)
                )
            });
        }
        "inspect" => {
            let target = rest
                .first()
                .ok_or_else(|| "usage: board inspect <id|path|title>".to_string())?;
            let obj = resolve_object(conn, access, space, target)?;
            let (_, payload) = inspect_board_op(conn, access.as_ref(), &obj.id)?;
            let val = json!({
                "object_id": obj.id,
                "file_rel_path": obj.file_rel_path,
                "summary": payload["summary"],
            });
            print_output(json_mode, val, |v| {
                let s = &v["summary"];
                format!(
                    "Board: {} ({})\nCards: {}  Groups: {}  Refs: {}  Edges: {}  Strokes: {}",
                    s["title"].as_str().unwrap_or(""),
                    obj.id,
                    s["cards"].as_array().map(|a| a.len()).unwrap_or(0),
                    s["groups"].as_array().map(|a| a.len()).unwrap_or(0),
                    s["object_refs"].as_array().map(|a| a.len()).unwrap_or(0),
                    s["edges"].as_array().map(|a| a.len()).unwrap_or(0),
                    s["stroke_count"].as_u64().unwrap_or(0)
                )
            });
        }
        op_name
        @ ("add-card" | "add-group" | "add-ref" | "connect" | "update-el" | "remove-el") => {
            let target = rest
                .first()
                .ok_or_else(|| format!("usage: board {} <id|path|title> ...", op_name))?;
            let obj = resolve_object(conn, access, space, target)?;
            let op = match op_name {
                "add-card" => BoardMutationOp::AddCard {
                    id: flag_value(rest, "--id")?,
                    text: flag_value(rest, "--text")?
                        .ok_or_else(|| "missing required --text".to_string())?,
                    x: flag_f64(rest, "--x")?,
                    y: flag_f64(rest, "--y")?,
                    w: flag_f64(rest, "--w")?,
                    h: flag_f64(rest, "--h")?,
                    variant: flag_value(rest, "--variant")?,
                    color: flag_value(rest, "--color")?,
                    label: flag_value(rest, "--label")?,
                },
                "add-group" => BoardMutationOp::AddGroup {
                    id: flag_value(rest, "--id")?,
                    label: flag_value(rest, "--label")?
                        .ok_or_else(|| "missing required --label".to_string())?,
                    x: flag_f64(rest, "--x")?.unwrap_or(80.0),
                    y: flag_f64(rest, "--y")?.unwrap_or(80.0),
                    w: flag_f64(rest, "--w")?.unwrap_or(420.0),
                    h: flag_f64(rest, "--h")?.unwrap_or(280.0),
                    color: flag_value(rest, "--color")?,
                },
                "add-ref" => BoardMutationOp::AddRef {
                    id: flag_value(rest, "--id")?,
                    object_id: flag_value(rest, "--object-id")?
                        .ok_or_else(|| "missing required --object-id".to_string())?,
                    x: flag_f64(rest, "--x")?,
                    y: flag_f64(rest, "--y")?,
                    w: flag_f64(rest, "--w")?,
                    h: flag_f64(rest, "--h")?,
                    color: flag_value(rest, "--color")?,
                },
                "connect" => BoardMutationOp::Connect {
                    id: flag_value(rest, "--id")?,
                    from_id: flag_value(rest, "--from")?
                        .ok_or_else(|| "missing required --from".to_string())?,
                    from_side: flag_value(rest, "--from-side")?,
                    to_id: flag_value(rest, "--to")?
                        .ok_or_else(|| "missing required --to".to_string())?,
                    to_side: flag_value(rest, "--to-side")?,
                    label: flag_value(rest, "--label")?,
                    color: flag_value(rest, "--color")?,
                },
                "update-el" => {
                    let el_id = rest
                        .get(1)
                        .ok_or_else(|| "usage: board update-el <board> <el_id> ...".to_string())?
                        .clone();
                    BoardMutationOp::UpdateEl {
                        id: el_id,
                        text: flag_value(rest, "--text")?,
                        label: flag_value(rest, "--label")?,
                        x: flag_f64(rest, "--x")?,
                        y: flag_f64(rest, "--y")?,
                        w: flag_f64(rest, "--w")?,
                        h: flag_f64(rest, "--h")?,
                        color: flag_value(rest, "--color")?,
                        variant: flag_value(rest, "--variant")?,
                    }
                }
                "remove-el" => {
                    let el_id = rest
                        .get(1)
                        .ok_or_else(|| "usage: board remove-el <board> <el_id>".to_string())?
                        .clone();
                    BoardMutationOp::RemoveEl { id: el_id }
                }
                _ => unreachable!(),
            };
            let (_, payload) = mutate_board_op(conn, access.as_ref(), &obj.id, &[op])?;
            let touched: Vec<String> = payload["element_ids"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            let val = json!({
                "object_id": obj.id,
                "file_rel_path": obj.file_rel_path,
                "op": op_name,
                "element_ids": touched,
            });
            print_output(json_mode, val, |_| {
                format!(
                    "Board {} updated ({}): {}",
                    obj.id,
                    op_name,
                    touched.join(", ")
                )
            });
        }
        _ => return Err(format!("unknown command: board {}", sub)),
    }
    Ok(())
}

pub(crate) fn cmd_key(
    conn: &Connection,
    sub: &str,
    rest: &[String],
    access: &Option<AccessContext>,
    space: Option<&str>,
    json_mode: bool,
) -> Result<(), String> {
    match sub {
        "list" => {
            if access.is_some() {
                return Err("key management commands cannot be run with an API key".to_string());
            }
            let keys = list_api_keys(conn).map_err(|e| e.to_string())?;
            let val = serde_json::to_value(&keys).map_err(|e| e.to_string())?;
            print_output(json_mode, val, |_| {
                if keys.is_empty() {
                    "No API keys.".to_string()
                } else {
                    keys.iter()
                        .map(|k| format!("{}  {}  {}  [{}]", k.id, k.key_prefix, k.name, k.access))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            });
        }
        "create" => {
            if access.is_some() {
                return Err("key management commands cannot be run with an API key".to_string());
            }
            let name =
                flag_value(rest, "--name")?.ok_or_else(|| "missing required --name".to_string())?;
            let allow_all = has_flag(rest, "--all-spaces");
            let allowed_space_ids = if allow_all {
                vec!["*".to_string()]
            } else {
                let mut ids = flag_values(rest, "--space-id")?;
                if ids.is_empty() {
                    if let Some(sp) = space {
                        ids.push(sp.to_string());
                    }
                }
                ids
            };
            let access_mode = flag_value(rest, "--access")?.unwrap_or_else(|| "read".to_string());
            let expires_in_days = flag_i64(rest, "--expires-days")?;
            let created = create_api_key(
                conn,
                CreateApiKeyInput {
                    name,
                    allowed_space_ids,
                    access: access_mode,
                    expires_in_days,
                },
            )
            .map_err(|e| e.to_string())?;
            let val = serde_json::to_value(&created).map_err(|e| e.to_string())?;
            print_output(json_mode, val, |_| {
                format!(
                    "Created key '{}' ({})\nToken (shown once): {}",
                    created.key.name, created.key.id, created.plaintext_key
                )
            });
        }
        "revoke" => {
            if access.is_some() {
                return Err("key management commands cannot be run with an API key".to_string());
            }
            let id = rest
                .first()
                .ok_or_else(|| "usage: key revoke <id>".to_string())?;
            let rec = revoke_api_key(conn, id).map_err(|e| e.to_string())?;
            let val = serde_json::to_value(&rec).map_err(|e| e.to_string())?;
            print_output(json_mode, val, |_| format!("Revoked {}", rec.id));
        }
        "delete" => {
            if access.is_some() {
                return Err("key management commands cannot be run with an API key".to_string());
            }
            let id = rest
                .first()
                .ok_or_else(|| "usage: key delete <id>".to_string())?;
            delete_api_key(conn, id).map_err(|e| e.to_string())?;
            print_output(json_mode, json!({ "deleted": id }), |_| {
                format!("Deleted {}", id)
            });
        }
        _ => return Err(format!("unknown command: key {}", sub)),
    }
    Ok(())
}

pub(crate) fn cmd_mcp(conn: &mut Connection, access: &Option<AccessContext>) -> Result<(), String> {
    let Some(ref ctx) = access else {
        return Err("mcp requires a scoped API key via --api-key or KARSABASE_API_KEY".to_string());
    };
    karsabase_lib::mcp::run_mcp_stdio(conn, ctx)?;
    Ok(())
}
