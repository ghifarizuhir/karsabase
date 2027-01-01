use super::docs;
use super::http::{
    parse_bearer_token, read_http_request, validate_local_request,
    write_json_response_with_headers, AuthHeaderError, HttpRequest, ReadRequestError,
};
use super::pairing::{
    handle_pairing_exchange, handle_pairing_request, sanitize_app_name, ApprovePairingInput,
};
use super::routes::{check_route, RouteError};
use super::server::AuthFailureLimiter;
use super::{
    LocalApiState, AUTH_LOCKOUT_SECS, DEFAULT_LOCAL_API_PORT, MAX_AUTH_FAILURES, MAX_BODY_BYTES,
    MAX_PAIRING_ATTEMPTS, MAX_PENDING_PAIRINGS,
};
use crate::agent_ops::{
    create_board_op, create_document_op, get_document_payload, get_space_schema, inspect_board_op,
    list_accessible_spaces, list_space_objects, list_space_objects_page, list_space_types,
    search_space_objects, search_space_objects_page, update_document_op, CreateBoardParams,
    CreateDocParams, ListObjectsParams, UpdateDocParams,
};
use crate::db::open_and_init;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use uuid::Uuid;

fn make_req(method: &str, path: &str, headers: &[(&str, &str)], body: &str) -> HttpRequest {
    let mut h = HashMap::new();
    for (k, v) in headers {
        h.insert(k.to_ascii_lowercase(), v.to_string());
    }
    HttpRequest {
        method: method.to_string(),
        path: path.to_string(),
        query: HashMap::new(),
        headers: h,
        body: body.to_string(),
    }
}

#[test]
fn host_and_origin_validation_blocks_csrf_and_dns_rebinding() {
    let ok = make_req("GET", "/v1/health", &[("Host", "127.0.0.1:31019")], "");
    assert!(validate_local_request(&ok, 31019).is_none());

    let ok_local = make_req("GET", "/v1/health", &[("Host", "localhost:31019")], "");
    assert!(validate_local_request(&ok_local, 31019).is_none());

    let bad_origin = make_req(
        "POST",
        "/v1/pair/request",
        &[
            ("Host", "127.0.0.1:31019"),
            ("Origin", "https://evil.example"),
        ],
        "{}",
    );
    assert_eq!(validate_local_request(&bad_origin, 31019).unwrap().0, 403);

    let bad_host = make_req(
        "GET",
        "/v1/health",
        &[("Host", "attacker.example:31019")],
        "",
    );
    assert_eq!(validate_local_request(&bad_host, 31019).unwrap().0, 403);

    let missing_host = make_req("GET", "/v1/health", &[], "");
    assert_eq!(validate_local_request(&missing_host, 31019).unwrap().0, 400);
}

