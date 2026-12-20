use serde_json::{json, Value};

/// Endpoint manifest used by `GET /v1` and verified by tests against route matching.
#[cfg(test)]
pub(super) const ENDPOINTS: &[(&str, &str)] = &[
    ("GET", "/v1"),
    ("GET", "/v1/health"),
    ("POST", "/v1/pair/request"),
    ("POST", "/v1/pair/exchange"),
    ("GET", "/v1/spaces"),
    ("GET", "/v1/spaces/{space_id}/types"),
    ("GET", "/v1/spaces/{space_id}/schema"),
    ("GET", "/v1/spaces/{space_id}/objects"),
    ("GET", "/v1/spaces/{space_id}/search"),
    ("POST", "/v1/spaces/{space_id}/documents"),
    ("POST", "/v1/spaces/{space_id}/boards"),
    ("GET", "/v1/objects/{object_id}"),
    ("PATCH", "/v1/objects/{object_id}"),
    ("DELETE", "/v1/objects/{object_id}"),
    ("GET", "/v1/boards/{object_id}"),
    ("POST", "/v1/boards/{object_id}/mutate"),
];

pub(super) fn health_payload() -> Value {
    json!({
        "status": "ok",
        "app": "karsabase",
        "version": env!("CARGO_PKG_VERSION"),
        "api_version": "v1",
        "auth": "bearer",
        "docs": "/v1",
    })
}

