use super::*;

#[test]
fn markdown_export_and_import_roundtrip_blocks_and_fts() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let spec_type = snapshot
        .object_types
        .iter()
        .find(|t| t.key == "spec")
        .expect("spec type");

    let md = "---\ntitle: \"Ignored\"\n---\n# Main Title\n\nIntro paragraph with UniqueMdToken\n\n- [x] Done task\n- [ ] Open task\n- Bullet item\n> Inspiring quote\n---\n```rust\nfn main() {}\n```\n";

    let imported = import_markdown_object(
        &mut conn,
        ImportMarkdownInput {
            space_id: snapshot.active_space_id.clone(),
            type_id: spec_type.id.clone(),
            title: "Imported Spec".to_string(),
            markdown: md.to_string(),
        },
    )
    .expect("import markdown");

    assert_eq!(imported.object.title, "Imported Spec");
    assert_eq!(imported.blocks.len(), 8);
    assert_eq!(imported.blocks[0].block_type, "heading_1");
    assert_eq!(imported.blocks[1].block_type, "paragraph");
    assert_eq!(imported.blocks[2].block_type, "todo");
    assert!(imported.blocks[2].props_json.contains("true"));
    assert_eq!(imported.blocks[3].block_type, "todo");
    assert!(imported.blocks[3].props_json.contains("false"));
    assert_eq!(imported.blocks[4].block_type, "bullet_list");
    assert_eq!(imported.blocks[5].block_type, "quote");
    assert_eq!(imported.blocks[6].block_type, "divider");
    assert_eq!(imported.blocks[7].block_type, "code");

    let hits = search_objects(&conn, &snapshot.active_space_id, "UniqueMdToken", None)
        .expect("search imported");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].object_id, imported.object.id);

    let exported = export_object_markdown(&conn, &imported.object.id).expect("export md");
    assert!(exported.contains("title: \"Imported Spec\""));
    assert!(exported.contains("# Main Title"));
    assert!(exported.contains("- [x] Done task"));
    assert!(exported.contains("- [ ] Open task"));
    assert!(exported.contains("> Inspiring quote"));
    assert!(exported.contains("```rust"));
}

#[test]
fn markdown_table_and_numbered_list_roundtrip_and_fts() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let spec_type = snapshot
        .object_types
        .iter()
        .find(|t| t.key == "spec")
        .expect("spec type");

    let md = "1. First step\n2. Second step\n\n| Feature | Syntax | Notes |\n| --- | :---: | ---: |\n| Table | `\\| ... \\|` | Contains TableCellSearchToken |\n| List | `1. Item` | Ordered |\n";

    let imported = import_markdown_object(
        &mut conn,
        ImportMarkdownInput {
            space_id: snapshot.active_space_id.clone(),
            type_id: spec_type.id.clone(),
            title: "Table Test".to_string(),
            markdown: md.to_string(),
        },
    )
    .expect("import table md");

    assert_eq!(imported.blocks.len(), 3);
    assert_eq!(imported.blocks[0].block_type, "numbered_list");
    assert_eq!(imported.blocks[1].block_type, "numbered_list");
    assert_eq!(imported.blocks[2].block_type, "table");

    let props: serde_json::Value =
        serde_json::from_str(&imported.blocks[2].props_json).expect("parse table props");
    assert_eq!(
        props["headers"],
        serde_json::json!(["Feature", "Syntax", "Notes"])
    );
    assert_eq!(props["rows"][0][1], serde_json::json!("`| ... |`"));
    assert_eq!(
        props["rows"][0][2],
        serde_json::json!("Contains TableCellSearchToken")
    );

    let hits = search_objects(
        &conn,
        &snapshot.active_space_id,
        "TableCellSearchToken",
        None,
    )
    .expect("search table cell");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].object_id, imported.object.id);

    let exported = export_object_markdown(&conn, &imported.object.id).expect("export md");
    assert!(exported.contains("1. First step\n2. Second step"));
    assert!(exported.contains("| Feature | Syntax | Notes |"));
    assert!(exported.contains("| --- | --- | --- |"));
    assert!(exported.contains(r"| Table | `\| ... \|` | Contains TableCellSearchToken |"));
}

