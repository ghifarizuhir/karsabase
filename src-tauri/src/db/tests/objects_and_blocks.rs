use super::*;

#[test]
fn create_and_get_object_detail_syncs_fts() {
    let conn = setup_test_db();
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
            title: Some("Ship M1 CRUD".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create object");

    assert_eq!(created.object.title, "Ship M1 CRUD");
    assert_eq!(created.object.icon, task_type.icon);
    assert_eq!(created.blocks.len(), 1);
    assert_eq!(created.blocks[0].block_type, "paragraph");

    let fetched = get_object_detail(&conn, &created.object.id).expect("get detail");
    assert_eq!(fetched.object.id, created.object.id);
    assert_eq!(fetched.blocks.len(), 1);

    let fts_hits = fts_search_ids(&conn, "CRUD");
    assert_eq!(fts_hits, vec![created.object.id]);
}

#[test]
fn update_object_updates_fields_and_fts() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj = snapshot
        .objects
        .iter()
        .find(|o| o.title == "Welcome to karsabase")
        .expect("welcome object");

    let updated = update_object(
        &conn,
        UpdateObjectInput {
            id: obj.id.clone(),
            title: Some("Renamed Architecture Doc".to_string()),
            icon: Some("book".to_string()),
            cover: Some("#1e293b".to_string()),
            type_id: None,
            folder_path: None,
        },
    )
    .expect("update object");

    assert_eq!(updated.title, "Renamed Architecture Doc");
    assert_eq!(updated.icon, "book");

    let detail = get_object_detail(&conn, &obj.id).expect("detail");
    assert_eq!(detail.cover, "#1e293b");

    assert!(fts_search_ids(&conn, "Welcome").is_empty());
    assert_eq!(fts_search_ids(&conn, "Architecture"), vec![obj.id.clone()]);
    // Existing block body should remain indexed after title update.
    assert!(fts_search_ids(&conn, "SQLite").contains(&obj.id));
}

#[test]
fn archive_and_restore_object_toggles_visibility_and_fts() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj_id = snapshot
        .objects
        .iter()
        .find(|o| o.title == "Welcome to karsabase")
        .expect("welcome object")
        .id
        .clone();

    let archived = archive_object(&conn, &obj_id, true).expect("archive");
    assert!(archived.is_archived);
    let after_archive = load_workspace_snapshot(&conn).expect("snap");
    assert_eq!(after_archive.objects.len(), 4);
    assert!(!after_archive.objects.iter().any(|o| o.id == obj_id));
    assert!(!fts_search_ids(&conn, "karsabase").contains(&obj_id));

    let restored = archive_object(&conn, &obj_id, false).expect("restore");
    assert!(!restored.is_archived);
    assert_eq!(
        load_workspace_snapshot(&conn).expect("snap").objects.len(),
        5
    );
    assert!(fts_search_ids(&conn, "karsabase").contains(&obj_id));
}

#[test]
fn delete_object_cascades_children_and_clears_fts() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj_id = snapshot.objects[0].id.clone();
    let prop_id = snapshot.property_defs[0].id.clone();

    set_property_value(
        &conn,
        SetPropertyValueInput {
            object_id: obj_id.clone(),
            property_id: prop_id,
            value_json: r#""In Progress""#.to_string(),
        },
    )
    .expect("set prop");

    delete_object(&conn, &obj_id).expect("delete object");

    assert!(get_object_detail(&conn, &obj_id).is_err());
    assert!(!fts_search_ids(&conn, "karsabase").contains(&obj_id));

    let block_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM blocks WHERE object_id = ?1",
            [&obj_id],
            |r| r.get(0),
        )
        .expect("block count");
    let pv_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM property_values WHERE object_id = ?1",
            [&obj_id],
            |r| r.get(0),
        )
        .expect("pv count");
    assert_eq!(block_count, 0);
    assert_eq!(pv_count, 0);
}

