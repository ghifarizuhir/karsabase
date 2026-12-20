use karsabase_lib::agent_ops::{create_board_op, mutate_board_op, CreateBoardParams};
use karsabase_lib::auth::{create_api_key, CreateApiKeyInput};
use karsabase_lib::board_ops::BoardMutationOp;
use karsabase_lib::db::{
    create_object, create_object_type, create_property_def, create_space, create_view,
    load_workspace_snapshot_for_space, open_and_init, open_linked_folder_space,
    parse_markdown_to_blocks, save_object_blocks, set_property_value, BlockInput,
    CreateObjectInput, CreateObjectTypeInput, CreatePropertyDefInput, CreateSpaceInput,
    CreateViewInput, OpenLinkedFolderInput, SaveBlocksInput, SetPropertyValueInput,
};
use rusqlite::Connection;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn write_text(path: &Path, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir {:?}: {}", parent, e))?;
    }
    fs::write(path, content).map_err(|e| format!("write {:?}: {}", path, e))
}

fn find_type_id(conn: &Connection, space_id: &str, key: &str) -> Result<String, String> {
    let snap = load_workspace_snapshot_for_space(conn, Some(space_id))
        .map_err(|e| format!("load snapshot: {}", e))?;
    snap.object_types
        .into_iter()
        .find(|t| t.key == key)
        .map(|t| t.id)
        .ok_or_else(|| format!("object type '{}' not found in space {}", key, space_id))
}

fn find_prop_map(conn: &Connection, space_id: &str) -> Result<HashMap<String, String>, String> {
    let snap = load_workspace_snapshot_for_space(conn, Some(space_id))
        .map_err(|e| format!("load snapshot: {}", e))?;
    Ok(snap
        .property_defs
        .into_iter()
        .map(|p| (p.key, p.id))
        .collect())
}

fn set_prop(conn: &Connection, object_id: &str, prop_id: &str, val: Value) -> Result<(), String> {
    set_property_value(
        conn,
        SetPropertyValueInput {
            object_id: object_id.to_string(),
            property_id: prop_id.to_string(),
            value_json: val.to_string(),
        },
    )
    .map_err(|e| format!("set_property_value: {}", e))?;
    Ok(())
}

fn save_md_blocks(conn: &mut Connection, object_id: &str, markdown: &str) -> Result<(), String> {
    let blocks = parse_markdown_to_blocks(markdown);
    save_object_blocks(
        conn,
        SaveBlocksInput {
            object_id: object_id.to_string(),
            blocks,
            expected_hash: None,
            force_overwrite: Some(true),
        },
    )
    .map_err(|e| format!("save_object_blocks: {}", e))?;
    Ok(())
}

fn mention_block(prefix: &str, target_id: &str, target_title: &str, suffix: &str) -> BlockInput {
    let spans = json!([
        { "text": prefix },
        { "type": "mention", "objectId": target_id, "label": target_title },
        { "text": suffix }
    ]);
    BlockInput {
        id: None,
        parent_block_id: None,
        block_type: "paragraph".to_string(),
        content_json: spans.to_string(),
        props_json: "{}".to_string(),
    }
}

fn init_git_repo(repo_dir: &Path) -> Result<(), String> {
    let status = Command::new("git")
        .arg("init")
        .current_dir(repo_dir)
        .output()
        .map_err(|e| format!("git init failed: {}", e))?;
    if !status.status.success() {
        return Err(format!(
            "git init error: {}",
            String::from_utf8_lossy(&status.stderr)
        ));
    }
    let _ = Command::new("git")
        .args(["config", "user.email", "poc@karsabase.local"])
        .current_dir(repo_dir)
        .output();
    let _ = Command::new("git")
        .args(["config", "user.name", "karsabase PoC"])
        .current_dir(repo_dir)
        .output();
    let _ = Command::new("git")
        .args(["add", "-A"])
        .current_dir(repo_dir)
        .output();
    let _ = Command::new("git")
        .args([
            "commit",
            "-m",
            "chore: seed initial PoC Wave 1 engineering repo",
        ])
        .current_dir(repo_dir)
        .output();
    Ok(())
}