#[test]
fn import_space_from_folder_creates_space_blocks_tags_and_fts() {
    let mut conn = setup_test_db();

    let result = import_space_from_folder(
        &mut conn,
        ImportSpaceFromFolderInput {
            space_name: "Imported Vault".to_string(),
            icon: Some("📚".to_string()),
            files: vec![
                FolderImportFile {
                    relative_path: "Notes/Alpha.md".to_string(),
                    content: "# Alpha\n\nVaultUniqueTokenAlpha".to_string(),
                },
                FolderImportFile {
                    relative_path: "README.markdown".to_string(),
                    content: "Root overview paragraph".to_string(),
                },
                FolderImportFile {
                    relative_path: "node_modules/pkg/README.md".to_string(),
                    content: "Should be skipped".to_string(),
                },
                FolderImportFile {
                    relative_path: ".obsidian/config.md".to_string(),
                    content: "Should also be skipped".to_string(),
                },
                FolderImportFile {
                    relative_path: "assets/logo.png".to_string(),
                    content: "binary".to_string(),
                },
            ],
        },
    )
    .expect("import folder space");

    assert_eq!(result.space.name, "Imported Vault");
    assert_eq!(result.space.icon, "📚");
    assert_eq!(result.imported_count, 2);
    assert_eq!(result.skipped_count, 3);
    assert!(result.first_object_id.is_some());

    let snap = load_workspace_snapshot_for_space(&conn, Some(&result.space.id))
        .expect("load imported space snapshot");
    assert_eq!(snap.objects.len(), 2);
    assert_eq!(snap.object_types.len(), 5);

    let alpha = snap
        .objects
        .iter()
        .find(|o| o.title == "Alpha")
        .expect("alpha object exists");
    assert_eq!(alpha.folder_path, "Notes");
    assert!(snap.folders.contains(&"Notes".to_string()));
    let alpha_detail = get_object_detail(&conn, &alpha.id).expect("alpha detail");
    assert!(alpha_detail.blocks.len() >= 2);
    assert!(alpha_detail.property_values.is_empty());

    let root = snap
        .objects
        .iter()
        .find(|o| o.title == "README")
        .expect("readme object exists");
    assert_eq!(root.folder_path, "");
    let root_detail = get_object_detail(&conn, &root.id).expect("root detail");
    assert!(root_detail.property_values.is_empty());

    let hits = search_objects(&conn, &result.space.id, "VaultUniqueTokenAlpha", None)
        .expect("fts search imported space");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].object_id, alpha.id);

    // Reject empty / all-ignored imports cleanly without creating an orphan space.
    let spaces_before = snap.spaces.len();
    assert!(import_space_from_folder(
        &mut conn,
        ImportSpaceFromFolderInput {
            space_name: "Empty Folder".to_string(),
            icon: None,
            files: vec![FolderImportFile {
                relative_path: ".git/HEAD".to_string(),
                content: "ref".to_string(),
            }],
        },
    )
    .is_err());
    let after = load_workspace_snapshot(&conn).expect("snapshot after failed import");
    assert_eq!(after.spaces.len(), spaces_before);
}