const API_INDEX_JSON: &str = r##"{
  "app": "karsabase",
  "api_version": "v1",
  "docs": "docs/LOCAL_API.md",
  "auth": {
    "type": "bearer",
    "header": "Authorization: Bearer <krt_...>",
    "public_endpoints": [
      "GET /v1",
      "GET /v1/health",
      "POST /v1/pair/request",
      "POST /v1/pair/exchange"
    ],
    "pairing": {
      "request": "POST /v1/pair/request {\"app_name\":\"<name>\"}",
      "approval": "user approves in karsabase Settings -> Local API and shares the 6-digit code",
      "exchange": "POST /v1/pair/exchange {\"request_id\":\"<id>\",\"code\":\"<6 digits>\"}"
    }
  },
  "client_requirements": {
    "transport": "HTTP on 127.0.0.1 (loopback only, no TLS)",
    "origin_header": "Any Origin header is rejected with 403 origin_not_allowed; use a non-browser client.",
    "host_header": "Must be 127.0.0.1:<port>, localhost:<port>, or [::1]:<port>."
  },
  "conventions": {
    "timestamps": "Unix epoch seconds",
    "ids": "UUID strings (lowercase canonical form)",
    "folder_path": "Empty string means space root.",
    "file_rel_path": "null when the object is not linked to a disk file.",
    "markdown": "GET /v1/objects/:id includes full markdown with YAML frontmatter plus body_markdown/frontmatter_raw.",
    "titles": "May be empty for untitled objects (e.g. bookmarks); inspect property_values/blocks."
  },
  "errors": {
    "format": {
      "error": "human readable string",
      "code": "stable machine readable string",
      "hint": "optional actionable string"
    },
    "common_codes": [
      "invalid_uuid", "space_not_found", "object_not_found", "not_a_board",
      "unknown_type", "invalid_type", "unknown_property", "invalid_property_value",
      "recycle_bin_unavailable",
      "invalid_query", "invalid_limit", "missing_query", "missing_title",
      "invalid_json", "missing_ops", "invalid_ops", "missing_auth",
      "unsupported_auth_scheme", "empty_auth_token", "invalid_api_key",
      "rate_limited", "route_not_found", "method_not_allowed", "internal_error"
    ]
  },
  "rate_limits": {
    "pairing_requests": "20 per minute, max 10 pending pairings",
    "auth_failures": "30 failed attempts per token per 60s -> 30s lockout with Retry-After"
  },
  "endpoints": [
    {
      "method": "GET",
      "path": "/v1",
      "auth": "none",
      "description": "This endpoint index / API manifest."
    },
    {
      "method": "GET",
      "path": "/v1/health",
      "auth": "none",
      "description": "Health/version plus auth and discovery links."
    },
    {
      "method": "POST",
      "path": "/v1/pair/request",
      "auth": "none",
      "body": {"app_name": "string"},
      "response": {"request_id": "uuid", "expires_at": "unix_seconds", "message": "string"}
    },
    {
      "method": "POST",
      "path": "/v1/pair/exchange",
      "auth": "none",
      "body": {"request_id": "uuid", "code": "6 digits"},
      "response": {"api_key": "krt_...", "key": "ApiKeyRecord"}
    },
    {
      "method": "GET",
      "path": "/v1/spaces",
      "auth": "bearer",
      "response": {"spaces": ["Space"]}
    },
    {
      "method": "GET",
      "path": "/v1/spaces/{space_id}/types",
      "auth": "bearer",
      "response": {
        "types": [
          {
            "id": "uuid",
            "space_id": "uuid",
            "key": "page",
            "name": "Page",
            "icon": "page",
            "layout": "document"
          }
        ]
      }
    },
    {
      "method": "GET",
      "path": "/v1/spaces/{space_id}/schema",
      "auth": "bearer",
      "response": {
        "space_id": "uuid",
        "object_types": [
          {
            "id": "uuid",
            "key": "task",
            "name": "Task",
            "icon": "check-square",
            "layout": "task",
            "default_property_ids": ["uuid"],
            "default_property_keys": ["status"]
          }
        ],
        "properties": [
          {
            "id": "uuid",
            "key": "status",
            "name": "Status",
            "data_type": "select",
            "options": ["Todo", "In Progress", "Done"],
            "used_by_type_keys": ["task"]
          }
        ]
      }
    },
    {
      "method": "GET",
      "path": "/v1/spaces/{space_id}/objects",
      "auth": "bearer",
      "query": {
        "kind": "all | board | doc (default all)",
        "folder_path": "exact folder path filter (empty string = root)",
        "type_key": "exact object type key filter",
        "type_id": "object type UUID filter",
        "limit": "integer 1..500 (default 100)",
        "offset": "integer >= 0 (default 0)"
      },
      "response": {
        "objects": [
          {
            "id": "uuid",
            "object_id": "uuid alias",
            "space_id": "uuid",
            "type_id": "uuid",
            "type_key": "page",
            "type_name": "Page",
            "title": "string",
            "icon": "string",
            "layout": "document | board",
            "folder_path": "string",
            "file_rel_path": "string | null",
            "is_archived": false,
            "created_at": "unix_seconds",
            "updated_at": "unix_seconds"
          }
        ],
        "total": "integer",
        "limit": "integer",
        "offset": "integer",
        "has_more": "boolean"
      }
    },
    {
      "method": "GET",
      "path": "/v1/spaces/{space_id}/search",
      "auth": "bearer",
      "query": {
        "q": "required non-empty search query",
        "limit": "integer 1..50 (default 20)"
      },
      "response": {
        "results": [
          {
            "id": "uuid",
            "object_id": "uuid alias",
            "space_id": "uuid",
            "title": "string",
            "type_id": "uuid",
            "type_key": "page",
            "type_name": "Page",
            "layout": "document | board",
            "icon": "string",
            "folder_path": "string",
            "snippet": "body text with [highlight] markers",
            "updated_at": "unix_seconds"
          }
        ],
        "limit": "integer",
        "has_more": "boolean",
        "query": "string"
      }
    },
    {
      "method": "POST",
      "path": "/v1/spaces/{space_id}/documents",
      "auth": "bearer+write",
      "body": {
        "title": "string (required)",
        "folder_path": "optional string",
        "markdown": "optional string",
        "type_key": "optional non-board object type key (defaults to 'page')",
        "properties": "optional object mapping property keys (or UUIDs) to values; null clears"
      },
      "response": {"object": "ObjectSummary + type metadata + properties"}
    },
    {
      "method": "POST",
      "path": "/v1/spaces/{space_id}/boards",
      "auth": "bearer+write",
      "body": {
        "title": "string (required)",
        "folder_path": "optional string"
      },
      "response": {"object": "ObjectSummary + type metadata"}
    },
    {
      "method": "GET",
      "path": "/v1/objects/{object_id}",
      "auth": "bearer",
      "response": {
        "object": "ObjectSummary + type_key/type_name/layout",
        "markdown": "full markdown with YAML frontmatter",
        "body_markdown": "markdown body without frontmatter",
        "frontmatter_raw": "raw frontmatter block (may be empty)",
        "has_frontmatter": "boolean",
        "cover": "string",
        "blocks": ["Block"],
        "properties": {"<property_key>": "parsed value"},
        "property_values": ["PropertyValue"],
        "backlinks": ["Backlink"],
        "file_hash": "string | null",
        "file_mtime_ms": "integer | null"
      }
    },
    {
      "method": "PATCH",
      "path": "/v1/objects/{object_id}",
      "auth": "bearer+write",
      "body": {
        "title": "optional string",
        "folder_path": "optional string",
        "markdown": "optional string",
        "type_key": "optional non-board object type key",
        "properties": "optional object mapping property keys (or UUIDs) to values; null clears",
        "expected_hash": "optional string"
      },
      "response": {"object": "ObjectSummary + type metadata + properties"}
    },
    {
      "method": "DELETE",
      "path": "/v1/objects/{object_id}",
      "auth": "bearer+write",
      "response": {"deleted": "uuid", "id": "uuid"}
    },
    {
      "method": "GET",
      "path": "/v1/boards/{object_id}",
      "auth": "bearer",
      "response": {
        "id": "uuid",
        "object_id": "uuid alias",
        "layout": "board",
        "title": "string",
        "summary": {
          "schema_version": 1,
          "cards": [],
          "edges": [],
          "groups": [],
          "object_refs": [],
          "stroke_count": 0,
          "other_count": 0
        }
      }
    },
    {
      "method": "POST",
      "path": "/v1/boards/{object_id}/mutate",
      "auth": "bearer+write",
      "body": {"ops": ["BoardMutationOp (see docs/LOCAL_API.md)"]},
      "response": {
        "id": "uuid",
        "object_id": "uuid alias",
        "updated_at": "unix_seconds",
        "element_ids": ["string"]
      }
    }
  ]
}"##;

pub(super) fn api_index() -> Value {
    let mut manifest: Value =
        serde_json::from_str(API_INDEX_JSON).expect("API index manifest must be valid JSON");
    manifest["version"] = json!(env!("CARGO_PKG_VERSION"));
    manifest
}