fn seed_p1_eng_space(conn: &mut Connection, repo_dir: &Path) -> Result<(String, Value), String> {
    write_text(
        &repo_dir.join("adr/ADR-001 Local-First Storage.md"),
        r#"---
status: Accepted
owner: platform-team
date: 2026-12-01
components:
  - storage
  - sqlite
---
# ADR-001 Local-First Storage

## Context
We need offline-first persistence with fast full-text search and Git-friendly diffs for engineering documents.

## Decision
Use local SQLite (WAL + FTS5) as a rebuildable cache while keeping Markdown (`.md`) and canonical board JSON (`.kboard.json`) as the source of truth on disk for Linked Folder Spaces.

## Trade-offs

| Option | Offline Speed | Git Diff Quality | Setup Complexity |
| :--- | :--- | :--- | :--- |
| Cloud DB only | Low | Poor | High |
| SQLite + Linked Folder | High | High | Low |

## Architecture Flow

```mermaid
flowchart LR
    UI["Desktop UI"] --> DB["SQLite WAL + FTS5"]
    DB --> Vault["Atomic Vault Writer"]
    Vault --> Disk["Git Repo (.md / .kboard.json)"]
    Disk --> Watcher["File Watcher"]
    Watcher --> DB
```
"#,
    )?;

    write_text(
        &repo_dir.join("runbooks/DB Recovery.md"),
        r#"---
severity: high
service: karsabase-core
---
# DB Recovery Runbook

## Symptoms
- Corrupted SQLite WAL file after sudden power loss.
- Stale FTS5 search results after branch checkout.

## Recovery Steps
- [ ] Stop all local agent processes and close desktop app.
- [ ] Backup existing `karsabase.db`, `-wal`, and `-shm` files.
- [ ] Run linked folder re-sync to rebuild cache from disk Markdown files.
- [ ] Verify storage invariants documented in ADR-001 Local-First Storage.
"#,
    )?;

    write_text(
        &repo_dir.join("rfc/RFC-004 Sync Protocol.md"),
        r#"---
status: Draft
author: staff-eng
---
# RFC-004 Sync Protocol

## Goal
Define optimistic concurrency guards (`expected_hash`) so AI agents never silently overwrite active user edits.

## Open Questions
- Should board mutations also accept `expected_hash`?
- How should conflict prompts surface in the UI?
"#,
    )?;

    let sync = open_linked_folder_space(
        conn,
        OpenLinkedFolderInput {
            root_path: repo_dir.to_string_lossy().to_string(),
            name: Some("Eng - Core Repo".to_string()),
            icon: Some("code".to_string()),
        },
    )
    .map_err(|e| format!("open_linked_folder_space: {}", e))?;
    let space_id = sync.space.id.clone();

    let snap = load_workspace_snapshot_for_space(conn, Some(&space_id))
        .map_err(|e| format!("load eng snapshot: {}", e))?;
    let adr001_id = snap
        .objects
        .iter()
        .find(|o| o.title.contains("ADR-001"))
        .map(|o| o.id.clone())
        .ok_or_else(|| "ADR-001 not found after sync".to_string())?;
    let runbook_id = snap
        .objects
        .iter()
        .find(|o| o.title.contains("DB Recovery"))
        .map(|o| o.id.clone())
        .ok_or_else(|| "DB Recovery not found after sync".to_string())?;

    let board = create_board_op(
        conn,
        None,
        CreateBoardParams {
            space_id: space_id.clone(),
            title: "System Architecture".to_string(),
            folder_path: Some("architecture".to_string()),
        },
    )
    .map_err(|e| format!("create_board_op eng: {}", e.message()))?;
    let board_id = board.id.clone();

    let ops = vec![
        BoardMutationOp::AddGroup {
            id: Some("grp_client".to_string()),
            label: "Client Layer".to_string(),
            x: 40.0,
            y: 40.0,
            w: 320.0,
            h: 260.0,
            color: Some("#3b82f6".to_string()),
        },
        BoardMutationOp::AddGroup {
            id: Some("grp_backend".to_string()),
            label: "Backend & Storage".to_string(),
            x: 440.0,
            y: 40.0,
            w: 380.0,
            h: 340.0,
            color: Some("#10b981".to_string()),
        },
        BoardMutationOp::AddCard {
            id: Some("card_ui".to_string()),
            text: "Svelte 5 Desktop UI".to_string(),
            x: Some(70.0),
            y: Some(100.0),
            w: Some(240.0),
            h: Some(80.0),
            variant: Some("note".to_string()),
            color: None,
            label: Some("Frontend".to_string()),
        },
        BoardMutationOp::AddCard {
            id: Some("card_tauri".to_string()),
            text: "Tauri Rust Core + MCP".to_string(),
            x: Some(470.0),
            y: Some(100.0),
            w: Some(260.0),
            h: Some(80.0),
            variant: Some("note".to_string()),
            color: None,
            label: Some("Core".to_string()),
        },
        BoardMutationOp::AddCard {
            id: Some("card_sqlite".to_string()),
            text: "SQLite WAL + FTS5 Cache".to_string(),
            x: Some(470.0),
            y: Some(220.0),
            w: Some(260.0),
            h: Some(80.0),
            variant: Some("note".to_string()),
            color: None,
            label: Some("Storage".to_string()),
        },
        BoardMutationOp::AddRef {
            id: Some("ref_adr001".to_string()),
            object_id: adr001_id.clone(),
            x: Some(70.0),
            y: Some(210.0),
            w: Some(240.0),
            h: Some(72.0),
            color: None,
        },
        BoardMutationOp::Connect {
            id: Some("edge_ui_tauri".to_string()),
            from_id: "card_ui".to_string(),
            from_side: Some("right".to_string()),
            to_id: "card_tauri".to_string(),
            to_side: Some("left".to_string()),
            label: Some("IPC / Invoke".to_string()),
            color: None,
        },
        BoardMutationOp::Connect {
            id: Some("edge_tauri_sqlite".to_string()),
            from_id: "card_tauri".to_string(),
            from_side: Some("bottom".to_string()),
            to_id: "card_sqlite".to_string(),
            to_side: Some("top".to_string()),
            label: Some("WAL Query".to_string()),
            color: None,
        },
    ];
    mutate_board_op(conn, None, &board_id, &ops)
        .map_err(|e| format!("mutate_board_op eng: {}", e.message()))?;

    init_git_repo(repo_dir)?;

    Ok((
        space_id.clone(),
        json!({
            "space_id": space_id,
            "root_path": repo_dir.to_string_lossy(),
            "adr001_id": adr001_id,
            "runbook_id": runbook_id,
            "architecture_board_id": board_id
        }),
    ))
}

