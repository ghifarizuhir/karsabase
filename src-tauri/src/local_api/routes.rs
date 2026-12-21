use super::http::{error_payload, percent_decode, HttpRequest};
use super::mark_watcher_self_write;
use crate::agent_ops::{
    create_board_op, create_document_op, delete_object_op, get_document_payload_with_options,
    get_document_raw_markdown, get_space_schema, inspect_board_op, list_accessible_spaces,
    list_space_objects_page, list_space_types, lookup_object_meta, mutate_board_op,
    object_summary_payload, search_space_objects_page, update_document_op, AgentOpError,
    CreateBoardParams, CreateDocParams, DocumentPayloadOptions, ListObjectsParams, TextEdit,
    UpdateDocParams,
};
use crate::auth::AccessContext;
use crate::board_ops::BoardMutationOp;
use rusqlite::Connection;
use serde_json::{json, Value};
use tauri::{AppHandle, Emitter};

pub(super) struct RouteError {
    pub status: u16,
    pub reason: &'static str,
    pub code: &'static str,
    pub message: String,
    pub hint: Option<String>,
    pub headers: Vec<(&'static str, String)>,
}

impl RouteError {
    pub(super) fn new(
        status: u16,
        reason: &'static str,
        code: &'static str,
        message: impl Into<String>,
    ) -> Self {
        Self {
            status,
            reason,
            code,
            message: message.into(),
            hint: None,
            headers: Vec::new(),
        }
    }

    pub(super) fn with_hint(mut self, hint: impl Into<String>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    pub(super) fn with_header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    fn from_agent(err: AgentOpError) -> Self {
        let (status, reason) = err.http_status();
        let code = err.code();
        let hint = err.hint().map(str::to_string);
        let mut route_err = Self::new(status, reason, code, err.into_message());
        route_err.hint = hint;
        route_err
    }

    pub(super) fn payload(&self) -> Value {
        error_payload(self.code, self.message.clone(), self.hint.as_deref())
    }

    pub(super) fn route_not_found() -> Self {
        Self::new(
            404,
            "Not Found",
            "route_not_found",
            "route not found for this method and path",
        )
    }

    pub(super) fn method_not_allowed(allowed: &[&str]) -> Self {
        Self::new(
            405,
            "Method Not Allowed",
            "method_not_allowed",
            "method not allowed for this path",
        )
        .with_header("Allow", allowed.join(", "))
    }
}

fn map_op_err(err: AgentOpError) -> RouteError {
    RouteError::from_agent(err)
}

fn path_segments(path: &str) -> Vec<String> {
    path.trim_matches('/')
        .split('/')
        .filter(|s| !s.is_empty())
        .map(percent_decode)
        .collect()
}

const GET_HEAD: &[&str] = &["GET", "HEAD"];
const POST: &[&str] = &["POST"];
const OBJECT_METHODS: &[&str] = &["GET", "HEAD", "PATCH", "DELETE"];

/// Returns the allowed methods when a path matches a known route template.
pub(super) fn allowed_methods(segs: &[&str]) -> Option<&'static [&'static str]> {
    match segs {
        ["v1"] => Some(GET_HEAD),
        ["v1", "health"] => Some(GET_HEAD),
        ["v1", "pair", "request"] => Some(POST),
        ["v1", "pair", "exchange"] => Some(POST),
        ["v1", "spaces"] => Some(GET_HEAD),
        ["v1", "spaces", _, "types"] => Some(GET_HEAD),
        ["v1", "spaces", _, "schema"] => Some(GET_HEAD),
        ["v1", "spaces", _, "objects"] => Some(GET_HEAD),
        ["v1", "spaces", _, "search"] => Some(GET_HEAD),
        ["v1", "spaces", _, "documents"] => Some(POST),
        ["v1", "spaces", _, "boards"] => Some(POST),
        ["v1", "objects", _] => Some(OBJECT_METHODS),
        ["v1", "boards", _] => Some(GET_HEAD),
        ["v1", "boards", _, "mutate"] => Some(POST),
        _ => None,
    }
}

/// Route-level check run before authentication so unknown routes yield 404 and wrong
/// methods yield 405 with `Allow` consistently.
pub(super) fn check_route(req: &HttpRequest) -> Result<(), RouteError> {
    let decoded = path_segments(&req.path);
    let segs: Vec<&str> = decoded.iter().map(String::as_str).collect();
    match allowed_methods(&segs) {
        None => Err(RouteError::route_not_found()),
        Some(methods) => {
            let method = req.method.as_str();
            if methods.contains(&method) || (method == "HEAD" && methods.contains(&"GET")) {
                Ok(())
            } else {
                Err(RouteError::method_not_allowed(methods))
            }
        }
    }
}

fn parse_optional_i64(
    req: &HttpRequest,
    name: &str,
    code: &'static str,
) -> Result<Option<i64>, RouteError> {
    match req.query.get(name) {
        None => Ok(None),
        Some(raw) => raw.trim().parse::<i64>().map(Some).map_err(|_| {
            RouteError::new(
                400,
                "Bad Request",
                code,
                format!("invalid '{}' value: expected an integer", name),
            )
        }),
    }
}

fn parse_json_body(req: &HttpRequest) -> Result<Value, RouteError> {
    serde_json::from_str(&req.body).map_err(|e| {
        RouteError::new(
            400,
            "Bad Request",
            "invalid_json",
            format!("invalid JSON: {}", e),
        )
    })
}

fn object_with_type_meta(conn: &Connection, object: &Value) -> Value {
    let mut value = object.clone();
    if let Some(id) = value.get("id").and_then(|v| v.as_str()) {
        if let Ok(meta) = lookup_object_meta(conn, id) {
            if let Value::Object(ref mut map) = value {
                map.insert("type_key".to_string(), json!(meta.type_key));
                map.insert("type_name".to_string(), json!(meta.type_name));
                map.insert("layout".to_string(), json!(meta.layout));
            }
        }
    }
    value
}

fn parse_optional_properties(
    body: &Value,
) -> Result<Option<serde_json::Map<String, Value>>, RouteError> {
    match body.get("properties") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(map)) => Ok(Some(map.clone())),
        Some(_) => Err(RouteError::new(
            400,
            "Bad Request",
            "invalid_property_value",
            "field 'properties' must be a JSON object mapping property keys to values",
        )),
    }
}

