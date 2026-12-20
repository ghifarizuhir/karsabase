use crate::agent_ops::{
    create_board_op, create_document_op, delete_object_op, get_document_payload, get_space_schema,
    inspect_board_op, list_accessible_spaces, list_space_objects, mutate_board_op,
    object_summary_payload, search_space_objects, update_document_op, CreateBoardParams,
    CreateDocParams, UpdateDocParams,
};
use crate::auth::{verify_api_key_by_id, AccessContext};
use crate::board_ops::BoardMutationOp;
use crate::db::{record_audit, NewAuditLog};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::io::{BufRead, Write};

const SUPPORTED_PROTOCOL_VERSIONS: &[&str] = &["2025-06-18", "2025-03-26", "2024-11-05"];
const DEFAULT_PROTOCOL_VERSION: &str = "2025-03-26";

fn negotiate_protocol_version(requested: Option<&str>) -> &'static str {
    if let Some(req) = requested {
        for &v in SUPPORTED_PROTOCOL_VERSIONS {
            if v == req {
                return v;
            }
        }
    }
    DEFAULT_PROTOCOL_VERSION
}

pub fn tool_definitions() -> Value {
    json!([
        {
            "name": "list_spaces",
            "description": "List karsabase spaces accessible to the current scoped API key.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {},
                "additionalProperties": false
            }
        },
        {
            "name": "get_space_schema",
            "description": "Inspect object types (keys, layouts, default properties) and property definitions (keys, data types, allowed select options) in a space.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space_id": { "type": "string" }
                },
                "required": ["space_id"]
            }
        },
        {
            "name": "list_objects",
            "description": "List Markdown documents and/or boards inside a space.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space_id": { "type": "string" },
                    "kind": { "type": "string", "enum": ["all", "doc", "board"] },
                    "folder_path": { "type": "string" },
                    "type_key": { "type": "string" }
                },
                "required": ["space_id"]
            }
        },
        {
            "name": "search_objects",
            "description": "Full-text search across objects in a space (FTS5).",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space_id": { "type": "string" },
                    "query": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 50 }
                },
                "required": ["space_id", "query"]
            }
        },
        {
            "name": "get_document",
            "description": "Read a document/object with its content, type metadata, named properties map, raw property_values, backlinks, and file_hash.",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "object_id": { "type": "string" }
                },
                "required": ["object_id"]
            }
        },
        {
            "name": "create_document",
            "description": "Create a new document or typed object (e.g. page, note, task, candidate) in a space with optional structured properties (writes .md file for linked folder spaces).",
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space_id": { "type": "string" },
                    "title": { "type": "string" },
                    "folder_path": { "type": "string" },
                    "markdown": { "type": "string" },
                    "type_key": {
                        "type": "string",
                        "description": "Optional object type key from get_space_schema (defaults to 'page'). Board types must use create_board."
                    },
                    "properties": {
                        "type": "object",
                        "description": "Optional map of property key (or UUID) to JSON value matching the property's data_type. Use null to clear a property."
                    }
                },
                "required": ["space_id", "title"]
            }
        },
        {
            "name": "create_board",
            "description": "Create a new empty board canvas in a space (writes .kboard.json file for linked folder spaces).",
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "space_id": { "type": "string" },
                    "title": { "type": "string" },
                    "folder_path": { "type": "string" }
                },
                "required": ["space_id", "title"]
            }
        },
        {
            "name": "update_document",
            "description": "Update title, folder_path, object type_key, structured properties, and/or Markdown body of an existing document/object. Pass expected_hash from get_document to prevent overwriting concurrent edits.",
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "object_id": { "type": "string" },
                    "title": { "type": "string" },
                    "folder_path": { "type": "string" },
                    "markdown": { "type": "string" },
                    "type_key": {
                        "type": "string",
                        "description": "Optional non-board object type key to reclassify the object."
                    },
                    "properties": {
                        "type": "object",
                        "description": "Optional map of property key (or UUID) to JSON value to set/update. Use null to clear a property."
                    },
                    "expected_hash": {
                        "type": "string",
                        "description": "Optional SHA hash from get_document.file_hash for optimistic concurrency."
                    }
                },
                "required": ["object_id"]
            }
        },
        {
            "name": "delete_object",
            "description": "Delete a document or board (moves mirrored file to Recycle Bin for linked folder spaces).",
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": true,
                "idempotentHint": false
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "object_id": { "type": "string" }
                },
                "required": ["object_id"]
            }
        },
        {
            "name": "inspect_board",
            "description": "Get a compact semantic summary of a board (cards, groups, object refs, edges, stroke_count).",
            "annotations": {
                "readOnlyHint": true,
                "destructiveHint": false,
                "idempotentHint": true
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "object_id": { "type": "string" }
                },
                "required": ["object_id"]
            }
        },
        {
            "name": "mutate_board",
            "description": "Apply one or more semantic ops to a board in a single call and mirror canonical .kboard.json to disk.",
            "annotations": {
                "readOnlyHint": false,
                "destructiveHint": false,
                "idempotentHint": false
            },
            "inputSchema": {
                "type": "object",
                "properties": {
                    "object_id": { "type": "string" },
                    "ops": {
                        "type": "array",
                        "items": {
                            "oneOf": [
                                {
                                    "type": "object",
                                    "title": "add_card",
                                    "properties": {
                                        "op": { "const": "add_card" },
                                        "id": { "type": "string" },
                                        "text": { "type": "string" },
                                        "x": { "type": "number" },
                                        "y": { "type": "number" },
                                        "w": { "type": "number" },
                                        "h": { "type": "number" },
                                        "variant": { "type": "string" },
                                        "color": { "type": "string" },
                                        "label": { "type": "string" }
                                    },
                                    "required": ["op", "text"],
                                    "additionalProperties": false
                                },
                                {
                                    "type": "object",
                                    "title": "add_group",
                                    "properties": {
                                        "op": { "const": "add_group" },
                                        "id": { "type": "string" },
                                        "label": { "type": "string" },
                                        "x": { "type": "number" },
                                        "y": { "type": "number" },
                                        "w": { "type": "number" },
                                        "h": { "type": "number" },
                                        "color": { "type": "string" }
                                    },
                                    "required": ["op", "label", "x", "y", "w", "h"],
                                    "additionalProperties": false
                                },
                                {
                                    "type": "object",
                                    "title": "add_ref",
                                    "properties": {
                                        "op": { "const": "add_ref" },
                                        "id": { "type": "string" },
                                        "object_id": { "type": "string" },
                                        "x": { "type": "number" },
                                        "y": { "type": "number" },
                                        "w": { "type": "number" },
                                        "h": { "type": "number" },
                                        "color": { "type": "string" }
                                    },
                                    "required": ["op", "object_id"],
                                    "additionalProperties": false
                                },
                                {
                                    "type": "object",
                                    "title": "connect",
                                    "properties": {
                                        "op": { "const": "connect" },
                                        "id": { "type": "string" },
                                        "from_id": { "type": "string" },
                                        "from_side": { "type": "string", "enum": ["top", "right", "bottom", "left"] },
                                        "to_id": { "type": "string" },
                                        "to_side": { "type": "string", "enum": ["top", "right", "bottom", "left"] },
                                        "label": { "type": "string" },
                                        "color": { "type": "string" }
                                    },
                                    "required": ["op", "from_id", "to_id"],
                                    "additionalProperties": false
                                },
                                {
                                    "type": "object",
                                    "title": "update_el",
                                    "properties": {
                                        "op": { "const": "update_el" },
                                        "id": { "type": "string" },
                                        "text": { "type": "string" },
                                        "label": { "type": "string" },
                                        "x": { "type": "number" },
                                        "y": { "type": "number" },
                                        "w": { "type": "number" },
                                        "h": { "type": "number" },
                                        "color": { "type": "string" },
                                        "variant": { "type": "string" }
                                    },
                                    "required": ["op", "id"],
                                    "additionalProperties": false
                                },
                                {
                                    "type": "object",
                                    "title": "remove_el",
                                    "properties": {
                                        "op": { "const": "remove_el" },
                                        "id": { "type": "string" }
                                    },
                                    "required": ["op", "id"],
                                    "additionalProperties": false
                                }
                            ]
                        }
                    }
                },
                "required": ["object_id", "ops"]
            }
        }
    ])
}