fn seed_p2_pm_space(conn: &mut Connection) -> Result<(String, Value), String> {
    let space = create_space(
        conn,
        CreateSpaceInput {
            name: "Product Delivery".to_string(),
            icon: Some("kanban".to_string()),
            ..Default::default()
        },
    )
    .map_err(|e| format!("create_space pm: {}", e))?;
    let space_id = space.id.clone();

    let task_type_id = find_type_id(conn, &space_id, "task")?;
    let mut props = find_prop_map(conn, &space_id)?;

    let owner_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("owner".to_string()),
            name: "Owner".to_string(),
            data_type: "text".to_string(),
            options_json: None,
            attach_to_type_id: Some(task_type_id.clone()),
        },
    )
    .map_err(|e| format!("owner prop: {}", e))?;
    props.insert(owner_prop.key.clone(), owner_prop.id.clone());

    let sprint_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("sprint".to_string()),
            name: "Sprint".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Sprint 1","Sprint 2","Backlog"]"#.to_string()),
            attach_to_type_id: Some(task_type_id.clone()),
        },
    )
    .map_err(|e| format!("sprint prop: {}", e))?;
    props.insert(sprint_prop.key.clone(), sprint_prop.id.clone());

    let meeting_type = create_object_type(
        conn,
        CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("meeting_note".to_string()),
            name: "Meeting Note".to_string(),
            icon: Some("calendar".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .map_err(|e| format!("meeting_note type: {}", e))?;
    let meeting_date_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("meeting_date".to_string()),
            name: "Meeting Date".to_string(),
            data_type: "date".to_string(),
            options_json: None,
            attach_to_type_id: Some(meeting_type.id.clone()),
        },
    )
    .map_err(|e| format!("meeting_date prop: {}", e))?;
    let attendees_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("attendees".to_string()),
            name: "Attendees".to_string(),
            data_type: "multi_select".to_string(),
            options_json: Some(r#"["Rina (PM)","Budi (BE)","Sari (FE)","Andi (QA)"]"#.to_string()),
            attach_to_type_id: Some(meeting_type.id.clone()),
        },
    )
    .map_err(|e| format!("attendees prop: {}", e))?;

    let risk_type = create_object_type(
        conn,
        CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("risk".to_string()),
            name: "Risk".to_string(),
            icon: Some("alert-triangle".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .map_err(|e| format!("risk type: {}", e))?;
    let severity_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("severity".to_string()),
            name: "Severity".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Low","Medium","Critical"]"#.to_string()),
            attach_to_type_id: Some(risk_type.id.clone()),
        },
    )
    .map_err(|e| format!("severity prop: {}", e))?;
    let mitigation_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("mitigation_status".to_string()),
            name: "Mitigation Status".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Open","Mitigated"]"#.to_string()),
            attach_to_type_id: Some(risk_type.id.clone()),
        },
    )
    .map_err(|e| format!("mitigation_status prop: {}", e))?;

    let status_id = props["status"].clone();
    let priority_id = props["priority"].clone();
    let due_id = props["due_date"].clone();

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(task_type_id.clone()),
            name: "Tasks - Sprint Board".to_string(),
            view_type: "kanban".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: Some(status_id.clone()),
            visible_properties_json: Some(
                json!([priority_id, owner_prop.id, sprint_prop.id, due_id]).to_string(),
            ),
        },
    )
    .map_err(|e| format!("pm kanban view: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(task_type_id.clone()),
            name: "Tasks - Master Tracker".to_string(),
            view_type: "table".to_string(),
            filters_json: None,
            sorts_json: Some(json!([{ "propertyId": due_id, "direction": "asc" }]).to_string()),
            group_by_property_id: None,
            visible_properties_json: Some(
                json!([
                    status_id,
                    priority_id,
                    owner_prop.id,
                    sprint_prop.id,
                    due_id
                ])
                .to_string(),
            ),
        },
    )
    .map_err(|e| format!("pm table view: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(risk_type.id.clone()),
            name: "Risks - Register".to_string(),
            view_type: "table".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: None,
            visible_properties_json: Some(
                json!([severity_prop.id, mitigation_prop.id]).to_string(),
            ),
        },
    )
    .map_err(|e| format!("pm risk view: {}", e))?;

    let tasks = [
        (
            "Setup CI",
            "In Progress",
            "High",
            "2026-12-22",
            "Budi (BE)",
            "Sprint 1",
            "Configure Rust clippy, tests, and frontend check in GitHub Actions.",
        ),
        (
            "Implement Offline Sync",
            "In Progress",
            "High",
            "2026-12-26",
            "Budi (BE)",
            "Sprint 1",
            "Finalize watcher debounce and conflict detection on linked folders.",
        ),
        (
            "Kanban Drag UX Polish",
            "Todo",
            "Medium",
            "2026-12-28",
            "Sari (FE)",
            "Sprint 1",
            "Smooth drag-and-drop transitions between status columns.",
        ),
        (
            "Audit Log CSV Export",
            "Done",
            "Medium",
            "2026-12-18",
            "Budi (BE)",
            "Sprint 1",
            "Export filtered audit logs as JSON and CSV from Settings.",
        ),
        (
            "MCP Auth Hardening",
            "Done",
            "High",
            "2026-12-19",
            "Andi (QA)",
            "Sprint 1",
            "Verify 403 scope isolation and auth failure rate limiter.",
        ),
        (
            "Starter Space Templates",
            "Todo",
            "Low",
            "2027-01-08",
            "Sari (FE)",
            "Sprint 2",
            "Provide onboarding templates for PM, HR, and Finance workspaces.",
        ),
    ];

    let mut task_ids: HashMap<String, String> = HashMap::new();
    for (title, status, priority, due, owner, sprint, body) in tasks {
        let obj = create_object(
            conn,
            CreateObjectInput {
                space_id: space_id.clone(),
                type_id: task_type_id.clone(),
                title: Some(title.to_string()),
                icon: Some("check-square".to_string()),
                folder_path: Some("tasks".to_string()),
            },
        )
        .map_err(|e| format!("create task {}: {}", title, e))?;
        let oid = obj.object.id.clone();
        set_prop(conn, &oid, &status_id, json!(status))?;
        set_prop(conn, &oid, &priority_id, json!(priority))?;
        set_prop(conn, &oid, &due_id, json!(due))?;
        set_prop(conn, &oid, &owner_prop.id, json!(owner))?;
        set_prop(conn, &oid, &sprint_prop.id, json!(sprint))?;
        save_md_blocks(conn, &oid, &format!("## Notes\n\n{}\n", body))?;
        task_ids.insert(title.to_string(), oid);
    }

    let m1 = create_object(
        conn,
        CreateObjectInput {
            space_id: space_id.clone(),
            type_id: meeting_type.id.clone(),
            title: Some("Sprint 1 Kickoff Meeting".to_string()),
            icon: Some("calendar".to_string()),
            folder_path: Some("meetings".to_string()),
        },
    )
    .map_err(|e| format!("create m1: {}", e))?;
    set_prop(
        conn,
        &m1.object.id,
        &meeting_date_prop.id,
        json!("2026-12-15"),
    )?;
    set_prop(
        conn,
        &m1.object.id,
        &attendees_prop.id,
        json!(["Rina (PM)", "Budi (BE)", "Sari (FE)"]),
    )?;
    let mut m1_blocks = parse_markdown_to_blocks(
        "## Decisions\n- Prioritize local sync stability before adding new views.\n- Target internal beta release by end of month.\n\n## Action Items\n- [ ] Budi to finish CI pipeline and offline sync conflict guard.\n- [ ] Sari to polish Kanban drag UX.\n",
    );
    m1_blocks.push(mention_block(
        "Linked primary deliverable: ",
        &task_ids["Setup CI"],
        "Setup CI",
        " (due Dec 22).",
    ));
    save_object_blocks(
        conn,
        SaveBlocksInput {
            object_id: m1.object.id.clone(),
            blocks: m1_blocks,
            expected_hash: None,
            force_overwrite: Some(true),
        },
    )
    .map_err(|e| format!("save m1 blocks: {}", e))?;

    let m2 = create_object(
        conn,
        CreateObjectInput {
            space_id: space_id.clone(),
            type_id: meeting_type.id.clone(),
            title: Some("Mid-Sprint Sync & Blocker Review".to_string()),
            icon: Some("calendar".to_string()),
            folder_path: Some("meetings".to_string()),
        },
    )
    .map_err(|e| format!("create m2: {}", e))?;
    set_prop(
        conn,
        &m2.object.id,
        &meeting_date_prop.id,
        json!("2026-12-19"),
    )?;
    set_prop(
        conn,
        &m2.object.id,
        &attendees_prop.id,
        json!(["Rina (PM)", "Budi (BE)", "Andi (QA)"]),
    )?;
    let mut m2_blocks = parse_markdown_to_blocks(
        "## Updates\n- Setup CI is now completed in staging and ready to be marked Done.\n- Audit Log CSV Export and MCP Auth Hardening passed QA.\n\n## Blockers Raised\n- Agent cannot directly mutate Task status/priority via MCP yet, forcing PM to update Kanban manually.\n- Non-tech users struggle with empty space setup without starter templates.\n\n## New Tasks Needed\n- Add MCP structured property mutation tool (High priority, PIC: Budi)\n- Write onboarding checklist for external pilot users (High priority, PIC: Rina)\n- Validate Windows file watcher latency under 200 files (Medium priority, PIC: Andi)\n",
    );
    m2_blocks.push(mention_block(
        "Dependency alert on ",
        &task_ids["Implement Offline Sync"],
        "Implement Offline Sync",
        " due to watcher latency test.",
    ));
    save_object_blocks(
        conn,
        SaveBlocksInput {
            object_id: m2.object.id.clone(),
            blocks: m2_blocks,
            expected_hash: None,
            force_overwrite: Some(true),
        },
    )
    .map_err(|e| format!("save m2 blocks: {}", e))?;

    let r1 = create_object(
        conn,
        CreateObjectInput {
            space_id: space_id.clone(),
            type_id: risk_type.id.clone(),
            title: Some("Risk: Agent Missing Structured Property API".to_string()),
            icon: Some("alert-triangle".to_string()),
            folder_path: Some("risks".to_string()),
        },
    )
    .map_err(|e| format!("create r1: {}", e))?;
    set_prop(conn, &r1.object.id, &severity_prop.id, json!("Critical"))?;
    set_prop(conn, &r1.object.id, &mitigation_prop.id, json!("Open"))?;
    save_md_blocks(
        conn,
        &r1.object.id,
        "## Impact\nPM and HR workflows rely heavily on status/stage updates; if agents can only edit Markdown docs, manual rework increases.\n",
    )?;

    let r2 = create_object(
        conn,
        CreateObjectInput {
            space_id: space_id.clone(),
            type_id: risk_type.id.clone(),
            title: Some("Risk: Empty Workspace Friction for Non-Tech Teams".to_string()),
            icon: Some("alert-triangle".to_string()),
            folder_path: Some("risks".to_string()),
        },
    )
    .map_err(|e| format!("create r2: {}", e))?;
    set_prop(conn, &r2.object.id, &severity_prop.id, json!("Medium"))?;
    set_prop(conn, &r2.object.id, &mitigation_prop.id, json!("Open"))?;
    save_md_blocks(
        conn,
        &r2.object.id,
        "## Impact\nWithout pre-built templates, HR and Finance users take >15 minutes before seeing value.\n",
    )?;

    let board = create_board_op(
        conn,
        None,
        CreateBoardParams {
            space_id: space_id.clone(),
            title: "Q3 Roadmap & Dependencies".to_string(),
            folder_path: Some("roadmap".to_string()),
        },
    )
    .map_err(|e| format!("create pm board: {}", e.message()))?;
    let board_id = board.id.clone();

    mutate_board_op(
        conn,
        None,
        &board_id,
        &[
            BoardMutationOp::AddGroup {
                id: Some("grp_m1".to_string()),
                label: "Month 1 - Stabilization".to_string(),
                x: 40.0,
                y: 40.0,
                w: 320.0,
                h: 260.0,
                color: Some("#6366f1".to_string()),
            },
            BoardMutationOp::AddCard {
                id: Some("card_beta".to_string()),
                text: "Milestone: Internal Beta Release".to_string(),
                x: Some(70.0),
                y: Some(100.0),
                w: Some(260.0),
                h: Some(80.0),
                variant: Some("note".to_string()),
                color: None,
                label: Some("Target Dec 30".to_string()),
            },
            BoardMutationOp::AddRef {
                id: Some("ref_sync_task".to_string()),
                object_id: task_ids["Implement Offline Sync"].clone(),
                x: Some(70.0),
                y: Some(200.0),
                w: Some(260.0),
                h: Some(72.0),
                color: None,
            },
        ],
    )
    .map_err(|e| format!("mutate pm board: {}", e.message()))?;

    Ok((
        space_id.clone(),
        json!({
            "space_id": space_id,
            "setup_ci_task_id": task_ids["Setup CI"],
            "offline_sync_task_id": task_ids["Implement Offline Sync"],
            "meeting_2_id": m2.object.id,
            "risk_1_id": r1.object.id,
            "roadmap_board_id": board_id
        }),
    ))
}

