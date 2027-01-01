use super::*;

#[test]
fn migrations_and_seed_populate_default_space() {
    let conn = setup_test_db();
    // Calling seed twice must be idempotent.
    seed_defaults_if_empty(&conn).expect("seed idempotent");

    let snapshot = load_workspace_snapshot(&conn).expect("load snapshot");
    assert_eq!(snapshot.spaces.len(), 1);
    assert_eq!(snapshot.spaces[0].name, "Sample Project");
    assert_eq!(snapshot.object_types.len(), 5);
    assert_eq!(snapshot.property_defs.len(), 8);
    assert_eq!(snapshot.objects.len(), 7);
    assert!(snapshot.objects.iter().any(|o| o.title == "Project Brief"));
    assert!(snapshot.folders.iter().any(|f| f == "specs"));
}

#[test]
fn search_objects_matches_title_body_prefix_and_handles_punctuation() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let task_type = snapshot
        .object_types
        .iter()
        .find(|t| t.key == "task")
        .expect("task type");

    let created = create_object(
        &conn,
        CreateObjectInput {
            space_id: snapshot.active_space_id.clone(),
            type_id: task_type.id.clone(),
            title: Some("Deploy Kubernetes Cluster".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create task");

    save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: created.object.id.clone(),
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: r#"[{"text":"Verify helm charts and observability alerts"}]"#
                    .to_string(),
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect("save body");

    // Empty query returns recent active objects.
    let recent = search_objects(&conn, &snapshot.active_space_id, "", None).expect("recent");
    assert_eq!(recent.len(), snapshot.objects.len() + 1);

    // Prefix match on title.
    let title_hits =
        search_objects(&conn, &snapshot.active_space_id, "kuber", None).expect("prefix");
    assert_eq!(title_hits.len(), 1);
    assert_eq!(title_hits[0].object_id, created.object.id);

    // Body match produces highlighted snippet.
    let body_hits =
        search_objects(&conn, &snapshot.active_space_id, "observab", None).expect("body");
    assert_eq!(body_hits.len(), 1);
    assert!(body_hits[0].snippet.contains("[observability]"));

    // Special FTS5 punctuation must not error.
    let punct = search_objects(&conn, &snapshot.active_space_id, r#"*":()^-"#, None)
        .expect("punctuation query");
    assert!(punct.is_empty());

    // Archived objects are excluded.
    archive_object(&conn, &created.object.id, true).expect("archive");
    let after_archive =
        search_objects(&conn, &snapshot.active_space_id, "kuber", None).expect("after archive");
    assert!(after_archive.is_empty());
}

#[test]
fn list_objects_with_properties_returns_values_and_filters_by_type() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let task_type = snapshot
        .object_types
        .iter()
        .find(|t| t.key == "task")
        .expect("task type");
    let status_prop = snapshot
        .property_defs
        .iter()
        .find(|p| p.key == "status")
        .expect("status prop");

    let task = create_object(
        &conn,
        CreateObjectInput {
            space_id: snapshot.active_space_id.clone(),
            type_id: task_type.id.clone(),
            title: Some("Finish M3".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create task");

    set_property_value(
        &conn,
        SetPropertyValueInput {
            object_id: task.object.id.clone(),
            property_id: status_prop.id.clone(),
            value_json: r#""In Progress""#.to_string(),
        },
    )
    .expect("set status");

    let all =
        list_objects_with_properties(&conn, &snapshot.active_space_id, None).expect("list all");
    assert_eq!(all.len(), snapshot.objects.len() + 1);

    let only_tasks =
        list_objects_with_properties(&conn, &snapshot.active_space_id, Some(&task_type.id))
            .expect("list tasks");
    let created_row = only_tasks
        .iter()
        .find(|row| row.object.id == task.object.id)
        .expect("created task present");
    assert_eq!(created_row.property_values.len(), 1);
    assert_eq!(
        created_row.property_values[0].value_json,
        r#""In Progress""#
    );
}

#[test]
fn views_crud_lifecycle_and_validation() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let task_type = snapshot
        .object_types
        .iter()
        .find(|t| t.key == "task")
        .expect("task type");

    let seeded = list_views(&conn, &snapshot.active_space_id, Some(&task_type.id))
        .expect("list seeded views");
    assert_eq!(seeded.len(), 3);
    assert_eq!(seeded[0].view_type, "kanban");
    assert_eq!(seeded[1].view_type, "kanban");
    assert_eq!(seeded[2].view_type, "table");

    let created = create_view(
        &conn,
        CreateViewInput {
            space_id: snapshot.active_space_id.clone(),
            source_type_id: Some(task_type.id.clone()),
            name: "Cards".to_string(),
            view_type: "gallery".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: None,
            visible_properties_json: None,
        },
    )
    .expect("create view");
    assert_eq!(created.name, "Cards");
    assert_eq!(created.view_type, "gallery");

    let updated = update_view(
        &conn,
        UpdateViewInput {
            id: created.id.clone(),
            name: Some("Compact List".to_string()),
            view_type: Some("list".to_string()),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: None,
            visible_properties_json: None,
        },
    )
    .expect("update view");
    assert_eq!(updated.name, "Compact List");
    assert_eq!(updated.view_type, "list");

    delete_view(&conn, &created.id).expect("delete view");
    assert_eq!(
        list_views(&conn, &snapshot.active_space_id, Some(&task_type.id))
            .expect("after delete")
            .len(),
        3
    );

    let bad_view = create_view(
        &conn,
        CreateViewInput {
            space_id: snapshot.active_space_id,
            source_type_id: None,
            name: "Broken".to_string(),
            view_type: "calendar_invalid".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: None,
            visible_properties_json: None,
        },
    );
    assert!(bad_view.is_err());
}

#[test]
fn spaces_crud_seeds_defaults_and_blocks_deleting_last_space() {
    let mut conn = setup_test_db();
    let initial = load_workspace_snapshot(&conn).expect("initial snapshot");
    assert_eq!(initial.spaces.len(), 1);

    // Cannot delete the last remaining space.
    assert!(delete_space(&conn, &initial.active_space_id).is_err());

    let work = create_space(
        &mut conn,
        CreateSpaceInput {
            name: "Work Space".to_string(),
            icon: Some("💼".to_string()),
        },
    )
    .expect("create work space");
    assert_eq!(work.name, "Work Space");
    assert_eq!(work.icon, "💼");

    let work_snap =
        load_workspace_snapshot_for_space(&conn, Some(&work.id)).expect("work snapshot");
    assert_eq!(work_snap.spaces.len(), 2);
    assert_eq!(work_snap.active_space_id, work.id);
    assert_eq!(work_snap.object_types.len(), 5);
    assert_eq!(work_snap.property_defs.len(), 8);
    assert_eq!(work_snap.objects.len(), 0);
    assert_eq!(
        list_views(&conn, &work.id, None).expect("work views").len(),
        3
    );

    let renamed = update_space(
        &conn,
        UpdateSpaceInput {
            id: work.id.clone(),
            name: Some("Engineering".to_string()),
            icon: None,
        },
    )
    .expect("rename space");
    assert_eq!(renamed.name, "Engineering");

    delete_space(&conn, &work.id).expect("delete work space");
    assert_eq!(
        load_workspace_snapshot(&conn)
            .expect("after delete")
            .spaces
            .len(),
        1
    );
}

#[test]
fn settings_crud_roundtrip_and_validation() {
    let conn = setup_test_db();

    assert_eq!(
        get_setting(&conn, "app_settings").expect("get missing"),
        None
    );

    let initial = r#"{"codeTheme":"monokai","codeFontSize":14}"#;
    set_setting(&conn, "app_settings", initial).expect("set initial");
    assert_eq!(
        get_setting(&conn, "app_settings").expect("get initial"),
        Some(initial.to_string())
    );

    let updated = r#"{"codeTheme":"gruvbox","defaultCodeVariant":"minimal","codeFontSize":12}"#;
    set_setting(&conn, "app_settings", updated).expect("update setting");
    assert_eq!(
        get_setting(&conn, "app_settings").expect("get updated"),
        Some(updated.to_string())
    );

    assert!(set_setting(&conn, "", "{}").is_err());
    assert!(set_setting(&conn, "app_settings", "not-json").is_err());
}

#[test]
fn folder_crud_rename_delete_and_legacy_migration() {
    let mut conn = setup_test_db();
    let snap = load_workspace_snapshot(&conn).expect("snapshot");
    let page_type = snap
        .object_types
        .iter()
        .find(|t| t.key == "spec")
        .expect("spec type");

    // Create nested empty folders (should persist ancestors too).
    let created_path = create_folder(
        &conn,
        FolderPathInput {
            space_id: snap.active_space_id.clone(),
            path: r"Docs \ Architecture / Specs".to_string(),
        },
    )
    .expect("create nested folder");
    assert_eq!(created_path, "Docs/Architecture/Specs");

    let obj = create_object(
        &conn,
        CreateObjectInput {
            space_id: snap.active_space_id.clone(),
            type_id: page_type.id.clone(),
            title: Some("API Spec".to_string()),
            icon: None,
            folder_path: Some("Docs/Architecture/Specs".to_string()),
        },
    )
    .expect("create nested object");
    assert_eq!(obj.object.folder_path, "Docs/Architecture/Specs");

    let snap2 = load_workspace_snapshot(&conn).expect("snap2");
    assert_eq!(
        snap2.folders,
        vec![
            "boards",
            "decisions",
            "Docs",
            "Docs/Architecture",
            "Docs/Architecture/Specs",
            "specs",
            "tasks"
        ]
    );

    // Cannot rename folder into its own descendant.
    assert!(rename_folder(
        &mut conn,
        RenameFolderInput {
            space_id: snap.active_space_id.clone(),
            old_path: "Docs".to_string(),
            new_path: "Docs/Sub".to_string(),
        },
    )
    .is_err());

    // Rename parent folder updates nested folder & object paths atomically.
    let renamed = rename_folder(
        &mut conn,
        RenameFolderInput {
            space_id: snap.active_space_id.clone(),
            old_path: "Docs/Architecture".to_string(),
            new_path: "Docs/Design".to_string(),
        },
    )
    .expect("rename folder");
    assert_eq!(renamed, "Docs/Design");

    let detail = get_object_detail(&conn, &obj.object.id).expect("detail after rename");
    assert_eq!(detail.object.folder_path, "Docs/Design/Specs");

    // Deleting a folder lifts contained objects to the parent folder without deleting them.
    delete_folder(
        &mut conn,
        FolderPathInput {
            space_id: snap.active_space_id.clone(),
            path: "Docs/Design".to_string(),
        },
    )
    .expect("delete folder");

    let detail_after = get_object_detail(&conn, &obj.object.id).expect("detail after delete");
    assert_eq!(detail_after.object.folder_path, "Docs");
    let snap3 = load_workspace_snapshot(&conn).expect("snap3");
    assert_eq!(
        snap3.folders,
        vec!["boards", "decisions", "Docs", "specs", "tasks"]
    );

    // Legacy migration test: simulate DB missing `folder_path` column on `objects`.
    let legacy = Connection::open_in_memory().expect("open legacy");
    configure_connection(&legacy).expect("configure legacy");
    legacy
        .execute_batch(
            "
            CREATE TABLE spaces (id TEXT PRIMARY KEY, name TEXT NOT NULL, icon TEXT NOT NULL DEFAULT 'layers', created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
            CREATE TABLE object_types (id TEXT PRIMARY KEY, space_id TEXT NOT NULL, key TEXT NOT NULL, name TEXT NOT NULL, icon TEXT NOT NULL, default_properties_json TEXT NOT NULL, layout TEXT NOT NULL);
            CREATE TABLE objects (id TEXT PRIMARY KEY, space_id TEXT NOT NULL, type_id TEXT NOT NULL, title TEXT NOT NULL, icon TEXT NOT NULL, cover TEXT NOT NULL, is_archived INTEGER NOT NULL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL);
            ",
        )
        .expect("create legacy tables");
    run_migrations(&legacy).expect("migrate legacy db");
    let has_col: bool = legacy
        .prepare("PRAGMA table_info(objects)")
        .expect("pragma")
        .query_map([], |r| r.get::<_, String>(1))
        .expect("query pragma")
        .any(|r| r.ok().as_deref() == Some("folder_path"));
    assert!(has_col);
    let has_cover: bool = legacy
        .prepare("PRAGMA table_info(objects)")
        .expect("pragma")
        .query_map([], |r| r.get::<_, String>(1))
        .expect("query pragma")
        .any(|r| r.ok().as_deref() == Some("cover"));
    assert!(!has_cover);
}

#[test]
fn new_space_seeds_canonical_object_types_and_tags() {
    let mut conn = setup_test_db();
    let created = create_space(
        &mut conn,
        CreateSpaceInput {
            name: "Product".to_string(),
            icon: None,
        },
    )
    .expect("create space");
    assert_eq!(created.icon, "");

    let snap = load_workspace_snapshot_for_space(&conn, Some(&created.id)).unwrap();
    let mut keys: Vec<&str> = snap.object_types.iter().map(|t| t.key.as_str()).collect();
    keys.sort();
    assert_eq!(keys, vec!["board", "brief", "decision", "spec", "task"]);
    assert!(snap.property_defs.iter().any(|p| p.key == "tags"));
}