pub(super) enum RouteResponse {
    Json(u16, &'static str, Value),
    Text(
        u16,
        &'static str,
        &'static str,
        String,
        Vec<(&'static str, String)>,
    ),
}

fn sanitize_header_value(raw: &str) -> String {
    raw.replace(['\r', '\n'], " ")
}

fn parse_doc_options(req: &HttpRequest) -> DocumentPayloadOptions {
    let view = req
        .query
        .get("view")
        .map(|s| s.trim().to_ascii_lowercase())
        .unwrap_or_default();
    let mut opts = if view == "full" {
        DocumentPayloadOptions::full()
    } else {
        DocumentPayloadOptions::default()
    };
    if let Some(inc) = req.query.get("include") {
        for item in inc.split(',').map(|s| s.trim().to_ascii_lowercase()) {
            match item.as_str() {
                "blocks" => opts.include_blocks = true,
                "property_values" => opts.include_property_values = true,
                "backlinks" => opts.include_backlinks = true,
                "all" => opts = DocumentPayloadOptions::full(),
                _ => {}
            }
        }
    }
    opts
}

fn wants_markdown_response(req: &HttpRequest) -> bool {
    if req.query.get("format").is_some_and(|f| {
        f.trim().eq_ignore_ascii_case("markdown") || f.trim().eq_ignore_ascii_case("md")
    }) {
        return true;
    }
    req.headers
        .get("accept")
        .is_some_and(|a| a.to_ascii_lowercase().contains("text/markdown"))
}

fn is_markdown_content_type(req: &HttpRequest) -> bool {
    req.headers
        .get("content-type")
        .is_some_and(|ct| ct.to_ascii_lowercase().starts_with("text/markdown"))
}

pub(super) fn route_authenticated(
    conn: &mut Connection,
    access: &AccessContext,
    req: &HttpRequest,
    app_handle: &AppHandle,
) -> Result<RouteResponse, RouteError> {
    let decoded_segs = path_segments(&req.path);
    let segs: Vec<&str> = decoded_segs.iter().map(String::as_str).collect();

    match (req.method.as_str(), segs.as_slice()) {
        ("GET", ["v1", "spaces"]) => {
            let spaces = list_accessible_spaces(conn, Some(access)).map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", json!({ "spaces": spaces })))
        }
        ("GET", ["v1", "spaces", space_id, "types"]) => {
            let types = list_space_types(conn, Some(access), space_id).map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", json!({ "types": types })))
        }
        ("GET", ["v1", "spaces", space_id, "schema"]) => {
            let schema = get_space_schema(conn, Some(access), space_id).map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", schema))
        }
        ("GET", ["v1", "spaces", space_id, "objects"]) => {
            let kind = req.query.get("kind").map(String::as_str);
            let folder_path = req.query.get("folder_path").map(String::as_str);
            let type_key = req.query.get("type_key").map(String::as_str);
            let type_id = req.query.get("type_id").map(String::as_str);
            let limit = parse_optional_i64(req, "limit", "invalid_query")?;
            let offset = parse_optional_i64(req, "offset", "invalid_query")?;
            let payload = list_space_objects_page(
                conn,
                Some(access),
                ListObjectsParams {
                    space_id,
                    kind,
                    folder_path,
                    type_key,
                    type_id,
                    limit,
                    offset,
                },
            )
            .map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", payload))
        }
        ("GET", ["v1", "spaces", space_id, "search"]) => {
            let q = req.query.get("q").map(String::as_str).unwrap_or("");
            let limit = parse_optional_i64(req, "limit", "invalid_limit")?;
            let payload = search_space_objects_page(conn, Some(access), space_id, q, limit)
                .map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", payload))
        }
        ("GET", ["v1", "objects", object_id]) => {
            if wants_markdown_response(req) {
                let (meta, markdown, file_hash, file_path) =
                    get_document_raw_markdown(conn, Some(access), object_id).map_err(map_op_err)?;
                let mut headers = vec![
                    ("X-Karsabase-Object-Id", meta.id),
                    ("X-Karsabase-Title", sanitize_header_value(&meta.title)),
                ];
                if let Some(hash) = file_hash {
                    headers.push(("X-Karsabase-Hash", sanitize_header_value(&hash)));
                }
                if let Some(fp) = file_path {
                    headers.push(("X-Karsabase-File-Path", sanitize_header_value(&fp)));
                }
                return Ok(RouteResponse::Text(
                    200,
                    "OK",
                    "text/markdown; charset=utf-8",
                    markdown,
                    headers,
                ));
            }
            let opts = parse_doc_options(req);
            let payload = get_document_payload_with_options(conn, Some(access), object_id, opts)
                .map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", payload))
        }
        ("POST", ["v1", "spaces", space_id, "documents"]) => {
            let body = parse_json_body(req)?;
            let title = body
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let folder_path = body
                .get("folder_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            let markdown = body
                .get("markdown")
                .and_then(|v| v.as_str())
                .map(String::from);
            let type_key = body
                .get("type_key")
                .and_then(|v| v.as_str())
                .map(String::from);
            let properties = parse_optional_properties(&body)?;
            mark_watcher_self_write(app_handle, None);
            let created = create_document_op(
                conn,
                Some(access),
                CreateDocParams {
                    space_id: space_id.to_string(),
                    title,
                    folder_path,
                    markdown,
                    type_key,
                    properties,
                },
            )
            .map_err(map_op_err)?;
            let object_val = object_summary_payload(conn, &created).map_err(map_op_err)?;
            let object_id = created.id.clone();
            let _ = app_handle.emit(
                "local-api-data-changed",
                json!({ "space_id": space_id, "object_id": object_id }),
            );
            Ok(RouteResponse::Json(
                201,
                "Created",
                json!({ "object": object_val }),
            ))
        }
        ("POST", ["v1", "spaces", space_id, "boards"]) => {
            let body = parse_json_body(req)?;
            let title = body
                .get("title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let folder_path = body
                .get("folder_path")
                .and_then(|v| v.as_str())
                .map(String::from);
            mark_watcher_self_write(app_handle, None);
            let created = create_board_op(
                conn,
                Some(access),
                CreateBoardParams {
                    space_id: space_id.to_string(),
                    title,
                    folder_path,
                },
            )
            .map_err(map_op_err)?;
            let object_val =
                object_with_type_meta(conn, &serde_json::to_value(&created).unwrap_or(Value::Null));
            let object_id = created.id.clone();
            let _ = app_handle.emit(
                "local-api-data-changed",
                json!({ "space_id": space_id, "object_id": object_id }),
            );
            Ok(RouteResponse::Json(
                201,
                "Created",
                json!({ "object": object_val }),
            ))
        }
        ("PATCH", ["v1", "objects", object_id]) => {
            let (
                title,
                folder_path,
                markdown,
                edits,
                append_markdown,
                type_key,
                properties,
                expected_hash,
            ) = if is_markdown_content_type(req) {
                let expected = req
                    .headers
                    .get("if-match")
                    .map(|h| h.trim().trim_matches('"').to_string())
                    .filter(|s| !s.is_empty());
                (
                    None,
                    None,
                    Some(req.body.clone()),
                    None,
                    None,
                    None,
                    None,
                    expected,
                )
            } else {
                let body = parse_json_body(req)?;
                let title = body.get("title").and_then(|v| v.as_str()).map(String::from);
                let folder_path = body
                    .get("folder_path")
                    .and_then(|v| v.as_str())
                    .map(String::from);
                let markdown = body
                    .get("markdown")
                    .and_then(|v| v.as_str())
                    .map(String::from);
                let edits: Option<Vec<TextEdit>> = match body.get("edits") {
                    None | Some(Value::Null) => None,
                    Some(val) => Some(serde_json::from_value(val.clone()).map_err(|e| {
                        RouteError::new(
                            400,
                            "Bad Request",
                            "invalid_edits",
                            format!("invalid 'edits' array: {}", e),
                        )
                    })?),
                };
                let append_markdown = body
                    .get("append_markdown")
                    .and_then(|v| v.as_str())
                    .map(String::from);
                let type_key = body
                    .get("type_key")
                    .and_then(|v| v.as_str())
                    .map(String::from);
                let properties = parse_optional_properties(&body)?;
                let expected_hash = body
                    .get("expected_hash")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| {
                        req.headers
                            .get("if-match")
                            .map(|h| h.trim().trim_matches('"').to_string())
                            .filter(|s| !s.is_empty())
                    });
                (
                    title,
                    folder_path,
                    markdown,
                    edits,
                    append_markdown,
                    type_key,
                    properties,
                    expected_hash,
                )
            };
            if let Ok(meta) = lookup_object_meta(conn, object_id) {
                let rel = if folder_path.is_some() {
                    None
                } else {
                    meta.file_rel_path.as_deref()
                };
                mark_watcher_self_write(app_handle, rel);
            }
            let (updated, meta) = update_document_op(
                conn,
                Some(access),
                UpdateDocParams {
                    object_id: object_id.to_string(),
                    title,
                    markdown,
                    edits,
                    append_markdown,
                    folder_path,
                    expected_hash,
                    type_key,
                    properties,
                },
            )
            .map_err(map_op_err)?;
            let object_val = object_summary_payload(conn, &updated).map_err(map_op_err)?;
            let _ = app_handle.emit(
                "local-api-data-changed",
                json!({ "space_id": meta.space_id, "object_id": meta.id }),
            );
            Ok(RouteResponse::Json(
                200,
                "OK",
                json!({ "object": object_val }),
            ))
        }
        ("DELETE", ["v1", "objects", object_id]) => {
            if let Ok(meta) = lookup_object_meta(conn, object_id) {
                mark_watcher_self_write(app_handle, meta.file_rel_path.as_deref());
            }
            let meta = delete_object_op(conn, Some(access), object_id).map_err(map_op_err)?;
            let _ = app_handle.emit(
                "local-api-data-changed",
                json!({ "space_id": meta.space_id, "object_id": meta.id }),
            );
            Ok(RouteResponse::Json(
                200,
                "OK",
                json!({ "deleted": meta.id, "id": meta.id }),
            ))
        }
        ("GET", ["v1", "boards", object_id]) => {
            let (_, payload) =
                inspect_board_op(conn, Some(access), object_id).map_err(map_op_err)?;
            Ok(RouteResponse::Json(200, "OK", payload))
        }
        ("POST", ["v1", "boards", object_id, "mutate"]) => {
            let body = parse_json_body(req)?;
            let ops_val = body.get("ops").cloned().ok_or_else(|| {
                RouteError::new(400, "Bad Request", "missing_ops", "missing ops array").with_hint(
                    "body must be {\"ops\":[...]} containing board mutation operations; see docs/LOCAL_API.md",
                )
            })?;
            let ops: Vec<BoardMutationOp> = serde_json::from_value(ops_val).map_err(|e| {
                RouteError::new(
                    400,
                    "Bad Request",
                    "invalid_ops",
                    format!("invalid ops: {}", e),
                )
                .with_hint(
                    "ops must be an array of board mutation operations; see docs/LOCAL_API.md",
                )
            })?;
            if let Ok(meta) = lookup_object_meta(conn, object_id) {
                mark_watcher_self_write(app_handle, meta.file_rel_path.as_deref());
            }
            let (meta, payload) =
                mutate_board_op(conn, Some(access), object_id, &ops).map_err(map_op_err)?;
            let _ = app_handle.emit(
                "local-api-data-changed",
                json!({ "space_id": meta.space_id, "object_id": meta.id }),
            );
            Ok(RouteResponse::Json(200, "OK", payload))
        }
        _ => Err(RouteError::route_not_found()),
    }
}