fn require_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("missing required string argument '{}'", key))
}

fn parse_optional_properties(
    args: &Value,
) -> Result<Option<serde_json::Map<String, Value>>, String> {
    match args.get("properties") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(map)) => Ok(Some(map.clone())),
        Some(_) => Err("argument 'properties' must be a JSON object".to_string()),
    }
}

fn call_tool(
    conn: &mut Connection,
    access: &AccessContext,
    name: &str,
    args: &Value,
) -> Result<Value, String> {
    // Re-verify API key on every tool call so revocations, expirations, and scope
    // updates take effect immediately without restarting the AI client.
    let fresh_access = match verify_api_key_by_id(conn, &access.key_id) {
        Ok(ctx) => ctx,
        Err(detailed) => {
            let mut entry = NewAuditLog::new("api_key", "auth.fail", "denied");
            entry.actor_id = Some(access.key_id.clone());
            entry.actor_name = Some(access.name.clone());
            entry.detail = json!({ "reason": detailed, "via": "mcp" });
            let _ = record_audit(conn, &entry);
            return Err("invalid or expired API key".to_string());
        }
    };

    match name {
        "list_spaces" => {
            let spaces = list_accessible_spaces(conn, Some(&fresh_access))?;
            serde_json::to_value(spaces).map_err(|e| e.to_string())
        }
        "get_space_schema" => {
            let space_id = require_str(args, "space_id")?;
            get_space_schema(conn, Some(&fresh_access), space_id).map_err(Into::into)
        }
        "list_objects" => {
            let space_id = require_str(args, "space_id")?;
            let kind = args.get("kind").and_then(|v| v.as_str());
            let folder_filter = args.get("folder_path").and_then(|v| v.as_str());
            let type_filter = args.get("type_key").and_then(|v| v.as_str());
            let items = list_space_objects(
                conn,
                Some(&fresh_access),
                space_id,
                kind,
                folder_filter,
                type_filter,
            )?;
            Ok(Value::Array(items))
        }
        "search_objects" => {
            let space_id = require_str(args, "space_id")?;
            let query = args.get("query").and_then(|v| v.as_str()).unwrap_or("");
            let limit = args.get("limit").and_then(|v| v.as_i64());
            search_space_objects(conn, Some(&fresh_access), space_id, query, limit)
                .map_err(Into::into)
        }
        "get_document" => {
            let object_id = require_str(args, "object_id")?;
            get_document_payload(conn, Some(&fresh_access), object_id).map_err(Into::into)
        }
        "create_document" => {
            let space_id = require_str(args, "space_id")?.to_string();
            let title = require_str(args, "title")?.to_string();
            let folder_path = args
                .get("folder_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            let markdown = args
                .get("markdown")
                .and_then(|v| v.as_str())
                .map(String::from);
            let type_key = args
                .get("type_key")
                .and_then(|v| v.as_str())
                .map(String::from);
            let properties = parse_optional_properties(args)?;
            let obj = create_document_op(
                conn,
                Some(&fresh_access),
                CreateDocParams {
                    space_id,
                    title,
                    folder_path,
                    markdown,
                    type_key,
                    properties,
                },
            )?;
            object_summary_payload(conn, &obj).map_err(Into::into)
        }
        "create_board" => {
            let space_id = require_str(args, "space_id")?.to_string();
            let title = require_str(args, "title")?.to_string();
            let folder_path = args
                .get("folder_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            let obj = create_board_op(
                conn,
                Some(&fresh_access),
                CreateBoardParams {
                    space_id,
                    title,
                    folder_path,
                },
            )?;
            object_summary_payload(conn, &obj).map_err(Into::into)
        }
        "update_document" => {
            let object_id = require_str(args, "object_id")?.to_string();
            let title = args.get("title").and_then(|v| v.as_str()).map(String::from);
            let folder_path = args
                .get("folder_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            let markdown = args
                .get("markdown")
                .and_then(|v| v.as_str())
                .map(String::from);
            let type_key = args
                .get("type_key")
                .and_then(|v| v.as_str())
                .map(String::from);
            let properties = parse_optional_properties(args)?;
            let expected_hash = args
                .get("expected_hash")
                .and_then(|v| v.as_str())
                .map(String::from);
            let (obj, _) = update_document_op(
                conn,
                Some(&fresh_access),
                UpdateDocParams {
                    object_id,
                    title,
                    markdown,
                    folder_path,
                    expected_hash,
                    type_key,
                    properties,
                },
            )?;
            object_summary_payload(conn, &obj).map_err(Into::into)
        }
        "delete_object" => {
            let object_id = require_str(args, "object_id")?;
            delete_object_op(conn, Some(&fresh_access), object_id)?;
            Ok(json!({ "deleted": object_id }))
        }
        "inspect_board" => {
            let object_id = require_str(args, "object_id")?;
            let (_, payload) = inspect_board_op(conn, Some(&fresh_access), object_id)?;
            Ok(payload)
        }
        "mutate_board" => {
            let object_id = require_str(args, "object_id")?;
            let ops_val = args
                .get("ops")
                .cloned()
                .ok_or_else(|| "missing required array argument 'ops'".to_string())?;
            let ops: Vec<BoardMutationOp> = serde_json::from_value(ops_val)
                .map_err(|e| format!("invalid board ops payload: {}", e))?;
            let (_, payload) = mutate_board_op(conn, Some(&fresh_access), object_id, &ops)?;
            Ok(payload)
        }
        _ => Err(format!("unknown tool '{}'", name)),
    }
}

/// Processes a single JSON-RPC 2.0 MCP message and returns `Some(response)` for requests
/// or `None` for notifications.
pub fn handle_mcp_request(
    conn: &mut Connection,
    access: &AccessContext,
    req: &Value,
) -> Option<Value> {
    let id = req.get("id").cloned();
    let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
    let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

    // Notifications (no `id`) do not receive a response.
    let id = id?;

    let result = match method {
        "initialize" => {
            let requested = params.get("protocolVersion").and_then(|v| v.as_str());
            let version = negotiate_protocol_version(requested);
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "karsabase-mcp",
                    "version": env!("CARGO_PKG_VERSION"),
                }
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tool_definitions() })),
        "tools/call" => {
            let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let tool_args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            match call_tool(conn, access, tool_name, &tool_args) {
                Ok(payload) => Ok(json!({
                    "content": [{
                        "type": "text",
                        "text": serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string()),
                    }],
                    "isError": false
                })),
                Err(msg) => Ok(json!({
                    "content": [{
                        "type": "text",
                        "text": msg,
                    }],
                    "isError": true
                })),
            }
        }
        _ => Err((-32601, format!("method not found: {}", method))),
    };

    Some(match result {
        Ok(res) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": res,
        }),
        Err((code, message)) => json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": code,
                "message": message,
            }
        }),
    })
}

