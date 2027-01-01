use super::*;

#[test]
fn board_type_is_seeded_and_board_roundtrips() {
    let conn = setup_test_db();
    // Re-running migrations must not duplicate the board type.
    run_migrations(&conn).expect("migrate again");
    let board_types: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM object_types WHERE key = 'board' AND layout = 'board'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(board_types, 1);

    let snapshot = load_workspace_snapshot(&conn).expect("snapshot");
    let space_id = snapshot.spaces[0].id.clone();
    let type_id = snapshot
        .object_types
        .iter()
        .find(|t| t.key == "board")
        .expect("board type")
        .id
        .clone();
    let created = create_object(
        &conn,
        CreateObjectInput {
            space_id,
            type_id,
            title: Some("Ideas".to_string()),
            icon: None,
            folder_path: None,
        },
    )
    .expect("create board object");
    let id = created.object.id;

    let empty = get_board(&conn, &id).expect("empty board");
    assert_eq!(empty.doc_json, "");

    save_board(
        &conn,
        SaveBoardInput {
            object_id: id.clone(),
            doc_json: r#"{"v":1}"#.to_string(),
            schema_version: Some(1),
        },
    )
    .expect("save board");
    assert_eq!(
        get_board(&conn, &id).unwrap().doc_json,
        r#"{"elements":{},"title":"Ideas","v":1}"#
    );

    delete_object(&conn, &id).expect("delete object");
    let rows: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM boards WHERE object_id = ?1",
            [&id],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(rows, 0);
}