#[test]
fn vault_path_jail_rejects_traversal_and_secrets() {
    let root = std::env::temp_dir().join(format!("karsabase-jail-{}", Uuid::new_v4()));
    std::fs::create_dir_all(root.join("docs")).expect("create temp root");

    assert!(crate::vault::resolve_jailed_markdown_file(&root, "../secret.md").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, "docs/../../secret.md").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, "/etc/passwd.md").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, r"C:\Windows\win.md").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, "bad\0name.md").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, ".env").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, ".env.local").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, "keys/private.pem").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, ".git/config.md").is_err());
    assert!(crate::vault::resolve_jailed_markdown_file(&root, "docs/plan.md").is_ok());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn linked_folder_space_roundtrip_conflict_sync_and_unlink() {
    let root = std::env::temp_dir().join(format!("karsabase-vault-{}", Uuid::new_v4()));
    std::fs::create_dir_all(root.join("docs/specs")).expect("create docs/specs");
    std::fs::create_dir_all(root.join(".git")).expect("create .git");
    std::fs::write(
        root.join("docs/specs/agent.md"),
        "---\nowner: ai-harness\nstatus: draft\n---\n# Agent Spec\n\nInitialHarnessToken\n",
    )
    .expect("write agent.md");
    std::fs::write(root.join("docs/specs/diagram.png"), b"not-markdown").expect("write png");
    std::fs::write(root.join(".env"), "SECRET=123").expect("write .env");
    std::fs::write(root.join(".git/HEAD"), "ref: refs/heads/main").expect("write git head");

    let mut conn = setup_test_db();
    let opened = open_linked_folder_space(
        &mut conn,
        OpenLinkedFolderInput {
            root_path: root.to_string_lossy().to_string(),
            name: Some("Agent Harness".to_string()),
            icon: Some("🤖".to_string()),
            blueprint_subdir: None,
            is_repo_root: Some(false),
        },
    )
    .expect("open linked folder space");

    assert_eq!(opened.space.source_kind, "folder");
    assert_eq!(opened.added, 1);
    assert!(opened.skipped_count >= 2);

    // Re-opening the same root path reuses the existing space instead of duplicating.
    let reopened = open_linked_folder_space(
        &mut conn,
        OpenLinkedFolderInput {
            root_path: root.to_string_lossy().to_string(),
            name: None,
            icon: None,
            blueprint_subdir: None,
            is_repo_root: Some(false),
        },
    )
    .expect("reopen linked folder space");
    assert_eq!(reopened.space.id, opened.space.id);

    let snap = load_workspace_snapshot_for_space(&conn, Some(&opened.space.id))
        .expect("load linked snapshot");
    assert_eq!(snap.objects.len(), 1);
    let spec_id = snap.objects[0].id.clone();
    assert_eq!(
        snap.objects[0].file_rel_path.as_deref(),
        Some("docs/specs/agent.md")
    );
    assert_eq!(snap.objects[0].folder_path, "docs/specs");

    let detail = get_object_detail(&conn, &spec_id).expect("spec detail");
    assert!(detail.has_frontmatter);

    // Saving blocks writes back cleanly while preserving original YAML frontmatter verbatim.
    save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: spec_id.clone(),
            blocks: vec![
                BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "heading_1".to_string(),
                    content_json: r#"[{"text":"Agent Spec"}]"#.to_string(),
                    props_json: "{}".to_string(),
                },
                BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "paragraph".to_string(),
                    content_json: r#"[{"text":"UpdatedFromKarsabase"}]"#.to_string(),
                    props_json: "{}".to_string(),
                },
            ],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect("save linked blocks");

    let on_disk = std::fs::read_to_string(root.join("docs/specs/agent.md")).expect("read disk");
    assert!(on_disk.starts_with("---\nowner: ai-harness\nstatus: draft\n---\n"));
    assert!(on_disk.contains("UpdatedFromKarsabase"));

    // External edit (simulating AI agent updating file) triggers conflict guard.
    std::fs::write(
        root.join("docs/specs/agent.md"),
        "---\nowner: ai-harness\nstatus: review\n---\n# Agent Spec\n\nAgentEditedOutside\n",
    )
    .expect("simulate external edit");

    let status = check_object_disk_status(&conn, &spec_id).expect("check disk status");
    assert_eq!(status.status, "modified");

    let conflict_err = save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: spec_id.clone(),
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: r#"[{"text":"ShouldBeBlocked"}]"#.to_string(),
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect_err("must reject stale overwrite");
    assert!(conflict_err.to_string().contains("CONFLICT:"));

    let still_agent = std::fs::read_to_string(root.join("docs/specs/agent.md")).expect("read");
    assert!(still_agent.contains("AgentEditedOutside"));

    // Reload picks up external revision and preserves new frontmatter.
    let reloaded = reload_object_from_disk(&mut conn, &spec_id).expect("reload");
    assert!(reloaded.has_frontmatter);
    assert_eq!(
        fts_search_ids(&conn, "AgentEditedOutside"),
        vec![spec_id.clone()]
    );

    // Moving folder on disk via rename_folder keeps file & unindexed assets intact.
    rename_folder(
        &mut conn,
        RenameFolderInput {
            space_id: opened.space.id.clone(),
            old_path: "docs/specs".to_string(),
            new_path: "docs/rfcs".to_string(),
        },
    )
    .expect("rename linked folder");
    assert!(root.join("docs/rfcs/agent.md").exists());
    assert!(root.join("docs/rfcs/diagram.png").exists());

    // Deleting folder lifts markdown file up to parent without deleting unindexed diagram.png.
    delete_folder(
        &mut conn,
        FolderPathInput {
            space_id: opened.space.id.clone(),
            path: "docs/rfcs".to_string(),
        },
    )
    .expect("delete linked folder");
    assert!(root.join("docs/agent.md").exists());
    assert!(root.join("docs/rfcs/diagram.png").exists());

    // Manual sync picks up a newly added file from the AI agent.
    std::fs::write(root.join("docs/plan.md"), "# Plan\n\nNewPlanToken\n").expect("write plan");
    let sync_res = sync_linked_space(&mut conn, &opened.space.id, None).expect("sync");
    assert_eq!(sync_res.added, 1);
    assert!(!fts_search_ids(&conn, "NewPlanToken").is_empty());

    // preserve_object_id must keep the open object's cached hash untouched while syncing siblings.
    let hash_before = get_object_detail(&conn, &spec_id)
        .expect("before")
        .file_hash;
    std::fs::write(
        root.join("docs/agent.md"),
        "---\nowner: ai-harness\nstatus: review\n---\n# Agent Spec\n\nExternalWhileDirty\n",
    )
    .expect("modify agent while preserved");
    std::fs::write(root.join("docs/sibling.md"), "# Sibling\n\nSiblingAdded\n")
        .expect("write sibling");
    let preserved_sync =
        sync_linked_space(&mut conn, &opened.space.id, Some(&spec_id)).expect("preserved sync");
    assert_eq!(preserved_sync.added, 1);
    assert_eq!(preserved_sync.updated, 0);
    let hash_after = get_object_detail(&conn, &spec_id).expect("after").file_hash;
    assert_eq!(hash_before, hash_after);
    assert_eq!(
        check_object_disk_status(&conn, &spec_id)
            .expect("status")
            .status,
        "modified"
    );
    assert!(!fts_search_ids(&conn, "SiblingAdded").is_empty());

    // Unlinking a linked space MUST NOT delete the user's folder or files on disk.
    delete_space(&conn, &opened.space.id).expect("unlink linked space");
    assert!(root.join("docs/agent.md").exists());
    assert!(root.join("docs/plan.md").exists());

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn linked_board_mirrors_canonical_json_without_viewport_and_preserves_local_camera() {
    let root = std::env::temp_dir().join(format!("karsabase_board_mirror_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).expect("create root");
    let db_path = root.join(".internal_test.db");

    let mut conn = open_and_init(&db_path).expect("open_and_init");
    let busy_timeout: i64 = conn
        .query_row("PRAGMA busy_timeout", [], |r| r.get(0))
        .expect("query busy_timeout");
    assert_eq!(busy_timeout, 5000);

    let opened = open_linked_folder_space(
        &mut conn,
        OpenLinkedFolderInput {
            root_path: root.to_string_lossy().to_string(),
            name: Some("Board Vault".to_string()),
            icon: None,
            blueprint_subdir: None,
            is_repo_root: Some(false),
        },
    )
    .expect("open linked folder");

    let board_type_id: String = conn
        .query_row(
            "SELECT id FROM object_types WHERE space_id = ?1 AND layout = 'board' LIMIT 1",
            [&opened.space.id],
            |r| r.get(0),
        )
        .expect("board type");

    let created = create_object(
        &conn,
        CreateObjectInput {
            space_id: opened.space.id.clone(),
            type_id: board_type_id,
            title: Some("System Architecture".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create board");

    let rel = created.object.file_rel_path.clone().expect("file_rel_path");
    assert!(rel.ends_with(".kboard.json"), "unexpected rel: {}", rel);
    let disk_path = root.join(&rel);
    assert!(disk_path.exists());

    // Save board with a local viewport and elements in unsorted order.
    let doc_with_viewport = r#"{"v":1,"viewport":{"x":42,"y":-18,"zoom":1.5},"elements":{"b_el":{"z":"a1","type":"card","id":"b_el","text":"B"},"a_el":{"z":"a0","type":"card","id":"a_el","text":"A"}}}"#;
    let saved = save_board(
        &conn,
        SaveBoardInput {
            object_id: created.object.id.clone(),
            doc_json: doc_with_viewport.to_string(),
            schema_version: Some(1),
        },
    )
    .expect("save board");

    // File on disk must be pretty-printed, deterministic, and MUST NOT contain viewport.
    let disk_text = std::fs::read_to_string(&disk_path).expect("read disk board");
    assert!(!disk_text.contains("\"viewport\""));
    assert!(disk_text.ends_with('\n'));
    let pos_a = disk_text.find("\"a_el\"").expect("a_el present");
    let pos_b = disk_text.find("\"b_el\"").expect("b_el present");
    assert!(
        pos_a < pos_b,
        "elements keys should be sorted deterministically"
    );

    // Returned and loaded board JSON must restore the local viewport.
    let saved_val: serde_json::Value = serde_json::from_str(&saved.doc_json).expect("parse saved");
    assert_eq!(saved_val["viewport"]["x"], 42);
    let loaded = get_board(&conn, &created.object.id).expect("get_board");
    let loaded_val: serde_json::Value =
        serde_json::from_str(&loaded.doc_json).expect("parse loaded");
    assert_eq!(loaded_val["viewport"]["zoom"], 1.5);
    assert_eq!(loaded_val["elements"]["a_el"]["text"], "A");

    // Simulate external edit (e.g. AI agent or git pull) without viewport.
    let external_json = "{\n  \"elements\": {\n    \"c_el\": {\n      \"id\": \"c_el\",\n      \"text\": \"From Agent\",\n      \"type\": \"card\",\n      \"z\": \"a2\"\n    }\n  },\n  \"title\": \"System Architecture\",\n  \"v\": 1\n}\n";
    std::fs::write(&disk_path, external_json).expect("write external board");
    let sync_res = sync_linked_space(&mut conn, &opened.space.id, None).expect("sync board");
    assert_eq!(sync_res.updated, 1);

    let after_sync = get_board(&conn, &created.object.id).expect("get_board after sync");
    let after_val: serde_json::Value =
        serde_json::from_str(&after_sync.doc_json).expect("parse after sync");
    assert_eq!(after_val["elements"]["c_el"]["text"], "From Agent");
    // Local camera viewport must survive external disk sync!
    assert_eq!(after_val["viewport"]["x"], 42);
    assert_eq!(after_val["viewport"]["y"], -18);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn open_project_repo_uses_karsabase_subdir_and_skips_root_readme() {
    let root = std::env::temp_dir().join(format!("karsabase_project_repo_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).expect("create root");
    std::fs::write(root.join("README.md"), "# Public Repo Readme\n").expect("write readme");
    std::fs::create_dir_all(root.join("src")).expect("mkdir src");

    let mut conn = setup_test_db();
    let opened = open_linked_folder_space(
        &mut conn,
        OpenLinkedFolderInput {
            root_path: root.to_string_lossy().to_string(),
            name: None,
            icon: None,
            blueprint_subdir: None,
            is_repo_root: Some(true),
        },
    )
    .expect("open project repo");

    assert_eq!(opened.space.source_kind, "folder");
    assert!(opened.space.repo_root.is_some());
    let bp_root = opened.space.root_path.as_deref().expect("root_path");
    assert!(bp_root.ends_with(".karsabase"), "root_path={}", bp_root);
    assert!(root.join(".karsabase/specs").is_dir());
    assert!(root.join(".karsabase/tasks").is_dir());
    assert!(root.join(".karsabase/decisions").is_dir());
    assert!(root.join(".karsabase/boards").is_dir());
    // Root README.md must NOT be scanned into blueprint objects.
    assert_eq!(opened.added, 0);

    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn linked_frontmatter_syncs_two_way_with_types_props_and_relations() {
    let root = std::env::temp_dir().join(format!("karsabase_fm_two_way_{}", Uuid::new_v4()));
    std::fs::create_dir_all(&root).expect("create root");
    let bp = root.join(".karsabase");
    std::fs::create_dir_all(bp.join("specs")).expect("mkdir specs");
    std::fs::create_dir_all(bp.join("tasks")).expect("mkdir tasks");

    std::fs::write(
        bp.join("specs/auth.md"),
        "---\ntitle: \"Auth Spec\"\ntype: spec\nspec_status: Approved\nphase: \"Phase 1 · Foundation\"\ntags: [\"auth\", \"security\"]\ncustom_meta: \"keep-me\"\n---\n\n# Auth Spec\n",
    )
    .expect("write spec");
    std::fs::write(
        bp.join("tasks/login.md"),
        "---\ntitle: \"Build Login\"\ntype: task\nstatus: Backlog\npriority: High\nspec: \"specs/auth.md\"\nowner_note: \"preserve\"\n---\n\nImplement login form.\n",
    )
    .expect("write task");

    let mut conn = setup_test_db();
    let opened = open_linked_folder_space(
        &mut conn,
        OpenLinkedFolderInput {
            root_path: root.to_string_lossy().to_string(),
            name: Some("FM Test".to_string()),
            icon: None,
            blueprint_subdir: None,
            is_repo_root: Some(true),
        },
    )
    .expect("open repo");
    assert_eq!(opened.added, 2);

    let snap = load_workspace_snapshot_for_space(&conn, Some(&opened.space.id)).expect("snap");
    let spec_type = snap.object_types.iter().find(|t| t.key == "spec").unwrap();
    let task_type = snap.object_types.iter().find(|t| t.key == "task").unwrap();
    let status_prop = snap
        .property_defs
        .iter()
        .find(|p| p.key == "status")
        .unwrap();
    let spec_rel_prop = snap.property_defs.iter().find(|p| p.key == "spec").unwrap();

    let spec_obj = snap
        .objects
        .iter()
        .find(|o| o.title == "Auth Spec")
        .unwrap();
    let task_obj = snap
        .objects
        .iter()
        .find(|o| o.title == "Build Login")
        .unwrap();
    assert_eq!(spec_obj.type_id, spec_type.id);
    assert_eq!(task_obj.type_id, task_type.id);

    let task_detail = get_object_detail(&conn, &task_obj.id).expect("task detail");
    let status_val = task_detail
        .property_values
        .iter()
        .find(|pv| pv.property_id == status_prop.id)
        .expect("status synced");
    assert_eq!(status_val.value_json, "\"Backlog\"");

    // Relation frontmatter `specs/auth.md` must resolve to spec_obj.id!
    let rel_val = task_detail
        .property_values
        .iter()
        .find(|pv| pv.property_id == spec_rel_prop.id)
        .expect("relation synced");
    assert_eq!(
        rel_val.value_json,
        serde_json::json!(spec_obj.id).to_string()
    );

    // Now update status via DB API (UI/Kanban path) and verify write-back to disk YAML.
    set_property_value(
        &conn,
        SetPropertyValueInput {
            object_id: task_obj.id.clone(),
            property_id: status_prop.id.clone(),
            value_json: "\"Ready\"".to_string(),
        },
    )
    .expect("set status");

    let disk_task = std::fs::read_to_string(bp.join("tasks/login.md")).expect("read task");
    assert!(
        disk_task.contains("status: \"Ready\""),
        "disk:\n{}",
        disk_task
    );
    assert!(
        disk_task.contains("spec: \"specs/auth.md\""),
        "relation should serialize as path:\n{}",
        disk_task
    );
    assert!(
        disk_task.contains("owner_note: \"preserve\""),
        "unknown frontmatter key must be preserved:\n{}",
        disk_task
    );

    // Confirm check_object_disk_status sees it as unchanged (no false conflict).
    let disk_status = check_object_disk_status(&conn, &task_obj.id).expect("disk status");
    assert_eq!(disk_status.status, "unchanged");

    let _ = std::fs::remove_dir_all(&root);
}
