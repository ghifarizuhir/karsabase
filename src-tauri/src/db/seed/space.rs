use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use uuid::Uuid;

pub fn ensure_board_type(conn: &Connection, space_id: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO object_types (id, space_id, key, name, icon, default_properties_json, layout)
         SELECT ?1, ?2, 'board', 'Board', 'layout-dashboard', '[]', 'board'
         WHERE NOT EXISTS (SELECT 1 FROM object_types WHERE space_id = ?2 AND key = 'board')",
        params![Uuid::new_v4().to_string(), space_id],
    )?;
    Ok(())
}

/// Returns the stored board document JSON (empty string when the board is new).
/// Merges local-only `viewport_json` back onto the canonical document so the UI
/// restores pan/zoom without polluting `.kboard.json` files in Git.
/// Seeds default property definitions, object types, and Task views for a space.
/// Returns the created `page` type ID.
pub fn seed_space_defaults(conn: &Connection, space_id: &str) -> Result<String> {
    let status_prop_id = Uuid::new_v4().to_string();
    let phase_prop_id = Uuid::new_v4().to_string();
    let priority_prop_id = Uuid::new_v4().to_string();
    let spec_status_prop_id = Uuid::new_v4().to_string();
    let decision_status_prop_id = Uuid::new_v4().to_string();
    let spec_rel_prop_id = Uuid::new_v4().to_string();
    let depends_on_prop_id = Uuid::new_v4().to_string();
    let tags_prop_id = Uuid::new_v4().to_string();

    let props = [
        (
            &status_prop_id,
            "status",
            "Status",
            "select",
            r#"["Backlog","Ready","In Progress","Review","Done"]"#,
        ),
        (
            &phase_prop_id,
            "phase",
            "Phase",
            "select",
            r#"["Phase 1 · Foundation","Phase 2 · Core MVP","Phase 3 · Polish","Later"]"#,
        ),
        (
            &priority_prop_id,
            "priority",
            "Priority",
            "select",
            r#"["Low","Medium","High"]"#,
        ),
        (
            &spec_status_prop_id,
            "spec_status",
            "Spec Status",
            "select",
            r#"["Draft","Approved","Implemented"]"#,
        ),
        (
            &decision_status_prop_id,
            "decision_status",
            "Decision Status",
            "select",
            r#"["Proposed","Accepted","Superseded"]"#,
        ),
        (&spec_rel_prop_id, "spec", "Spec", "relation", "[]"),
        (
            &depends_on_prop_id,
            "depends_on",
            "Depends On",
            "relation",
            "[]",
        ),
        (&tags_prop_id, "tags", "Tags", "multi_select", "[]"),
    ];

    for (id, key, name, data_type, options) in props {
        conn.execute(
            "INSERT INTO property_defs (id, space_id, key, name, data_type, options_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, space_id, key, name, data_type, options],
        )?;
    }

    let brief_type_id = Uuid::new_v4().to_string();
    let board_type_id = Uuid::new_v4().to_string();
    let spec_type_id = Uuid::new_v4().to_string();
    let task_type_id = Uuid::new_v4().to_string();
    let decision_type_id = Uuid::new_v4().to_string();

    let types = [
        (
            &brief_type_id,
            "brief",
            "Brief",
            "sparkles",
            format!(r#"["{}"]"#, tags_prop_id),
            "document",
        ),
        (
            &board_type_id,
            "board",
            "Board",
            "layout-dashboard",
            format!(r#"["{}"]"#, tags_prop_id),
            "board",
        ),
        (
            &spec_type_id,
            "spec",
            "Spec",
            "file-text",
            format!(
                r#"["{}","{}","{}"]"#,
                spec_status_prop_id, phase_prop_id, tags_prop_id
            ),
            "document",
        ),
        (
            &task_type_id,
            "task",
            "Task",
            "check-square",
            format!(
                r#"["{}","{}","{}","{}","{}","{}"]"#,
                status_prop_id,
                phase_prop_id,
                priority_prop_id,
                spec_rel_prop_id,
                depends_on_prop_id,
                tags_prop_id
            ),
            "task",
        ),
        (
            &decision_type_id,
            "decision",
            "Decision",
            "layers",
            format!(r#"["{}","{}"]"#, decision_status_prop_id, tags_prop_id),
            "document",
        ),
    ];

    for (id, key, name, icon, default_props, layout) in types {
        conn.execute(
            "INSERT INTO object_types (id, space_id, key, name, icon, default_properties_json, layout)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, space_id, key, name, icon, default_props, layout],
        )?;
    }

    // Seed default Roadmap views for Tasks (Status Kanban, Phase Kanban, All Tasks Table).
    conn.execute(
        "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
         VALUES (?1, ?2, ?3, 'Roadmap Board', 'kanban', '[]', '[]', ?4, ?5)",
        params![
            Uuid::new_v4().to_string(),
            space_id,
            task_type_id,
            status_prop_id,
            format!(
                r#"["{}","{}","{}"]"#,
                phase_prop_id, priority_prop_id, spec_rel_prop_id
            )
        ],
    )?;

    conn.execute(
        "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
         VALUES (?1, ?2, ?3, 'By Phase', 'kanban', '[]', '[]', ?4, ?5)",
        params![
            Uuid::new_v4().to_string(),
            space_id,
            task_type_id,
            phase_prop_id,
            format!(r#"["{}","{}"]"#, status_prop_id, priority_prop_id)
        ],
    )?;

    conn.execute(
        "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
         VALUES (?1, ?2, ?3, 'All Tasks', 'table', '[]', '[]', NULL, ?4)",
        params![
            Uuid::new_v4().to_string(),
            space_id,
            task_type_id,
            format!(
                r#"["{}","{}","{}","{}","{}"]"#,
                status_prop_id,
                phase_prop_id,
                priority_prop_id,
                spec_rel_prop_id,
                depends_on_prop_id
            )
        ],
    )?;

    Ok(spec_type_id)
}