#[test]
fn pairing_uses_6_digit_code_limits_queue_and_rejects_brute_force() {
    let dir = std::env::temp_dir().join(format!("karsabase_local_api_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let conn = open_and_init(&dir.join("test.db")).expect("open_and_init");

    let state = LocalApiState::default();
    let req = make_req(
        "POST",
        "/v1/pair/request",
        &[],
        r#"{"app_name":"Test Agent"}"#,
    );
    let (status, _, payload) = handle_pairing_request(&req, &state.pairings, |_| {});
    assert_eq!(status, 201);
    let request_id = payload["request_id"].as_str().unwrap().to_string();

    let pending = state.list_pending_pairings();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].code.len(), 6);

    state
        .approve_pairing(
            &conn,
            ApprovePairingInput {
                request_id: request_id.clone(),
                allowed_space_ids: vec!["*".to_string()],
                access: "read".to_string(),
                expires_in_days: None,
            },
        )
        .expect("approve");

    // 4 wrong attempts return 403 invalid pairing code; 5th invalidates the request.
    for i in 0..MAX_PAIRING_ATTEMPTS {
        let ex = make_req(
            "POST",
            "/v1/pair/exchange",
            &[],
            &format!(r#"{{"request_id":"{}","code":"000000"}}"#, request_id),
        );
        let (st, _, body) = handle_pairing_exchange(&ex, &state.pairings);
        assert_eq!(st, 403);
        if i == MAX_PAIRING_ATTEMPTS - 1 {
            assert!(body["error"].as_str().unwrap().contains("invalidated"));
        }
    }

    // Queue limit (MAX_PENDING_PAIRINGS = 10)
    for _ in 0..MAX_PENDING_PAIRINGS {
        let (st, _, _) = handle_pairing_request(&req, &state.pairings, |_| {});
        assert_eq!(st, 201);
    }
    let (st_cap, _, _) = handle_pairing_request(&req, &state.pairings, |_| {});
    assert_eq!(st_cap, 429);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn configured_port_persists_when_server_is_disabled() {
    let state = LocalApiState::default();
    assert_eq!(state.status().port, DEFAULT_LOCAL_API_PORT);
    state.set_configured_port(41234);
    let status = state.status();
    assert!(!status.enabled);
    assert_eq!(status.port, 41234);
    assert_eq!(status.address, "127.0.0.1:41234");
}

#[test]
fn read_http_request_rejects_oversized_body_with_413() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let t = thread::spawn(move || {
        let mut client = TcpStream::connect(addr).expect("connect");
        let req = format!(
            "POST /v1/pair/request HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: {}\r\n\r\n",
            MAX_BODY_BYTES + 1
        );
        client.write_all(req.as_bytes()).expect("write");
        let _ = client.flush();
    });
    let (mut server_stream, _) = listener.accept().expect("accept");
    let res = read_http_request(&mut server_stream);
    assert!(matches!(res, Err(ReadRequestError::PayloadTooLarge)));
    t.join().expect("join");
}

#[test]
fn read_http_request_rejects_duplicate_content_length_and_transfer_encoding() {
    fn send_raw(raw: &'static str) -> Result<HttpRequest, ReadRequestError> {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
        let addr = listener.local_addr().expect("addr");
        let t = thread::spawn(move || {
            let mut client = TcpStream::connect(addr).expect("connect");
            client.write_all(raw.as_bytes()).expect("write");
            let _ = client.flush();
        });
        let (mut server_stream, _) = listener.accept().expect("accept");
        let res = read_http_request(&mut server_stream);
        t.join().expect("join");
        res
    }

    let dup_cl = send_raw(
        "POST /v1/pair/request HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 2\r\nContent-Length: 4\r\n\r\n{}",
    );
    assert!(matches!(dup_cl, Err(ReadRequestError::BadRequest(_))));

    let bad_cl = send_raw(
        "POST /v1/pair/request HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: abc\r\n\r\n",
    );
    assert!(matches!(bad_cl, Err(ReadRequestError::BadRequest(_))));

    let te = send_raw(
        "POST /v1/pair/request HTTP/1.1\r\nHost: 127.0.0.1\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n",
    );
    assert!(matches!(te, Err(ReadRequestError::NotImplemented(_))));
}

#[test]
fn auth_failure_limiter_blocks_and_recovers() {
    let mut limiter = AuthFailureLimiter::default();
    let now = 1_000;
    let token = "token-a";
    for _ in 0..MAX_AUTH_FAILURES - 1 {
        limiter.record_failure(token, now);
    }
    assert!(limiter.retry_after(token, now).is_none());
    limiter.record_failure(token, now);
    assert_eq!(limiter.retry_after(token, now), Some(AUTH_LOCKOUT_SECS));
    assert_eq!(limiter.retry_after(token, now + AUTH_LOCKOUT_SECS), None);

    // A successful auth clears accumulated failures for that token.
    let mut limiter = AuthFailureLimiter::default();
    for _ in 0..MAX_AUTH_FAILURES / 2 {
        limiter.record_failure(token, now);
    }
    limiter.record_success(token);
    for _ in 0..MAX_AUTH_FAILURES - 1 {
        limiter.record_failure(token, now);
    }
    assert!(limiter.retry_after(token, now).is_none());

    // A different token is not locked out by failures on the first token.
    for _ in 0..MAX_AUTH_FAILURES {
        limiter.record_failure("token-b", now);
    }
    assert_eq!(limiter.retry_after("token-b", now), Some(AUTH_LOCKOUT_SECS));
    assert!(limiter.retry_after(token, now).is_none());
}

#[test]
fn json_response_includes_security_headers_and_retry_after() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let server = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        write_json_response_with_headers(
            &mut stream,
            429,
            "Too Many Requests",
            serde_json::json!({ "error": "slow down" }),
            &[("Retry-After", "30")],
        );
    });
    let mut client = TcpStream::connect(addr).expect("connect");
    let mut response = String::new();
    client.read_to_string(&mut response).expect("read response");
    server.join().expect("join");
    assert!(response.starts_with("HTTP/1.1 429 Too Many Requests"));
    assert!(response.contains("Content-Type: application/json; charset=utf-8"));
    assert!(response.contains("X-Content-Type-Options: nosniff"));
    assert!(response.contains("Cache-Control: no-store"));
    assert!(response.contains("Retry-After: 30"));
}