/// Runs the newline-delimited JSON-RPC 2.0 MCP server loop over stdin/stdout.
pub fn run_mcp_stdio(conn: &mut Connection, access: &AccessContext) -> Result<(), String> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();

    for line_res in stdin.lock().lines() {
        let line = line_res.map_err(|e| format!("stdin read error: {}", e))?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let req: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("parse error: {}", err) }
                });
                let _ = writeln!(out, "{}", resp);
                let _ = out.flush();
                continue;
            }
        };
        if let Some(resp) = handle_mcp_request(conn, access, &req) {
            writeln!(out, "{}", resp).map_err(|e| format!("stdout write error: {}", e))?;
            out.flush()
                .map_err(|e| format!("stdout flush error: {}", e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::{
        create_api_key, revoke_api_key, verify_api_key, CreateApiKeyInput, ACCESS_READ,
        ACCESS_READ_WRITE,
    };
    use crate::db::{load_workspace_snapshot, open_and_init};
    use uuid::Uuid;

    #[test]
    fn mcp_initialize_list_and_enforces_read_only_scope() {
        let dir = std::env::temp_dir().join(format!("karsabase_mcp_test_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let mut conn = open_and_init(&dir.join("test.db")).expect("open_and_init");
        let snap = load_workspace_snapshot(&conn).expect("snapshot");
        let space_id = snap.spaces[0].id.clone();

        let created_key = create_api_key(
            &conn,
            CreateApiKeyInput {
                name: "MCP Test".to_string(),
                allowed_space_ids: vec![space_id.clone()],
                access: ACCESS_READ.to_string(),
                expires_in_days: None,
            },
        )
        .expect("create key");
        let access = verify_api_key(&conn, &created_key.plaintext_key).expect("verify key");

        // Negotiates requested supported version
        let init_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}),
        )
        .expect("init response");
        assert_eq!(init_resp["result"]["protocolVersion"], "2024-11-05");

        // Falls back to default for unknown version
        let init_fallback = handle_mcp_request(
            &mut conn,
            &access,
            &json!({"jsonrpc":"2.0","id":11,"method":"initialize","params":{"protocolVersion":"1999-01-01"}}),
        )
        .expect("init fallback");
        assert_eq!(
            init_fallback["result"]["protocolVersion"],
            DEFAULT_PROTOCOL_VERSION
        );

        let list_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({"jsonrpc":"2.0","id":2,"method":"tools/list"}),
        )
        .expect("list response");
        let tools = list_resp["result"]["tools"].as_array().expect("tools");
        assert!(tools.len() >= 10);
        // Every tool has annotations and mutate_board has oneOf ops schema
        assert!(tools.iter().all(|t| t["annotations"].is_object()));
        let mutate_tool = tools.iter().find(|t| t["name"] == "mutate_board").unwrap();
        assert!(mutate_tool["inputSchema"]["properties"]["ops"]["items"]["oneOf"].is_array());

        let deny_write = handle_mcp_request(
            &mut conn,
            &access,
            &json!({
                "jsonrpc":"2.0",
                "id":3,
                "method":"tools/call",
                "params":{
                    "name":"create_document",
                    "arguments":{"space_id": space_id, "title":"Blocked"}
                }
            }),
        )
        .expect("deny response");
        assert_eq!(deny_write["result"]["isError"], true);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp_re_verifies_revoked_key_mid_session() {
        let dir = std::env::temp_dir().join(format!("karsabase_mcp_revoke_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let mut conn = open_and_init(&dir.join("test.db")).expect("open_and_init");
        let snap = load_workspace_snapshot(&conn).expect("snapshot");
        let space_id = snap.spaces[0].id.clone();

        let created_key = create_api_key(
            &conn,
            CreateApiKeyInput {
                name: "MCP Revoke".to_string(),
                allowed_space_ids: vec![space_id.clone()],
                access: ACCESS_READ_WRITE.to_string(),
                expires_in_days: None,
            },
        )
        .expect("create key");
        let access = verify_api_key(&conn, &created_key.plaintext_key).expect("verify key");

        // Works before revoke (including create_board)
        let ok_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({
                "jsonrpc":"2.0",
                "id":1,
                "method":"tools/call",
                "params":{"name":"create_board","arguments":{"space_id": space_id, "title":"Test Board"}}
            }),
        )
        .expect("ok response");
        assert_eq!(ok_resp["result"]["isError"], false);

        // Revoke key mid-session
        revoke_api_key(&conn, &created_key.key.id).expect("revoke");

        // Next call must fail immediately
        let blocked_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({
                "jsonrpc":"2.0",
                "id":2,
                "method":"tools/call",
                "params":{"name":"list_spaces","arguments":{}}
            }),
        )
        .expect("blocked response");
        assert_eq!(blocked_resp["result"]["isError"], true);
        let msg = blocked_resp["result"]["content"][0]["text"]
            .as_str()
            .unwrap_or("");
        assert!(msg.to_lowercase().contains("invalid or expired"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp_schema_typed_create_and_property_update_flow() {
        let dir = std::env::temp_dir().join(format!("karsabase_mcp_props_{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create dir");
        let mut conn = open_and_init(&dir.join("test.db")).expect("open_and_init");
        let snap = load_workspace_snapshot(&conn).expect("snapshot");
        let space_id = snap.spaces[0].id.clone();

        let created_key = create_api_key(
            &conn,
            CreateApiKeyInput {
                name: "MCP Props".to_string(),
                allowed_space_ids: vec![space_id.clone()],
                access: ACCESS_READ_WRITE.to_string(),
                expires_in_days: None,
            },
        )
        .expect("create key");
        let access = verify_api_key(&conn, &created_key.plaintext_key).expect("verify key");

        // get_space_schema exposes task type + status options
        let schema_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "method": "tools/call",
                "params": { "name": "get_space_schema", "arguments": { "space_id": space_id } }
            }),
        )
        .expect("schema resp");
        assert_eq!(schema_resp["result"]["isError"], false);
        let schema_val: Value = serde_json::from_str(
            schema_resp["result"]["content"][0]["text"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert!(schema_val["properties"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["key"] == "status"));

        // create_document with type_key + properties returns enriched payload
        let create_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({
                "jsonrpc": "2.0",
                "id": 2,
                "method": "tools/call",
                "params": {
                    "name": "create_document",
                    "arguments": {
                        "space_id": space_id,
                        "title": "MCP Task",
                        "type_key": "task",
                        "properties": { "status": "Todo", "priority": "High" }
                    }
                }
            }),
        )
        .expect("create resp");
        assert_eq!(create_resp["result"]["isError"], false);
        let created_val: Value = serde_json::from_str(
            create_resp["result"]["content"][0]["text"]
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(created_val["type_key"], "task");
        assert_eq!(created_val["properties"]["status"], "Todo");
        let obj_id = created_val["object_id"].as_str().unwrap().to_string();

        // update_document updates status only
        let upd_resp = handle_mcp_request(
            &mut conn,
            &access,
            &json!({
                "jsonrpc": "2.0",
                "id": 3,
                "method": "tools/call",
                "params": {
                    "name": "update_document",
                    "arguments": {
                        "object_id": obj_id,
                        "properties": { "status": "Done" }
                    }
                }
            }),
        )
        .expect("upd resp");
        assert_eq!(upd_resp["result"]["isError"], false);
        let upd_val: Value =
            serde_json::from_str(upd_resp["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(upd_val["properties"]["status"], "Done");
        assert_eq!(upd_val["properties"]["priority"], "High");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
