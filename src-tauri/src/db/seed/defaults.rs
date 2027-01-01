use super::content::{seed_onboarding_doc, SeedBlock};
use super::space::seed_space_defaults;
use crate::db::*;
use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use uuid::Uuid;

fn type_id_by_key(conn: &Connection, space_id: &str, key: &str) -> Result<String> {
    conn.query_row(
        "SELECT id FROM object_types WHERE space_id = ?1 AND key = ?2 LIMIT 1",
        params![space_id, key],
        |row| row.get(0),
    )
}

fn prop_id_by_key(conn: &Connection, space_id: &str, key: &str) -> Result<String> {
    conn.query_row(
        "SELECT id FROM property_defs WHERE space_id = ?1 AND key = ?2 LIMIT 1",
        params![space_id, key],
        |row| row.get(0),
    )
}

fn set_seed_prop(conn: &Connection, object_id: &str, property_id: &str, val: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO property_values (object_id, property_id, value_json) VALUES (?1, ?2, ?3)",
        params![object_id, property_id, val],
    )?;
    Ok(())
}

pub fn seed_defaults_if_empty(conn: &Connection) -> Result<()> {
    let space_count: i64 = conn.query_row("SELECT COUNT(*) FROM spaces", [], |row| row.get(0))?;
    if space_count > 0 {
        return Ok(());
    }

    let now = now_epoch_secs();
    let space_id = Uuid::new_v4().to_string();

    conn.execute(
        "INSERT INTO spaces (id, name, icon, source_kind, root_path, repo_root, created_at, updated_at)
         VALUES (?1, ?2, ?3, 'db', NULL, NULL, ?4, ?5)",
        params![space_id, "Sample Project", "sparkles", now, now],
    )?;

    let spec_type_id = seed_space_defaults(conn, &space_id)?;
    let brief_type_id = type_id_by_key(conn, &space_id, "brief")?;
    let board_type_id = type_id_by_key(conn, &space_id, "board")?;
    let task_type_id = type_id_by_key(conn, &space_id, "task")?;
    let decision_type_id = type_id_by_key(conn, &space_id, "decision")?;

    let status_prop = prop_id_by_key(conn, &space_id, "status")?;
    let phase_prop = prop_id_by_key(conn, &space_id, "phase")?;
    let priority_prop = prop_id_by_key(conn, &space_id, "priority")?;
    let spec_status_prop = prop_id_by_key(conn, &space_id, "spec_status")?;
    let decision_status_prop = prop_id_by_key(conn, &space_id, "decision_status")?;
    let spec_rel_prop = prop_id_by_key(conn, &space_id, "spec")?;
    let depends_on_prop = prop_id_by_key(conn, &space_id, "depends_on")?;
    let tags_prop = prop_id_by_key(conn, &space_id, "tags")?;

    // Standard Blueprint folders.
    for folder in ["boards", "specs", "tasks", "decisions"] {
        conn.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), space_id, folder, now],
        )?;
    }

    // 1. Project Brief (root)
    let brief_id = seed_onboarding_doc(
        conn,
        &space_id,
        &brief_type_id,
        "Project Brief",
        "sparkles",
        "",
        now + 6,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "A minimal solo-builder blueprint demonstrating how karsabase turns a rough app idea into a visual Architecture Map, focused Feature Specs, Decisions (ADRs), and a phased Task Roadmap.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Problem & target user",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "paragraph",
                text: "Solo developers building with AI coding agents lose architectural clarity as the codebase grows. Specs drift, decisions get forgotten, and agents overwrite working code.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "MVP Scope vs Later",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "table",
                text: "",
                props_json: r#"{"headers":["Area","MVP (In Scope)","Later"],"rows":[["Planning","Project Brief, Architecture Board, Specs, ADRs","Multi-repo portfolios"],["Execution","Single-task phased Kanban roadmap","Parallel git worktrees"],["Storage","Local-first Git-friendly .karsabase/ folder","Cloud sync"]]}"#,
            },
            SeedBlock {
                block_type: "quote",
                text: "Ready for your own app? Click the Spaces menu and choose Open Project Repo to initialize a .karsabase/ blueprint inside your Git repository.",
                props_json: "{}",
            },
        ],
    )?;
    set_seed_prop(conn, &brief_id, &tags_prop, r#"["sample","mvp"]"#)?;

    // 2. ADR-001 · Tech Stack
    let adr_id = seed_onboarding_doc(
        conn,
        &space_id,
        &decision_type_id,
        "ADR-001 · Tech Stack",
        "layers",
        "decisions",
        now + 4,
        &[
            SeedBlock {
                block_type: "heading_2",
                text: "Decision",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "paragraph",
                text: "Use a local-first architecture backed by plain Markdown (.md) and canonical board JSON (.kboard.json) files, with SQLite acting solely as a fast rebuildable index.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Why this matters for AI coding agents",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Every Spec, ADR, and Task lives cleanly in Git alongside application code.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Agents can read and update YAML frontmatter status without risking binary lock-in.",
                props_json: "{}",
            },
        ],
    )?;
    set_seed_prop(conn, &adr_id, &decision_status_prop, r#""Accepted""#)?;
    set_seed_prop(conn, &adr_id, &tags_prop, r#"["architecture","storage"]"#)?;

    // 3. Spec · Core Workflow
    let spec_id = seed_onboarding_doc(
        conn,
        &space_id,
        &spec_type_id,
        "Spec · Core Workflow",
        "page",
        "specs",
        now + 5,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Defines the end-to-end flow from capturing a rough app idea to executing scoped tasks with an AI coding agent.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Flow diagram",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "code",
                text: "flowchart LR\n  A[Project Brief] --> B[Architecture Board]\n  B --> C[Feature Specs & ADRs]\n  C --> D[Phased Tasks]\n  D --> E[Review & Done]",
                props_json: r#"{"language":"mermaid","title":"Blueprint Flow"}"#,
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Acceptance criteria",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "todo",
                text: "Repo root and .karsabase/ blueprint folder are stored separately.",
                props_json: r#"{"checked":true}"#,
            },
            SeedBlock {
                block_type: "todo",
                text: "Task status, phase, and relations stay synced two-way with YAML frontmatter.",
                props_json: r#"{"checked":false}"#,
            },
            SeedBlock {
                block_type: "todo",
                text: "Architecture Board groups auto-layout cards cleanly without overlap.",
                props_json: r#"{"checked":false}"#,
            },
        ],
    )?;
    set_seed_prop(conn, &spec_id, &spec_status_prop, r#""Approved""#)?;
    set_seed_prop(conn, &spec_id, &phase_prop, r#""Phase 1 · Foundation""#)?;
    set_seed_prop(conn, &spec_id, &tags_prop, r#"["workflow","mvp"]"#)?;

    // 4. Three phased Tasks linked to the Spec
    let task_1_id = seed_onboarding_doc(
        conn,
        &space_id,
        &task_type_id,
        "Initialize project repository & brief",
        "task",
        "tasks",
        now + 3,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Define the core problem, target user, and MVP boundaries before writing application code.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "todo",
                text: "Write Project Brief with explicit out-of-scope list.",
                props_json: r#"{"checked":true}"#,
            },
        ],
    )?;
    set_seed_prop(conn, &task_1_id, &status_prop, r#""Done""#)?;
    set_seed_prop(conn, &task_1_id, &phase_prop, r#""Phase 1 · Foundation""#)?;
    set_seed_prop(conn, &task_1_id, &priority_prop, r#""High""#)?;
    set_seed_prop(
        conn,
        &task_1_id,
        &spec_rel_prop,
        &serde_json::json!(spec_id).to_string(),
    )?;
    set_seed_prop(conn, &task_1_id, &tags_prop, r#"["foundation"]"#)?;

    let task_2_id = seed_onboarding_doc(
        conn,
        &space_id,
        &task_type_id,
        "Review Architecture Map & lock ADRs",
        "task",
        "tasks",
        now + 2,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Inspect the module groups on Architecture Map, remove unnecessary MVP complexity, and mark core ADRs as Accepted.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "todo",
                text: "Confirm module boundaries on the visual board.",
                props_json: r#"{"checked":false}"#,
            },
            SeedBlock {
                block_type: "todo",
                text: "Verify ADR-001 matches your stack preferences.",
                props_json: r#"{"checked":false}"#,
            },
        ],
    )?;
    set_seed_prop(conn, &task_2_id, &status_prop, r#""Ready""#)?;
    set_seed_prop(conn, &task_2_id, &phase_prop, r#""Phase 1 · Foundation""#)?;
    set_seed_prop(conn, &task_2_id, &priority_prop, r#""High""#)?;
    set_seed_prop(
        conn,
        &task_2_id,
        &spec_rel_prop,
        &serde_json::json!(spec_id).to_string(),
    )?;
    set_seed_prop(
        conn,
        &task_2_id,
        &depends_on_prop,
        &serde_json::json!(task_1_id).to_string(),
    )?;
    set_seed_prop(conn, &task_2_id, &tags_prop, r#"["architecture"]"#)?;

    let task_3_id = seed_onboarding_doc(
        conn,
        &space_id,
        &task_type_id,
        "Build core feature slice",
        "task",
        "tasks",
        now + 1,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Implement the first vertical slice defined in Spec · Core Workflow and verify tests pass.",
                props_json: "{}",
            },
        ],
    )?;
    set_seed_prop(conn, &task_3_id, &status_prop, r#""Backlog""#)?;
    set_seed_prop(conn, &task_3_id, &phase_prop, r#""Phase 2 · Core MVP""#)?;
    set_seed_prop(conn, &task_3_id, &priority_prop, r#""Medium""#)?;
    set_seed_prop(
        conn,
        &task_3_id,
        &spec_rel_prop,
        &serde_json::json!(spec_id).to_string(),
    )?;
    set_seed_prop(
        conn,
        &task_3_id,
        &depends_on_prop,
        &serde_json::json!(task_2_id).to_string(),
    )?;
    set_seed_prop(conn, &task_3_id, &tags_prop, r#"["mvp"]"#)?;

    // 5. Architecture Map Board with 3 clean groups + refs + connecting edges.
    let board_id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, is_archived, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'board', 'boards', 0, ?5, ?6)",
        params![board_id, space_id, board_type_id, "Architecture Map", now + 4, now + 4],
    )?;
    let board_doc = serde_json::json!({
        "v": 1,
        "title": "Architecture Map",
        "elements": {
            "grp_vision": {
                "id": "grp_vision",
                "type": "group",
                "z": "a0",
                "x": 80,
                "y": 80,
                "w": 328,
                "h": 270,
                "label": "1 · Vision & Scope",
                "color": "amber"
            },
            "grp_design": {
                "id": "grp_design",
                "type": "group",
                "z": "a1",
                "x": 472,
                "y": 80,
                "w": 328,
                "h": 340,
                "label": "2 · Specs & Decisions",
                "color": "blue"
            },
            "grp_build": {
                "id": "grp_build",
                "type": "group",
                "z": "a2",
                "x": 864,
                "y": 80,
                "w": 328,
                "h": 340,
                "label": "3 · Phased Execution",
                "color": "green"
            },
            "ref_brief": {
                "id": "ref_brief",
                "type": "object",
                "z": "a3",
                "x": 104,
                "y": 132,
                "w": 280,
                "h": 170,
                "objectId": brief_id
            },
            "ref_spec": {
                "id": "ref_spec",
                "type": "object",
                "z": "a4",
                "x": 496,
                "y": 132,
                "w": 280,
                "h": 120,
                "objectId": spec_id
            },
            "ref_adr": {
                "id": "ref_adr",
                "type": "object",
                "z": "a5",
                "x": 496,
                "y": 270,
                "w": 280,
                "h": 120,
                "objectId": adr_id
            },
            "card_next": {
                "id": "card_next",
                "type": "card",
                "z": "a6",
                "x": 888,
                "y": 132,
                "w": 280,
                "h": 110,
                "text": "Phase 1 · Foundation\nLock brief, board & ADRs",
                "color": "green"
            },
            "card_mvp": {
                "id": "card_mvp",
                "type": "card",
                "z": "a7",
                "x": 888,
                "y": 260,
                "w": 280,
                "h": 110,
                "text": "Phase 2 · Core MVP\nBuild vertical slices one task at a time",
                "color": "violet"
            },
            "edge_1": {
                "id": "edge_1",
                "type": "edge",
                "z": "a8",
                "fromId": "grp_vision",
                "fromSide": "right",
                "toId": "grp_design",
                "toSide": "left",
                "label": "defines"
            },
            "edge_2": {
                "id": "edge_2",
                "type": "edge",
                "z": "a9",
                "fromId": "grp_design",
                "fromSide": "right",
                "toId": "grp_build",
                "toSide": "left",
                "label": "drives"
            }
        }
    });
    conn.execute(
        "INSERT INTO boards (object_id, doc_json, schema_version, updated_at, viewport_json)
         VALUES (?1, ?2, 1, ?3, '')",
        params![board_id, board_doc.to_string(), now + 4],
    )?;
    conn.execute(
        "INSERT INTO objects_fts (object_id, title, body) VALUES (?1, ?2, ?3)",
        params![
            board_id,
            "Architecture Map",
            "Vision & Scope Specs & Decisions Phased Execution"
        ],
    )?;

    Ok(())
}