#[test]
fn set_property_value_upserts_and_validates_json() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj_id = snapshot.objects[0].id.clone();
    let tags_prop = snapshot
        .property_defs
        .iter()
        .find(|p| p.key == "tags")
        .expect("tags prop");

    set_property_value(
        &conn,
        SetPropertyValueInput {
            object_id: obj_id.clone(),
            property_id: tags_prop.id.clone(),
            value_json: r#"["rust","tauri"]"#.to_string(),
        },
    )
    .expect("insert prop");

    set_property_value(
        &conn,
        SetPropertyValueInput {
            object_id: obj_id.clone(),
            property_id: tags_prop.id.clone(),
            value_json: r#"["rust","svelte","sqlite"]"#.to_string(),
        },
    )
    .expect("update prop");

    let detail = get_object_detail(&conn, &obj_id).expect("detail");
    assert_eq!(detail.property_values.len(), 1);
    assert_eq!(
        detail.property_values[0].value_json,
        r#"["rust","svelte","sqlite"]"#
    );

    let invalid = set_property_value(
        &conn,
        SetPropertyValueInput {
            object_id: obj_id,
            property_id: tags_prop.id.clone(),
            value_json: "not valid json".to_string(),
        },
    );
    assert!(invalid.is_err());
}

#[test]
fn create_object_type_and_property_def_handle_keys_and_attach() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");

    let t1 = create_object_type(
        &conn,
        CreateObjectTypeInput {
            space_id: snapshot.active_space_id.clone(),
            key: None,
            name: "Meeting Note".to_string(),
            icon: Some("calendar".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .expect("create type 1");
    assert_eq!(t1.key, "meeting_note");

    // Creating another type with the same name auto-disambiguates the key.
    let t2 = create_object_type(
        &conn,
        CreateObjectTypeInput {
            space_id: snapshot.active_space_id.clone(),
            key: None,
            name: "Meeting Note".to_string(),
            icon: None,
            layout: None,
            default_properties_json: None,
        },
    )
    .expect("create type 2");
    assert_eq!(t2.key, "meeting_note_2");

    let prop = create_property_def(
        &conn,
        CreatePropertyDefInput {
            space_id: snapshot.active_space_id.clone(),
            key: None,
            name: "Related Project".to_string(),
            data_type: "relation".to_string(),
            options_json: None,
            attach_to_type_id: Some(t1.id.clone()),
        },
    )
    .expect("create relation prop");
    assert_eq!(prop.key, "related_project");
    assert_eq!(prop.data_type, "relation");

    let updated_snap = load_workspace_snapshot(&conn).expect("updated snap");
    let refreshed_t1 = updated_snap
        .object_types
        .iter()
        .find(|t| t.id == t1.id)
        .expect("t1 present");
    let default_ids: Vec<String> =
        serde_json::from_str(&refreshed_t1.default_properties_json).expect("parse defaults");
    assert_eq!(default_ids, vec![prop.id]);

    // Reject unsupported property data_type.
    let bad_prop = create_property_def(
        &conn,
        CreatePropertyDefInput {
            space_id: snapshot.active_space_id,
            key: None,
            name: "Broken".to_string(),
            data_type: "unsupported_type".to_string(),
            options_json: None,
            attach_to_type_id: None,
        },
    );
    assert!(bad_prop.is_err());
}

#[test]
fn save_blocks_updates_order_types_and_fts_body() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj_id = snapshot.objects[0].id.clone();

    let saved = save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_id.clone(),
            blocks: vec![
                BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "heading_1".to_string(),
                    content_json: r#"[{"text":"Architecture Overview"}]"#.to_string(),
                    props_json: "{}".to_string(),
                },
                BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "todo".to_string(),
                    content_json: r#"[{"text":"Implement slash menu"}]"#.to_string(),
                    props_json: r#"{"checked":true}"#.to_string(),
                },
                BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "paragraph".to_string(),
                    content_json: r#"[{"text":"UniqueTokenAlpha"}]"#.to_string(),
                    props_json: "{}".to_string(),
                },
                BlockInput {
                    id: None,
                    parent_block_id: None,
                    block_type: "divider".to_string(),
                    content_json: "[]".to_string(),
                    props_json: "{}".to_string(),
                },
            ],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect("save blocks");

    assert_eq!(saved.len(), 4);
    assert_eq!(saved[0].block_type, "heading_1");
    assert_eq!(saved[0].position, 0);
    assert_eq!(saved[1].block_type, "todo");
    assert_eq!(saved[1].position, 1);
    assert_eq!(saved[2].position, 2);
    assert_eq!(saved[3].block_type, "divider");
    assert_eq!(saved[3].position, 3);

    assert_eq!(
        fts_search_ids(&conn, "UniqueTokenAlpha"),
        vec![obj_id.clone()]
    );
    assert_eq!(fts_search_ids(&conn, "Architecture"), vec![obj_id.clone()]);

    // Re-save without UniqueTokenAlpha and ensure FTS drops the stale token.
    save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_id.clone(),
            blocks: vec![BlockInput {
                id: Some(saved[0].id.clone()),
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: r#"[{"text":"UniqueTokenBeta"}]"#.to_string(),
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect("re-save blocks");

    assert!(fts_search_ids(&conn, "UniqueTokenAlpha").is_empty());
    assert_eq!(fts_search_ids(&conn, "UniqueTokenBeta"), vec![obj_id]);
}

#[test]
fn save_blocks_syncs_mentions_and_backlinks() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let page_type_id = snapshot.object_types[0].id.clone();

    let obj_a = create_object(
        &conn,
        CreateObjectInput {
            space_id: snapshot.active_space_id.clone(),
            type_id: page_type_id.clone(),
            title: Some("Meeting Notes".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create obj a");

    let obj_b = create_object(
        &conn,
        CreateObjectInput {
            space_id: snapshot.active_space_id.clone(),
            type_id: page_type_id,
            title: Some("Project Roadmap".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create obj b");

    let content_with_mention = serde_json::json!([
        { "text": "Discussed " },
        { "type": "mention", "object_id": obj_b.object.id, "label": "Project Roadmap" },
        { "type": "mention", "object_id": "non-existent-id", "label": "Ghost" }
    ])
    .to_string();

    save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_a.object.id.clone(),
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: content_with_mention,
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect("save mention block");

    let backlinks = get_object_backlinks(&conn, &obj_b.object.id).expect("get backlinks");
    assert_eq!(backlinks.len(), 1);
    assert_eq!(backlinks[0].source_object_id, obj_a.object.id);
    assert_eq!(backlinks[0].source_title, "Meeting Notes");
    assert!(backlinks[0].snippet.contains("Discussed @Project Roadmap"));

    // Archiving the source hides it from backlinks.
    archive_object(&conn, &obj_a.object.id, true).expect("archive a");
    assert!(get_object_backlinks(&conn, &obj_b.object.id)
        .expect("backlinks after archive")
        .is_empty());

    // Restoring brings it back.
    archive_object(&conn, &obj_a.object.id, false).expect("restore a");
    assert_eq!(
        get_object_backlinks(&conn, &obj_b.object.id)
            .expect("backlinks after restore")
            .len(),
        1
    );

    // Removing the mention clears the link.
    save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_a.object.id,
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: r#"[{"text":"No links anymore"}]"#.to_string(),
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    )
    .expect("clear mention");

    assert!(get_object_backlinks(&conn, &obj_b.object.id)
        .expect("backlinks after clear")
        .is_empty());
}

#[test]
fn save_blocks_rejects_invalid_block_type_or_json() {
    let mut conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj_id = snapshot.objects[0].id.clone();

    let bad_type = save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_id.clone(),
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "not_a_block".to_string(),
                content_json: "[]".to_string(),
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    );
    assert!(bad_type.is_err());

    let bad_content = save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_id.clone(),
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: r#"{"not":"array"}"#.to_string(),
                props_json: "{}".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    );
    assert!(bad_content.is_err());

    let bad_props = save_object_blocks(
        &mut conn,
        SaveBlocksInput {
            object_id: obj_id,
            blocks: vec![BlockInput {
                id: None,
                parent_block_id: None,
                block_type: "paragraph".to_string(),
                content_json: "[]".to_string(),
                props_json: "not json".to_string(),
            }],
            expected_hash: None,
            force_overwrite: None,
        },
    );
    assert!(bad_props.is_err());
}

#[test]
fn list_archived_objects_returns_only_archived_in_space() {
    let conn = setup_test_db();
    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let obj_id = snapshot.objects[0].id.clone();

    assert!(list_archived_objects(&conn, &snapshot.active_space_id)
        .expect("empty archive")
        .is_empty());

    archive_object(&conn, &obj_id, true).expect("archive");
    let archived =
        list_archived_objects(&conn, &snapshot.active_space_id).expect("listed archived");
    assert_eq!(archived.len(), 1);
    assert_eq!(archived[0].id, obj_id);

    archive_object(&conn, &obj_id, false).expect("restore");
    assert!(list_archived_objects(&conn, &snapshot.active_space_id)
        .expect("after restore")
        .is_empty());
}