#[test]
fn bearer_parser_distinguishes_missing_unsupported_and_empty() {
    let missing = make_req("GET", "/v1/spaces", &[], "");
    assert_eq!(parse_bearer_token(&missing), Err(AuthHeaderError::Missing));

    let basic = make_req("GET", "/v1/spaces", &[("Authorization", "Basic abc")], "");
    assert_eq!(
        parse_bearer_token(&basic),
        Err(AuthHeaderError::UnsupportedScheme)
    );

    let empty = make_req("GET", "/v1/spaces", &[("Authorization", "Bearer   ")], "");
    assert_eq!(parse_bearer_token(&empty), Err(AuthHeaderError::EmptyToken));

    let ok = make_req(
        "GET",
        "/v1/spaces",
        &[("Authorization", "bearer   krt_abc  ")],
        "",
    );
    assert_eq!(parse_bearer_token(&ok), Ok("krt_abc"));
}

#[test]
fn manifest_endpoints_match_route_table_and_errors_are_structured() {
    let sample = "00000000-0000-4000-8000-000000000000";
    for (method, template) in docs::ENDPOINTS {
        let path = template
            .replace("{space_id}", sample)
            .replace("{object_id}", sample);
        let req = make_req(method, &path, &[], "");
        assert!(
            check_route(&req).is_ok(),
            "manifest endpoint not routed: {} {}",
            method,
            template
        );
    }
    let manifest = docs::api_index();
    assert_eq!(
        manifest["endpoints"].as_array().map(|a| a.len()),
        Some(docs::ENDPOINTS.len())
    );
    assert_eq!(manifest["auth"]["type"], "bearer");
    assert_eq!(docs::health_payload()["docs"], "/v1");
    assert_eq!(docs::health_payload()["api_version"], "v1");

    let wrong_method = make_req("POST", "/v1/health", &[], "");
    let err = check_route(&wrong_method).expect_err("wrong method should fail");
    assert_eq!(err.status, 405);
    assert_eq!(err.payload()["code"], "method_not_allowed");
    assert_eq!(
        err.headers
            .iter()
            .find(|(k, _)| *k == "Allow")
            .map(|(_, v)| v.as_str()),
        Some("GET, HEAD")
    );

    let unknown = make_req("GET", "/v1/nope", &[], "");
    let err = check_route(&unknown).expect_err("unknown route should fail");
    assert_eq!(err.status, 404);
    assert_eq!(err.payload()["code"], "route_not_found");

    let allow_err = RouteError::method_not_allowed(&["GET", "HEAD"]);
    assert_eq!(
        allow_err.payload()["error"],
        "method not allowed for this path"
    );
}

#[test]
fn origin_error_has_machine_readable_code_and_hint() {
    let req = make_req(
        "GET",
        "/v1/health",
        &[
            ("Host", "127.0.0.1:31019"),
            ("Origin", "http://127.0.0.1:31019"),
        ],
        "",
    );
    let (status, _, payload) = validate_local_request(&req, 31019).expect("origin rejected");
    assert_eq!(status, 403);
    assert_eq!(payload["code"], "origin_not_allowed");
    assert!(payload["hint"].as_str().unwrap().contains("non-browser"));
}

