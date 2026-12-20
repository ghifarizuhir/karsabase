use super::*;
use crate::agent_ops::{create_document_op, AgentOpErrorKind, CreateDocParams};
use crate::auth::{create_api_key, verify_api_key, CreateApiKeyInput, ACCESS_READ};
use crate::vault::{atomic_write_text, content_hash_hex, fnv1a_hex, stored_hash_matches};
use rusqlite::params;

#[test]
fn audit_log_records_lists_filters_prunes_and_clears() {
    let conn = setup_test_db();
    let now = now_epoch_secs();

    // Entry outside the retention window is pruned by the next insert.
    conn.execute(
        "INSERT INTO audit_log (id, ts, actor_kind, actor_id, actor_name, action, space_id, object_id, result, detail_json)
         VALUES ('old-retention', ?1, 'local', NULL, NULL, 'test.old', NULL, NULL, 'ok', '{}')",
        params![now - AUDIT_RETENTION_SECS - 60],
    )
    .expect("insert old audit row");
    let fresh = NewAuditLog::new("local", "test.new", "ok");
    record_audit(&conn, &fresh).expect("record audit");
    let listed = list_audit_log(&conn, Some(10), None).expect("list audit");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].action, "test.new");

    // Limit clamps output to the newest rows.
    for i in 0..4 {
        let mut entry = NewAuditLog::new("local", &format!("test.bulk.{}", i), "ok");
        entry.detail = serde_json::json!({"index": i});
        record_audit(&conn, &entry).expect("record bulk audit");
    }
    let limited = list_audit_log(&conn, Some(2), None).expect("limited audit");
    assert_eq!(limited.len(), 2);

    // before_ts pagination only returns older entries.
    conn.execute(
        "INSERT INTO audit_log (id, ts, actor_kind, actor_id, actor_name, action, space_id, object_id, result, detail_json)
         VALUES ('older', ?1, 'local', NULL, NULL, 'test.older', NULL, NULL, 'ok', '{}')",
        params![now - 100],
    )
    .expect("insert older audit row");
    let older = list_audit_log(&conn, Some(10), Some(now - 50)).expect("list older audit");
    assert_eq!(older.len(), 1);
    assert_eq!(older[0].action, "test.older");

    let cleared = clear_audit_log(&conn).expect("clear audit");
    assert!(cleared > 0);
    assert!(list_audit_log(&conn, Some(10), None)
        .expect("list empty")
        .is_empty());
}

#[test]
fn agent_ops_mutations_write_audit_entries_without_secrets() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let space_id = snapshot.spaces[0].id.clone();

    let created_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "Audit Agent".to_string(),
            allowed_space_ids: vec![space_id.clone()],
            access: ACCESS_READ.to_string(),
            expires_in_days: None,
        },
    )
    .expect("create key");
    let access = verify_api_key(&conn, &created_key.plaintext_key).expect("verify key");

    let denied = create_document_op(
        &mut conn,
        Some(&access),
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Denied".to_string(),
            folder_path: None,
            markdown: None,
            type_key: None,
            properties: None,
        },
    )
    .expect_err("read-only key must be denied");
    assert!(matches!(denied.kind(), AgentOpErrorKind::Forbidden));

    let entries = list_audit_log(&conn, Some(20), None).expect("list audit");
    let denied_entry = entries
        .iter()
        .find(|e| e.action == "doc.create" && e.result == "denied")
        .expect("denied audit entry");
    assert_eq!(denied_entry.actor_kind, "api_key");
    assert_eq!(
        denied_entry.actor_id.as_deref(),
        Some(created_key.key.id.as_str())
    );
    assert_eq!(denied_entry.actor_name.as_deref(), Some("Audit Agent"));
    assert_eq!(denied_entry.space_id.as_deref(), Some(space_id.as_str()));
    let detail = denied_entry.detail.to_string();
    assert!(!detail.contains(&created_key.plaintext_key));
    assert!(!detail.contains("krt_"));

    let created = create_document_op(
        &mut conn,
        None,
        CreateDocParams {
            space_id: space_id.clone(),
            title: "Allowed".to_string(),
            folder_path: None,
            markdown: None,
            type_key: None,
            properties: None,
        },
    )
    .expect("local create succeeds");
    let entries = list_audit_log(&conn, Some(20), None).expect("list audit after local op");
    let ok_entry = entries
        .iter()
        .find(|e| e.action == "doc.create" && e.result == "ok")
        .expect("ok audit entry");
    assert_eq!(ok_entry.actor_kind, "local");
    assert_eq!(ok_entry.object_id.as_deref(), Some(created.id.as_str()));
    assert_eq!(ok_entry.space_id.as_deref(), Some(space_id.as_str()));
}