fn seed_p3_hr_space(conn: &mut Connection) -> Result<(String, Value), String> {
    let space = create_space(
        conn,
        CreateSpaceInput {
            name: "People & HR".to_string(),
            icon: Some("users".to_string()),
            ..Default::default()
        },
    )
    .map_err(|e| format!("create_space hr: {}", e))?;
    let space_id = space.id.clone();

    let candidate_type = create_object_type(
        conn,
        CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("candidate".to_string()),
            name: "Candidate".to_string(),
            icon: Some("user".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .map_err(|e| format!("candidate type: {}", e))?;

    let role_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("role".to_string()),
            name: "Role".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Frontend","Backend","PM"]"#.to_string()),
            attach_to_type_id: Some(candidate_type.id.clone()),
        },
    )
    .map_err(|e| format!("role prop: {}", e))?;

    let stage_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("stage".to_string()),
            name: "Stage".to_string(),
            data_type: "select".to_string(),
            options_json: Some(
                r#"["Applied","Screening","Interview","Offer","Rejected"]"#.to_string(),
            ),
            attach_to_type_id: Some(candidate_type.id.clone()),
        },
    )
    .map_err(|e| format!("stage prop: {}", e))?;

    let score_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("score".to_string()),
            name: "Score".to_string(),
            data_type: "number".to_string(),
            options_json: None,
            attach_to_type_id: Some(candidate_type.id.clone()),
        },
    )
    .map_err(|e| format!("score prop: {}", e))?;

    let portfolio_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("portfolio_url".to_string()),
            name: "Portfolio URL".to_string(),
            data_type: "url".to_string(),
            options_json: None,
            attach_to_type_id: Some(candidate_type.id.clone()),
        },
    )
    .map_err(|e| format!("portfolio prop: {}", e))?;

    let interview_date_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("interview_date".to_string()),
            name: "Interview Date".to_string(),
            data_type: "date".to_string(),
            options_json: None,
            attach_to_type_id: Some(candidate_type.id.clone()),
        },
    )
    .map_err(|e| format!("interview_date prop: {}", e))?;

    let hired_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("hired".to_string()),
            name: "Hired".to_string(),
            data_type: "checkbox".to_string(),
            options_json: None,
            attach_to_type_id: Some(candidate_type.id.clone()),
        },
    )
    .map_err(|e| format!("hired prop: {}", e))?;

    let onboarding_type = create_object_type(
        conn,
        CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("onboarding_checklist".to_string()),
            name: "Onboarding Checklist".to_string(),
            icon: Some("clipboard-check".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .map_err(|e| format!("onboarding type: {}", e))?;

    let dept_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("department".to_string()),
            name: "Department".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Engineering","Product","Operations"]"#.to_string()),
            attach_to_type_id: Some(onboarding_type.id.clone()),
        },
    )
    .map_err(|e| format!("dept prop: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(candidate_type.id.clone()),
            name: "Recruitment Pipeline".to_string(),
            view_type: "kanban".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: Some(stage_prop.id.clone()),
            visible_properties_json: Some(
                json!([role_prop.id, score_prop.id, interview_date_prop.id]).to_string(),
            ),
        },
    )
    .map_err(|e| format!("hr kanban view: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(candidate_type.id.clone()),
            name: "Candidate Directory".to_string(),
            view_type: "table".to_string(),
            filters_json: None,
            sorts_json: Some(
                json!([{ "propertyId": score_prop.id, "direction": "desc" }]).to_string(),
            ),
            group_by_property_id: None,
            visible_properties_json: Some(
                json!([
                    role_prop.id,
                    stage_prop.id,
                    score_prop.id,
                    interview_date_prop.id,
                    hired_prop.id
                ])
                .to_string(),
            ),
        },
    )
    .map_err(|e| format!("hr table view: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(candidate_type.id.clone()),
            name: "Candidate Cards".to_string(),
            view_type: "gallery".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: None,
            visible_properties_json: Some(
                json!([role_prop.id, stage_prop.id, score_prop.id]).to_string(),
            ),
        },
    )
    .map_err(|e| format!("hr gallery view: {}", e))?;

    let candidates = [
        (
            "Dian Pratama",
            "Backend",
            "Interview",
            92,
            "https://github.com/dian-pratama",
            "2026-12-18",
            false,
            "## Technical Interview Notes\n- Strong Rust and SQLite fundamentals; explained WAL locking cleanly.\n- Solid **system design** breakdown for offline-first sync queues.\n- Risk: limited experience with Windows security APIs.\n- Recommendation: proceed to final architecture deep-dive.\n",
        ),
        (
            "Fajar Nugroho",
            "Backend",
            "Offer",
            88,
            "https://github.com/fajar-nugroho",
            "2026-12-16",
            false,
            "## Technical Interview Notes\n- Very pragmatic backend engineer, fast debugging under pressure.\n- Good **system design** instincts for rate limiting and API authentication.\n- Risk: salary expectation is at top of band; 2-month notice period.\n- Recommendation: strong hire if timeline fits.\n",
        ),
        (
            "Nadia Kusuma",
            "Backend",
            "Screening",
            76,
            "https://github.com/nadia-kusuma",
            "2026-12-21",
            false,
            "## Screening Notes\n- Strong Go and Postgres background, curious about Rust.\n- Needs deeper **system design** probe on local-first conflict resolution.\n- Risk: no prior desktop app experience.\n",
        ),
        (
            "Kevin Halim",
            "Frontend",
            "Interview",
            85,
            "https://kevinhalim.dev",
            "2026-12-19",
            false,
            "## Frontend Interview Notes\n- Deep Svelte and canvas rendering expertise, built smooth drag-and-drop editors.\n- Risk: prefers remote async culture; clarify overlap hours.\n",
        ),
        (
            "Ayu Lestari",
            "PM",
            "Applied",
            80,
            "https://linkedin.com/in/ayulestari",
            "2026-12-23",
            false,
            "## Application Summary\n- 5 years B2B developer tools PM experience.\n- Portfolio highlights strong customer discovery and PoC validation work.\n",
        ),
    ];

    let mut cand_ids: Vec<String> = Vec::new();
    for (name, role, stage, score, url, date, hired, notes) in candidates {
        let obj = create_object(
            conn,
            CreateObjectInput {
                space_id: space_id.clone(),
                type_id: candidate_type.id.clone(),
                title: Some(name.to_string()),
                icon: Some("user".to_string()),
                folder_path: Some("candidates".to_string()),
            },
        )
        .map_err(|e| format!("create candidate {}: {}", name, e))?;
        let oid = obj.object.id.clone();
        set_prop(conn, &oid, &role_prop.id, json!(role))?;
        set_prop(conn, &oid, &stage_prop.id, json!(stage))?;
        set_prop(conn, &oid, &score_prop.id, json!(score))?;
        set_prop(conn, &oid, &portfolio_prop.id, json!(url))?;
        set_prop(conn, &oid, &interview_date_prop.id, json!(date))?;
        set_prop(conn, &oid, &hired_prop.id, json!(hired))?;
        save_md_blocks(conn, &oid, notes)?;
        cand_ids.push(oid);
    }

    let onboarding = create_object(
        conn,
        CreateObjectInput {
            space_id: space_id.clone(),
            type_id: onboarding_type.id.clone(),
            title: Some("Engineering Day-1 to Day-30 Onboarding".to_string()),
            icon: Some("clipboard-check".to_string()),
            folder_path: Some("sop".to_string()),
        },
    )
    .map_err(|e| format!("create onboarding: {}", e))?;
    set_prop(
        conn,
        &onboarding.object.id,
        &dept_prop.id,
        json!("Engineering"),
    )?;
    save_md_blocks(
        conn,
        &onboarding.object.id,
        "## Day 1\n- [ ] Laptop encryption & local dev environment setup\n- [ ] Security & privacy policy walkthrough\n\n## Week 1\n- [ ] Pair on first bugfix PR\n- [ ] Read core ADRs\n\n## Day 30\n- [ ] 30-day check-in with manager\n",
    )?;

    let board = create_board_op(
        conn,
        None,
        CreateBoardParams {
            space_id: space_id.clone(),
            title: "Hiring & Onboarding Flow".to_string(),
            folder_path: Some("flows".to_string()),
        },
    )
    .map_err(|e| format!("create hr board: {}", e.message()))?;
    let board_id = board.id.clone();

    mutate_board_op(
        conn,
        None,
        &board_id,
        &[
            BoardMutationOp::AddCard {
                id: Some("hr_screen".to_string()),
                text: "1. CV & Portfolio Screening".to_string(),
                x: Some(60.0),
                y: Some(80.0),
                w: Some(220.0),
                h: Some(80.0),
                variant: Some("note".to_string()),
                color: None,
                label: Some("Recruiter".to_string()),
            },
            BoardMutationOp::AddCard {
                id: Some("hr_tech".to_string()),
                text: "2. Technical & System Design".to_string(),
                x: Some(340.0),
                y: Some(80.0),
                w: Some(240.0),
                h: Some(80.0),
                variant: Some("note".to_string()),
                color: None,
                label: Some("Engineering".to_string()),
            },
            BoardMutationOp::Connect {
                id: Some("hr_e1".to_string()),
                from_id: "hr_screen".to_string(),
                from_side: Some("right".to_string()),
                to_id: "hr_tech".to_string(),
                to_side: Some("left".to_string()),
                label: Some("Pass".to_string()),
                color: None,
            },
        ],
    )
    .map_err(|e| format!("mutate hr board: {}", e.message()))?;

    Ok((
        space_id.clone(),
        json!({
            "space_id": space_id,
            "candidate_ids": cand_ids,
            "onboarding_id": onboarding.object.id,
            "hiring_board_id": board_id
        }),
    ))
}