#[test]
fn agent_ops_validate_resources_queries_and_enrich_payloads() {
    let dir = std::env::temp_dir().join(format!("karsabase_agent_ops_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let mut conn = open_and_init(&dir.join("test.db")).expect("open_and_init");

    let spaces = list_accessible_spaces(&conn, None).expect("list spaces");
    let space_id = spaces[0].id.clone();

    let doc = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Test Doc".to_string(),
            folder_path: Some("Agent Test Folder".to_string()),
            markdown: Some("# Heading\n\nBody text".to_string()),
            type_key: None,
            properties: None,
        },
    )
    .expect("create doc");
    let board = create_board_op(
        &conn,
        None,
        CreateBoardParams {
            space_id: space_id.clone(),
            title: "Test Board".to_string(),
            folder_path: None,
        },
    )
    .expect("create board");

    // Payload enrichment + frontmatter split.
    let payload = get_document_payload(&conn, None, &doc.id).expect("payload");
    assert_eq!(payload["object"]["type_key"], "spec");
    assert_eq!(payload["object"]["type_name"], "Spec");
    assert_eq!(payload["object"]["layout"], "document");
    assert!(payload["body_markdown"]
        .as_str()
        .unwrap()
        .contains("Body text"));
    assert!(!payload["body_markdown"]
        .as_str()
        .unwrap()
        .contains("title:"));
    assert!(payload["frontmatter_raw"]
        .as_str()
        .unwrap()
        .contains("title:"));
    assert!(!payload["blocks"].as_array().unwrap().is_empty());
    assert!(payload["property_values"].is_array());
    assert!(payload.get("cover").is_none());

    // UUID validation / normalization / missing resources.
    let normalized =
        get_document_payload(&conn, None, &doc.id.to_uppercase()).expect("uppercase uuid");
    assert_eq!(normalized["object"]["title"], "Test Doc");
    let err = get_document_payload(&conn, None, "not-a-uuid").expect_err("invalid uuid");
    assert_eq!(err.code(), "invalid_uuid");
    assert_eq!(err.http_status().0, 400);
    let missing_id = Uuid::new_v4().to_string();
    let err = get_document_payload(&conn, None, &missing_id).expect_err("missing object");
    assert_eq!(err.code(), "object_not_found");
    assert_eq!(err.http_status().0, 404);
    let err =
        list_space_objects(&conn, None, &missing_id, None, None, None).expect_err("missing space");
    assert_eq!(err.code(), "space_not_found");
    assert_eq!(err.http_status().0, 404);
    let err = list_space_objects(&conn, None, &space_id, Some("bogus"), None, None)
        .expect_err("invalid kind");
    assert_eq!(err.code(), "invalid_query");
    assert!(err.hint().is_some());

    // Board vs non-board.
    let err = inspect_board_op(&conn, None, &doc.id).expect_err("doc is not a board");
    assert_eq!(err.code(), "not_a_board");
    assert_eq!(err.http_status().0, 400);
    let (_, board_payload) = inspect_board_op(&conn, None, &board.id).expect("board inspect");
    assert_eq!(board_payload["layout"], "board");
    assert_eq!(board_payload["object_id"], board.id);
    assert_eq!(board_payload["title"], "Test Board");

    // List objects: canonical fields, filters, pagination metadata.
    let page = list_space_objects_page(
        &conn,
        None,
        ListObjectsParams {
            space_id: &space_id,
            kind: Some("doc"),
            folder_path: Some("Agent Test Folder"),
            type_key: None,
            type_id: None,
            limit: Some(1),
            offset: Some(0),
        },
    )
    .expect("objects page");
    assert_eq!(page["total"], 1);
    assert_eq!(page["limit"], 1);
    assert_eq!(page["has_more"], false);
    let object = &page["objects"][0];
    assert_eq!(object["id"], doc.id);
    assert_eq!(object["object_id"], doc.id);
    assert_eq!(object["space_id"], space_id);
    assert_eq!(object["type_key"], "spec");
    assert_eq!(object["type_name"], "Spec");
    assert_eq!(object["layout"], "document");
    assert!(object["created_at"].is_i64());
    let err = list_space_objects_page(
        &conn,
        None,
        ListObjectsParams {
            space_id: &space_id,
            kind: None,
            folder_path: None,
            type_key: None,
            type_id: None,
            limit: Some(0),
            offset: None,
        },
    )
    .expect_err("invalid limit");
    assert_eq!(err.code(), "invalid_query");
    let err = list_space_objects_page(
        &conn,
        None,
        ListObjectsParams {
            space_id: &space_id,
            kind: None,
            folder_path: None,
            type_key: None,
            type_id: Some("not-a-uuid"),
            limit: None,
            offset: None,
        },
    )
    .expect_err("invalid type_id");
    assert_eq!(err.code(), "invalid_uuid");

    let types = list_space_types(&conn, None, &space_id).expect("types");
    assert!(types
        .iter()
        .any(|t| t["key"] == "spec" && t["layout"] == "document"));
    assert!(types
        .iter()
        .any(|t| t["key"] == "board" && t["layout"] == "board"));

    // Search: q required for page endpoint, strict limit, enriched result fields, has_more.
    let err =
        search_space_objects_page(&conn, None, &space_id, "  ", None).expect_err("missing query");
    assert_eq!(err.code(), "missing_query");
    let err = search_space_objects_page(&conn, None, &space_id, "Test", Some(0))
        .expect_err("invalid limit");
    assert_eq!(err.code(), "invalid_limit");
    let results =
        search_space_objects_page(&conn, None, &space_id, "Test", Some(1)).expect("search");
    assert_eq!(results["limit"], 1);
    assert_eq!(results["query"], "Test");
    let arr = results["results"].as_array().expect("results array");
    assert_eq!(arr.len(), 1);
    assert!(arr[0]["id"].is_string());
    assert_eq!(arr[0]["id"], arr[0]["object_id"]);
    assert_eq!(arr[0]["space_id"], space_id);
    assert!(arr[0]["type_key"].is_string());
    assert!(arr[0]["layout"].is_string());
    assert!(results["has_more"].is_boolean());
    // Legacy array shape stays available for MCP/CLI callers.
    let legacy = search_space_objects(&conn, None, &space_id, "", None).expect("legacy search");
    assert!(legacy.is_array());

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pairing_app_name_is_sanitized() {
    assert_eq!(sanitize_app_name("  Evil\nAgent\t "), "Evil Agent");
    assert_eq!(sanitize_app_name("   "), "AI Agent");
    assert_eq!(sanitize_app_name(&"a".repeat(100)).chars().count(), 64);
}

#[test]
fn pair_request_uses_sanitized_app_name() {
    let state = LocalApiState::default();
    let req = make_req(
        "POST",
        "/v1/pair/request",
        &[],
        r#"{"app_name":"  Bad\nName\u0000Here  "}"#,
    );
    let (status, _, _) = handle_pairing_request(&req, &state.pairings, |_| {});
    assert_eq!(status, 201);
    let pending = state.list_pending_pairings();
    assert_eq!(pending[0].app_name, "Bad Name Here");
}

#[test]
fn read_http_request_rejects_excessive_headers() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let t = thread::spawn(move || {
        let mut client = TcpStream::connect(addr).expect("connect");
        let mut raw = String::from("GET /v1/health HTTP/1.1\r\nHost: 127.0.0.1\r\n");
        for i in 0..70 {
            raw.push_str(&format!("X-Test-{}: value\r\n", i));
        }
        raw.push_str("\r\n");
        client.write_all(raw.as_bytes()).expect("write");
        let _ = client.flush();
    });
    let (mut server_stream, _) = listener.accept().expect("accept");
    let res = read_http_request(&mut server_stream);
    assert!(matches!(res, Err(ReadRequestError::HeadersTooLarge)));
    t.join().expect("join");
}