#[test]
fn audit_cursor_pagination_keeps_same_second_entries() {
    let conn = setup_test_db();
    for i in 0..5 {
        let mut entry = NewAuditLog::new("local", &format!("test.page.{}", i), "ok");
        entry.detail = serde_json::json!({ "index": i });
        record_audit(&conn, &entry).expect("record page audit");
    }

    let mut collected: Vec<String> = Vec::new();
    let mut before_ts: Option<i64> = None;
    let mut before_id: Option<String> = None;
    loop {
        let page = list_audit_log_filtered(
            &conn,
            &AuditLogFilter {
                limit: Some(2),
                before_ts,
                before_id: before_id.clone(),
                ..AuditLogFilter::default()
            },
        )
        .expect("list page");
        if page.is_empty() {
            break;
        }
        let last = page.last().expect("last entry").clone();
        for entry in &page {
            assert!(
                !collected.contains(&entry.id),
                "entry returned twice across pages"
            );
            collected.push(entry.id.clone());
        }
        before_ts = Some(last.ts);
        before_id = Some(last.id);
        if page.len() < 2 {
            break;
        }
    }
    assert_eq!(collected.len(), 5);
}

#[test]
fn audit_filter_prefix_result_and_export_formats() {
    let conn = setup_test_db();
    let mut ok = NewAuditLog::new("local", "doc.create", "ok");
    ok.detail = serde_json::json!({ "title": "hello, \"world\"\nline2" });
    record_audit(&conn, &ok).expect("record ok");
    record_audit(&conn, &NewAuditLog::new("local", "doc.update", "error")).expect("record error");
    record_audit(&conn, &NewAuditLog::new("anonymous", "auth.fail", "denied"))
        .expect("record denied");

    let docs = list_audit_log_filtered(
        &conn,
        &AuditLogFilter {
            action_prefix: Some("doc.".to_string()),
            ..AuditLogFilter::default()
        },
    )
    .expect("filter prefix");
    assert_eq!(docs.len(), 2);

    let denied_auth = list_audit_log_filtered(
        &conn,
        &AuditLogFilter {
            action_prefix: Some("auth.".to_string()),
            result: Some("denied".to_string()),
            ..AuditLogFilter::default()
        },
    )
    .expect("filter result");
    assert_eq!(denied_auth.len(), 1);
    assert_eq!(denied_auth[0].action, "auth.fail");

    let invalid = list_audit_log_filtered(
        &conn,
        &AuditLogFilter {
            result: Some("bogus".to_string()),
            ..AuditLogFilter::default()
        },
    );
    assert!(invalid.is_err());

    let json = export_audit_log(&conn, "json", Some("doc."), None).expect("export json");
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("valid json export");
    assert_eq!(parsed.as_array().map(|a| a.len()), Some(2));

    let csv = export_audit_log(&conn, "csv", Some("doc."), None).expect("export csv");
    assert!(csv.starts_with(
        "id,ts,actor_kind,actor_id,actor_name,action,space_id,object_id,result,detail_json\n"
    ));
    assert!(csv.contains("doc.create"));
    assert!(csv.contains("\"\"title\"\""));
    assert!(csv.contains("line2"));
    assert!(!csv.contains("auth.fail"));

    assert!(export_audit_log(&conn, "xml", None, None).is_err());
}