fn main() -> Result<(), String> {
    let sandbox_root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".poc-sandbox"));

    if sandbox_root.exists() {
        fs::remove_dir_all(&sandbox_root)
            .map_err(|e| format!("failed to reset sandbox {:?}: {}", sandbox_root, e))?;
    }

    let data_dir = sandbox_root.join("data");
    let repo_dir = sandbox_root.join("eng-core-repo");
    fs::create_dir_all(&data_dir).map_err(|e| format!("mkdir data: {}", e))?;
    fs::create_dir_all(&repo_dir).map_err(|e| format!("mkdir repo: {}", e))?;

    let db_path = data_dir.join("karsabase.db");
    let mut conn = open_and_init(&db_path).map_err(|e| format!("open_and_init: {}", e))?;

    let (eng_space_id, p1_meta) = seed_p1_eng_space(&mut conn, &repo_dir)?;
    let (pm_space_id, p2_meta) = seed_p2_pm_space(&mut conn)?;
    let (hr_space_id, p3_meta) = seed_p3_hr_space(&mut conn)?;

    let eng_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "poc-eng-rw".to_string(),
            allowed_space_ids: vec![eng_space_id],
            access: "read_write".to_string(),
            expires_in_days: Some(30),
        },
    )
    .map_err(|e| format!("create eng key: {}", e))?;

    let pm_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "poc-pm-rw".to_string(),
            allowed_space_ids: vec![pm_space_id],
            access: "read_write".to_string(),
            expires_in_days: Some(30),
        },
    )
    .map_err(|e| format!("create pm key: {}", e))?;

    let hr_rw_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "poc-hr-rw".to_string(),
            allowed_space_ids: vec![hr_space_id.clone()],
            access: "read_write".to_string(),
            expires_in_days: Some(30),
        },
    )
    .map_err(|e| format!("create hr rw key: {}", e))?;

    let hr_ro_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "poc-hr-ro".to_string(),
            allowed_space_ids: vec![hr_space_id],
            access: "read".to_string(),
            expires_in_days: Some(30),
        },
    )
    .map_err(|e| format!("create hr ro key: {}", e))?;

    let manifest = json!({
        "sandbox_root": sandbox_root.to_string_lossy(),
        "data_dir": data_dir.to_string_lossy(),
        "db_path": db_path.to_string_lossy(),
        "p1_eng": p1_meta,
        "p2_pm": p2_meta,
        "p3_hr": p3_meta,
        "keys": {
            "poc_eng_rw": eng_key.plaintext_key,
            "poc_pm_rw": pm_key.plaintext_key,
            "poc_hr_rw": hr_rw_key.plaintext_key,
            "poc_hr_ro": hr_ro_key.plaintext_key
        }
    });

    let manifest_path = sandbox_root.join("manifest.json");
    write_text(
        &manifest_path,
        &serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;

    println!("Wave 1 PoC sandbox seeded successfully!");
    println!("Data dir : {}", data_dir.display());
    println!("Git repo : {}", repo_dir.display());
    println!("Manifest : {}", manifest_path.display());
    Ok(())
}