#[test]
fn agent_ops_schema_typed_create_and_property_validation() {
    let dir = std::env::temp_dir().join(format!("karsabase_schema_ops_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let mut conn = open_and_init(&dir.join("test.db")).expect("open_and_init");
    let spaces = list_accessible_spaces(&conn, None).expect("spaces");
    let space_id = spaces[0].id.clone();

    let schema = get_space_schema(&conn, None, &space_id).expect("schema");
    let task_type = schema["object_types"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["key"] == "task")
        .expect("task type exists");
    assert!(task_type["default_property_keys"]
        .as_array()
        .unwrap()
        .iter()
        .any(|k| k == "status"));

    // Invalid select option MUST fail before creating any orphan object.
    let before_count = list_space_objects(&conn, None, &space_id, Some("doc"), None, Some("task"))
        .expect("list before")
        .len();
    let bad_props = serde_json::json!({ "status": "NotAStatus" })
        .as_object()
        .unwrap()
        .clone();
    let err = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Orphan Guard".to_string(),
            folder_path: None,
            markdown: None,
            type_key: Some("task".to_string()),
            properties: Some(bad_props),
        },
    )
    .unwrap_err();
    assert_eq!(err.code(), "invalid_property_value");
    let after_err_count =
        list_space_objects(&conn, None, &space_id, Some("doc"), None, Some("task"))
            .expect("list after err")
            .len();
    assert_eq!(before_count, after_err_count);

    // Reject board type on create_document.
    let board_err = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Wrong Kind".to_string(),
            folder_path: None,
            markdown: None,
            type_key: Some("board".to_string()),
            properties: None,
        },
    )
    .unwrap_err();
    assert_eq!(board_err.code(), "invalid_type");

    // Valid typed creation with properties.
    let create_props = serde_json::json!({
        "status": "Ready",
        "priority": "High",
        "phase": "Phase 1 · Foundation"
    })
    .as_object()
    .unwrap()
    .clone();
    let created = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Ship P0 Fixes".to_string(),
            folder_path: Some("tasks".to_string()),
            markdown: Some("## Checklist\n- [ ] Verify MCP".to_string()),
            type_key: Some("task".to_string()),
            properties: Some(create_props),
        },
    )
    .expect("create task");
    let doc = get_document_payload(&conn, None, &created.id).expect("get task");
    assert_eq!(doc["object"]["type_key"], "task");
    assert_eq!(doc["properties"]["status"], "Ready");
    assert_eq!(doc["properties"]["priority"], "High");
    assert_eq!(doc["properties"]["phase"], "Phase 1 · Foundation");

    // Update properties only & clear phase with null.
    let update_props = serde_json::json!({
        "status": "Done",
        "phase": null
    })
    .as_object()
    .unwrap()
    .clone();
    update_document_op(
        &mut conn,
        None,
        UpdateDocParams {
            object_id: created.id.clone(),
            title: None,
            markdown: None,
            edits: None,
            append_markdown: None,
            folder_path: None,
            expected_hash: None,
            type_key: None,
            properties: Some(update_props),
        },
    )
    .expect("update task props");
    let updated_doc = get_document_payload(&conn, None, &created.id).expect("get updated task");
    assert_eq!(updated_doc["properties"]["status"], "Done");
    assert_eq!(updated_doc["properties"]["priority"], "High");
    assert!(updated_doc["properties"].get("phase").is_none());

    // POC-005: duplicate display name exposes used_by_type_keys and sibling hint.
    let budget_type = crate::db::create_object_type(
        &conn,
        crate::db::CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("budget_request".to_string()),
            name: "Budget Request".to_string(),
            icon: None,
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .expect("create budget type");
    let status2 = crate::db::create_property_def(
        &conn,
        crate::db::CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: None,
            name: "Status".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Draft","Approved"]"#.to_string()),
            attach_to_type_id: Some(budget_type.id),
        },
    )
    .expect("create second status");
    assert_eq!(status2.key, "status_2");

    let schema2 = get_space_schema(&conn, None, &space_id).expect("schema2");
    let props2 = schema2["properties"].as_array().unwrap();
    let task_status = props2.iter().find(|p| p["key"] == "status").unwrap();
    let budget_status = props2.iter().find(|p| p["key"] == "status_2").unwrap();
    assert!(task_status["used_by_type_keys"]
        .as_array()
        .unwrap()
        .iter()
        .any(|k| k == "task"));
    assert!(budget_status["used_by_type_keys"]
        .as_array()
        .unwrap()
        .iter()
        .any(|k| k == "budget_request"));

    let sibling_err = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Hint Check".to_string(),
            folder_path: None,
            markdown: None,
            type_key: Some("budget_request".to_string()),
            properties: Some(
                serde_json::json!({ "status": "Approved" })
                    .as_object()
                    .unwrap()
                    .clone(),
            ),
        },
    )
    .unwrap_err();
    assert_eq!(sibling_err.code(), "invalid_property_value");
    assert!(sibling_err.hint().unwrap_or("").contains("status_2"));

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn token_efficient_doc_payload_and_edits() {
    use crate::agent_ops::{
        get_document_payload_with_options, get_document_raw_markdown, DocumentPayloadOptions,
        TextEdit,
    };

    let dir = std::env::temp_dir().join(format!("karsabase_token_opt_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let mut conn = open_and_init(&dir.join("test.db")).expect("open_and_init");
    let spaces = list_accessible_spaces(&conn, None).expect("list spaces");
    let space_id = spaces[0].id.clone();

    let created = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Harness Note".to_string(),
            folder_path: None,
            markdown: Some("Hello world\n\nSection A".to_string()),
            type_key: None,
            properties: None,
        },
    )
    .expect("create doc");

    // Compact payload omits heavy/duplicate fields by default.
    let compact = get_document_payload_with_options(
        &conn,
        None,
        &created.id,
        DocumentPayloadOptions::default(),
    )
    .expect("compact payload");
    assert!(compact.get("object").is_some());
    assert!(compact.get("markdown").is_some());
    assert!(compact.get("properties").is_some());
    assert!(compact.get("file_hash").is_some());
    assert!(compact.get("blocks").is_none());
    assert!(compact.get("body_markdown").is_none());
    assert!(compact.get("frontmatter_raw").is_none());
    assert!(compact.get("property_values").is_none());
    assert!(compact.get("backlinks").is_none());
    assert!(compact["object"]["file_path"].is_null());

    // Include selectively.
    let with_blocks = get_document_payload_with_options(
        &conn,
        None,
        &created.id,
        DocumentPayloadOptions {
            include_blocks: true,
            ..Default::default()
        },
    )
    .expect("with blocks");
    assert!(with_blocks.get("blocks").is_some());
    assert!(with_blocks.get("backlinks").is_none());

    // Targeted edit + append succeeds.
    update_document_op(
        &mut conn,
        None,
        UpdateDocParams {
            object_id: created.id.clone(),
            title: None,
            markdown: None,
            edits: Some(vec![TextEdit {
                old_text: "Section A".to_string(),
                new_text: "Section A (updated)".to_string(),
                replace_all: false,
            }]),
            append_markdown: Some("\n## Added\nDone".to_string()),
            folder_path: None,
            expected_hash: None,
            type_key: None,
            properties: None,
        },
    )
    .expect("targeted edit");

    let (_, raw_md, _, _) =
        get_document_raw_markdown(&conn, None, &created.id).expect("raw markdown");
    assert!(raw_md.contains("Section A (updated)"));
    assert!(raw_md.contains("## Added"));

    // Missing old_text yields conflict error.
    let err = update_document_op(
        &mut conn,
        None,
        UpdateDocParams {
            object_id: created.id.clone(),
            title: None,
            markdown: None,
            edits: Some(vec![TextEdit {
                old_text: "DOES_NOT_EXIST".to_string(),
                new_text: "x".to_string(),
                replace_all: false,
            }]),
            append_markdown: None,
            folder_path: None,
            expected_hash: None,
            type_key: None,
            properties: None,
        },
    )
    .expect_err("edit not found");
    assert_eq!(err.code(), "edit_not_found");

    // Combining full markdown with edits yields bad request.
    let err2 = update_document_op(
        &mut conn,
        None,
        UpdateDocParams {
            object_id: created.id.clone(),
            title: None,
            markdown: Some("full".to_string()),
            edits: None,
            append_markdown: Some("extra".to_string()),
            folder_path: None,
            expected_hash: None,
            type_key: None,
            properties: None,
        },
    )
    .expect_err("conflicting edit fields");
    assert_eq!(err2.code(), "conflicting_edit_fields");

    // Compact API index is non-empty and much smaller than the full JSON index.
    let compact_idx = super::docs::compact_index_text();
    let full_idx_len = super::docs::api_index().to_string().len();
    assert!(compact_idx.contains("GET  /v1/spaces"));
    assert!(compact_idx.len() < full_idx_len / 2);

    let _ = std::fs::remove_dir_all(&dir);
}