#[test]
fn local_event_helper_records_actor_and_never_secret() {
    let conn = setup_test_db();
    record_local_event(
        &conn,
        "apikey.create",
        "ok",
        Some("key-id"),
        Some("Claude Code"),
        serde_json::json!({ "prefix": "krt_abc...1234", "access": "read" }),
    )
    .expect("record local event");
    let entries = list_audit_log(&conn, Some(10), None).expect("list audit");
    let entry = entries
        .iter()
        .find(|e| e.action == "apikey.create")
        .expect("apikey audit entry");
    assert_eq!(entry.actor_kind, "local");
    assert_eq!(entry.actor_id.as_deref(), Some("key-id"));
    assert_eq!(entry.actor_name.as_deref(), Some("Claude Code"));
    assert_eq!(entry.result, "ok");
    assert_eq!(entry.detail["prefix"], "krt_abc...1234");
    let serialized = serde_json::to_string(entry).expect("serialize entry");
    assert!(!serialized.contains("plaintext_key"));
}

#[test]
fn content_hash_is_sha256_with_legacy_fnv_fallback() {
    let bytes = b"hello karsabase";
    let sha = content_hash_hex(bytes);
    assert_eq!(sha.len(), 64);
    assert!(stored_hash_matches(&sha, bytes));
    let legacy = fnv1a_hex(bytes);
    assert_eq!(legacy.len(), 16);
    assert!(stored_hash_matches(&legacy, bytes));
    assert!(!stored_hash_matches(&sha, b"different"));
    assert!(!stored_hash_matches(&legacy, b"different"));

    let dir = std::env::temp_dir().join(format!("karsabase_hash_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let target = dir.join("note.md");
    let (_, hash) = atomic_write_text(&target, "body").expect("atomic write");
    assert_eq!(hash, content_hash_hex(b"body"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn atomic_write_jailed_writes_inside_root_and_rejects_escapes() {
    let dir = std::env::temp_dir().join(format!("karsabase_jail_write_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create root");
    let (mtime, hash) = crate::vault::atomic_write_jailed(&dir, "notes/hello.md", "hi")
        .expect("jailed write inside root");
    assert_eq!(hash, content_hash_hex(b"hi"));
    assert!(mtime > 0);
    assert_eq!(
        std::fs::read_to_string(dir.join("notes/hello.md")).expect("read written"),
        "hi"
    );
    assert!(crate::vault::atomic_write_jailed(&dir, "../escape.md", "x").is_err());
    assert!(crate::vault::atomic_write_jailed(&dir, "/abs.md", "x").is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[cfg(unix)]
#[test]
fn jailed_path_rejects_symlink_components() {
    use std::os::unix::fs::symlink;
    let base = std::env::temp_dir().join(format!("karsabase_jail_symlink_{}", Uuid::new_v4()));
    let root = base.join("root");
    let outside = base.join("outside");
    std::fs::create_dir_all(&root).expect("create root");
    std::fs::create_dir_all(&outside).expect("create outside");
    std::fs::write(outside.join("secret.md"), "secret").expect("write outside");
    symlink(&outside, root.join("link_dir")).expect("symlink dir");
    symlink(outside.join("secret.md"), root.join("link.md")).expect("symlink file");

    assert!(crate::vault::resolve_jailed_vault_file(&root, "link_dir/secret.md").is_err());
    assert!(crate::vault::resolve_jailed_vault_file(&root, "link.md").is_err());
    assert!(crate::vault::atomic_write_jailed(&root, "link_dir/new.md", "x").is_err());
    assert!(crate::vault::atomic_write_jailed(&root, "link.md", "x").is_err());
    assert!(crate::vault::atomic_write_jailed(&root, "ok.md", "ok").is_ok());
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn secret_file_permission_restriction_succeeds() {
    let dir = std::env::temp_dir().join(format!("karsabase_secret_test_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create dir");
    let target = dir.join("secret.json");
    crate::vault::atomic_write_secret_text(&target, r#"{"api_key":"krt_test"}"#)
        .expect("atomic secret write should restrict permissions");
    let content = std::fs::read_to_string(&target).expect("read secret");
    assert!(content.contains("krt_test"));
    let _ = std::fs::remove_dir_all(&dir);
}
