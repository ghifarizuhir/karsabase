use karsabase_lib::agent_ops::{create_board_op, mutate_board_op, CreateBoardParams};
use karsabase_lib::auth::{create_api_key, CreateApiKeyInput};
use karsabase_lib::board_ops::BoardMutationOp;
use karsabase_lib::db::{
    create_object, create_object_type, create_property_def, create_space, create_view,
    load_workspace_snapshot_for_space, open_and_init, open_linked_folder_space,
    parse_markdown_to_blocks, save_object_blocks, set_property_value, CreateObjectInput,
    CreateObjectTypeInput, CreatePropertyDefInput, CreateSpaceInput, CreateViewInput,
    OpenLinkedFolderInput, SaveBlocksInput, SetPropertyValueInput,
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
            "chore: seed Wave 2 engineering repo for cross-space alignment",
        ])
        .current_dir(repo_dir)
        .output();
    Ok(())
}

fn seed_eng_space(conn: &mut Connection, repo_dir: &Path) -> Result<(String, Value), String> {
    write_text(
        &repo_dir.join("adr/ADR-001 Local-First Storage.md"),
        r#"---
status: Accepted
owner: platform-team
---
# ADR-001 Local-First Storage

Use SQLite WAL + FTS5 cache with Markdown (`.md`) and canonical `.kboard.json` on disk.
"#,
    )?;
    write_text(
        &repo_dir.join("adr/ADR-002 Encrypted Export Bundles.md"),
        r#"---
status: Accepted
owner: security-team
---
# ADR-002 Encrypted Export Bundles

Add password-protected ZIP backup export for HR and Finance spaces.
Currently NO implementation task exists in Product Delivery yet.
"#,
    )?;
    write_text(
        &repo_dir.join("adr/ADR-003 Offline Mobile Sync.md"),
        r#"---
status: Proposed
owner: sync-team
---
# ADR-003 Offline Mobile Sync

Evaluate CRDT-based conflict-free sync for mobile companion app in H2.
"#,
    )?;
    write_text(
        &repo_dir.join("drafts/Obsolete Notes Draft.md"),
        "# Obsolete Notes Draft\n\nTemporary scratchpad safe to move to Recycle Bin.\n",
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
    let draft_id = snap
        .objects
        .iter()
        .find(|o| o.title.contains("Obsolete Notes Draft"))
        .map(|o| o.id.clone())
        .ok_or_else(|| "Obsolete Notes Draft not found".to_string())?;

    init_git_repo(repo_dir)?;

    Ok((
        space_id.clone(),
        json!({
            "space_id": space_id,
            "root_path": repo_dir.to_string_lossy(),
            "draft_id": draft_id
        }),
    ))
}

fn seed_pm_space(conn: &mut Connection) -> Result<(String, Value), String> {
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
    let props = find_prop_map(conn, &space_id)?;

    let tasks = [
        (
            "Implement Local-First Storage Cache",
            "Done",
            "High",
            "Tracks ADR-001 Local-First Storage SQLite WAL + FTS5 rollout.",
        ),
        (
            "Add MCP Structured Property Tool",
            "Done",
            "High",
            "Closes POC-001 and POC-002 from Wave 1.",
        ),
        (
            "Windows Watcher Latency Benchmark",
            "In Progress",
            "Medium",
            "Measure debounce latency under 200 markdown files.",
        ),
    ];

    for (title, status, priority, body) in tasks {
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
        .map_err(|e| format!("create pm task {}: {}", title, e))?;
        set_prop(conn, &obj.object.id, &props["status"], json!(status))?;
        set_prop(conn, &obj.object.id, &props["priority"], json!(priority))?;
        save_md_blocks(conn, &obj.object.id, body)?;
    }

    Ok((space_id.clone(), json!({ "space_id": space_id })))
}

fn seed_p4_finance_space(conn: &mut Connection) -> Result<(String, Value), String> {
    let space = create_space(
        conn,
        CreateSpaceInput {
            name: "Finance Ops".to_string(),
            icon: Some("wallet".to_string()),
            ..Default::default()
        },
    )
    .map_err(|e| format!("create_space finance: {}", e))?;
    let space_id = space.id.clone();

    let vendor_type = create_object_type(
        conn,
        CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("vendor".to_string()),
            name: "Vendor".to_string(),
            icon: Some("building".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .map_err(|e| format!("vendor type: {}", e))?;

    let category_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("category".to_string()),
            name: "Category".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Cloud","SaaS","Legal","Office"]"#.to_string()),
            attach_to_type_id: Some(vendor_type.id.clone()),
        },
    )
    .map_err(|e| format!("category prop: {}", e))?;

    let contract_end_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("contract_end".to_string()),
            name: "Contract End".to_string(),
            data_type: "date".to_string(),
            options_json: None,
            attach_to_type_id: Some(vendor_type.id.clone()),
        },
    )
    .map_err(|e| format!("contract_end prop: {}", e))?;

    let monthly_cost_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("monthly_cost".to_string()),
            name: "Monthly Cost (USD)".to_string(),
            data_type: "number".to_string(),
            options_json: None,
            attach_to_type_id: Some(vendor_type.id.clone()),
        },
    )
    .map_err(|e| format!("monthly_cost prop: {}", e))?;

    let auto_renew_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("auto_renew".to_string()),
            name: "Auto Renew".to_string(),
            data_type: "checkbox".to_string(),
            options_json: None,
            attach_to_type_id: Some(vendor_type.id.clone()),
        },
    )
    .map_err(|e| format!("auto_renew prop: {}", e))?;

    let portal_url_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("portal_url".to_string()),
            name: "Portal URL".to_string(),
            data_type: "url".to_string(),
            options_json: None,
            attach_to_type_id: Some(vendor_type.id.clone()),
        },
    )
    .map_err(|e| format!("portal_url prop: {}", e))?;

    let budget_type = create_object_type(
        conn,
        CreateObjectTypeInput {
            space_id: space_id.clone(),
            key: Some("budget_request".to_string()),
            name: "Budget Request".to_string(),
            icon: Some("receipt".to_string()),
            layout: Some("document".to_string()),
            default_properties_json: None,
        },
    )
    .map_err(|e| format!("budget_request type: {}", e))?;

    let dept_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("department".to_string()),
            name: "Department".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Engineering","Product","HR","Operations"]"#.to_string()),
            attach_to_type_id: Some(budget_type.id.clone()),
        },
    )
    .map_err(|e| format!("dept prop: {}", e))?;

    let amount_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("amount".to_string()),
            name: "Amount (USD)".to_string(),
            data_type: "number".to_string(),
            options_json: None,
            attach_to_type_id: Some(budget_type.id.clone()),
        },
    )
    .map_err(|e| format!("amount prop: {}", e))?;

    let status_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("status".to_string()),
            name: "Status".to_string(),
            data_type: "select".to_string(),
            options_json: Some(r#"["Draft","Pending Approval","Approved","Rejected"]"#.to_string()),
            attach_to_type_id: Some(budget_type.id.clone()),
        },
    )
    .map_err(|e| format!("status prop: {}", e))?;

    let due_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("due_date".to_string()),
            name: "Due Date".to_string(),
            data_type: "date".to_string(),
            options_json: None,
            attach_to_type_id: Some(budget_type.id.clone()),
        },
    )
    .map_err(|e| format!("due prop: {}", e))?;

    let vendor_rel_prop = create_property_def(
        conn,
        CreatePropertyDefInput {
            space_id: space_id.clone(),
            key: Some("vendor".to_string()),
            name: "Vendor".to_string(),
            data_type: "relation".to_string(),
            options_json: None,
            attach_to_type_id: Some(budget_type.id.clone()),
        },
    )
    .map_err(|e| format!("vendor rel prop: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(vendor_type.id.clone()),
            name: "Active Vendors".to_string(),
            view_type: "table".to_string(),
            filters_json: None,
            sorts_json: Some(
                json!([{ "propertyId": contract_end_prop.id, "direction": "asc" }]).to_string(),
            ),
            group_by_property_id: None,
            visible_properties_json: Some(
                json!([
                    category_prop.id,
                    monthly_cost_prop.id,
                    contract_end_prop.id,
                    auto_renew_prop.id
                ])
                .to_string(),
            ),
        },
    )
    .map_err(|e| format!("active vendors view: {}", e))?;

    create_view(
        conn,
        CreateViewInput {
            space_id: space_id.clone(),
            source_type_id: Some(budget_type.id.clone()),
            name: "Approval Queue".to_string(),
            view_type: "kanban".to_string(),
            filters_json: None,
            sorts_json: None,
            group_by_property_id: Some(status_prop.id.clone()),
            visible_properties_json: Some(
                json!([
                    dept_prop.id,
                    amount_prop.id,
                    due_prop.id,
                    vendor_rel_prop.id
                ])
                .to_string(),
            ),
        },
    )
    .map_err(|e| format!("approval queue view: {}", e))?;

    let vendors = [
        (
            "AWS Production",
            "Cloud",
            "2027-01-15",
            2400,
            true,
            "https://console.aws.amazon.com",
            "Primary hosting and object storage. Review reserved instances before renewal.",
        ),
        (
            "Notion Workspace (Legacy)",
            "SaaS",
            "2027-01-05",
            450,
            true,
            "https://notion.so",
            "Overlaps with karsabase pilot docs; candidate for consolidation/cancellation.",
        ),
        (
            "Slack Business+",
            "SaaS",
            "2027-06-30",
            600,
            true,
            "https://slack.com",
            "Company chat platform.",
        ),
        (
            "Figma Organization",
            "SaaS",
            "2027-03-01",
            360,
            false,
            "https://figma.com",
            "Design team seats.",
        ),
        (
            "Acme Legal Counsel",
            "Legal",
            "2027-02-10",
            1200,
            false,
            "https://acme-legal.example",
            "Contract review & compliance retainer.",
        ),
        (
            "CoWork Space Jakarta",
            "Office",
            "2027-12-31",
            1800,
            true,
            "https://cowork.example",
            "Dedicated team suite.",
        ),
    ];

    let mut vendor_ids = HashMap::new();
    for (name, cat, end_date, cost, renew, url, note) in vendors {
        let obj = create_object(
            conn,
            CreateObjectInput {
                space_id: space_id.clone(),
                type_id: vendor_type.id.clone(),
                title: Some(name.to_string()),
                icon: Some("building".to_string()),
                folder_path: Some("vendors".to_string()),
            },
        )
        .map_err(|e| format!("create vendor {}: {}", name, e))?;
        let oid = obj.object.id.clone();
        set_prop(conn, &oid, &category_prop.id, json!(cat))?;
        set_prop(conn, &oid, &contract_end_prop.id, json!(end_date))?;
        set_prop(conn, &oid, &monthly_cost_prop.id, json!(cost))?;
        set_prop(conn, &oid, &auto_renew_prop.id, json!(renew))?;
        set_prop(conn, &oid, &portal_url_prop.id, json!(url))?;
        save_md_blocks(conn, &oid, note)?;
        vendor_ids.insert(name.to_string(), oid);
    }

    let requests = [
        (
            "Q1 AWS Capacity Upgrade",
            "Engineering",
            3200,
            "Pending Approval",
            "2026-12-28",
            "AWS Production",
            "Extra staging cluster nodes for Windows CI load tests.",
        ),
        (
            "Figma Design System Add-on",
            "Product",
            480,
            "Approved",
            "2026-12-20",
            "Figma Organization",
            "Additional library seats for contractor.",
        ),
        (
            "Annual Privacy Policy Audit",
            "Operations",
            2500,
            "Approved",
            "2026-12-22",
            "Acme Legal Counsel",
            "External review of local-first security posture.",
        ),
        (
            "Cancel Legacy Notion Seats",
            "Operations",
            0,
            "Draft",
            "2026-12-30",
            "Notion Workspace (Legacy)",
            "Deprovision duplicate workspace before Jan 5 auto-renew.",
        ),
    ];

    let mut req_ids = HashMap::new();
    for (title, dept, amount, status, due, vname, note) in requests {
        let obj = create_object(
            conn,
            CreateObjectInput {
                space_id: space_id.clone(),
                type_id: budget_type.id.clone(),
                title: Some(title.to_string()),
                icon: Some("receipt".to_string()),
                folder_path: Some("requests".to_string()),
            },
        )
        .map_err(|e| format!("create request {}: {}", title, e))?;
        let oid = obj.object.id.clone();
        set_prop(conn, &oid, &dept_prop.id, json!(dept))?;
        set_prop(conn, &oid, &amount_prop.id, json!(amount))?;
        set_prop(conn, &oid, &status_prop.id, json!(status))?;
        set_prop(conn, &oid, &due_prop.id, json!(due))?;
        set_prop(conn, &oid, &vendor_rel_prop.id, json!([vendor_ids[vname]]))?;
        save_md_blocks(conn, &oid, note)?;
        req_ids.insert(title.to_string(), oid);
    }

    let page_type_id = find_type_id(conn, &space_id, "page")?;
    let sop = create_object(
        conn,
        CreateObjectInput {
            space_id: space_id.clone(),
            type_id: page_type_id,
            title: Some("SOP Reimbursement & Approval".to_string()),
            icon: Some("file-text".to_string()),
            folder_path: Some("sop".to_string()),
        },
    )
    .map_err(|e| format!("create sop: {}", e))?;
    save_md_blocks(
        conn,
        &sop.object.id,
        r#"# SOP Reimbursement & Approval

## Threshold Matrix

| Nominal (USD) | Approver Chain |
| :--- | :--- |
| <= $500 | Requester -> Dept Lead -> Finance |
| $501 - $2,500 | Requester -> Dept Lead -> Finance -> VP Ops |
| > $2,500 | Requester -> Dept Lead -> Finance -> CFO |

## Required Attachments Checklist
- [ ] Vendor invoice PDF *(note: karsabase currently lacks native PDF attachment blocks)*
- [ ] Proof of payment screenshot
"#,
    )?;

    let board = create_board_op(
        conn,
        None,
        CreateBoardParams {
            space_id: space_id.clone(),
            title: "Procurement Approval Flow".to_string(),
            folder_path: Some("flows".to_string()),
        },
    )
    .map_err(|e| format!("create fin board: {}", e.message()))?;
    mutate_board_op(
        conn,
        None,
        &board.id,
        &[BoardMutationOp::AddCard {
            id: Some("fin_start".to_string()),
            text: "Requester Submits Budget Request".to_string(),
            x: Some(80.0),
            y: Some(120.0),
            w: Some(240.0),
            h: Some(90.0),
            variant: Some("note".to_string()),
            color: None,
            label: Some("Step 1".to_string()),
        }],
    )
    .map_err(|e| format!("seed fin board: {}", e.message()))?;

    Ok((
        space_id.clone(),
        json!({
            "space_id": space_id,
            "aws_vendor_id": vendor_ids["AWS Production"],
            "aws_upgrade_request_id": req_ids["Q1 AWS Capacity Upgrade"],
            "sop_id": sop.object.id,
            "approval_board_id": board.id,
            "vendor_ids": vendor_ids
        }),
    ))
}

fn main() -> Result<(), String> {
    let sandbox_root = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(".poc-sandbox-wave2"));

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

    let (eng_space_id, p1_meta) = seed_eng_space(&mut conn, &repo_dir)?;
    let (pm_space_id, p2_meta) = seed_pm_space(&mut conn)?;
    let (fin_space_id, p4_meta) = seed_p4_finance_space(&mut conn)?;

    let fin_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "poc-fin-rw".to_string(),
            allowed_space_ids: vec![fin_space_id],
            access: "read_write".to_string(),
            expires_in_days: Some(30),
        },
    )
    .map_err(|e| format!("create fin key: {}", e))?;

    let lead_key = create_api_key(
        &conn,
        CreateApiKeyInput {
            name: "poc-lead-rw".to_string(),
            allowed_space_ids: vec![eng_space_id, pm_space_id],
            access: "read_write".to_string(),
            expires_in_days: Some(30),
        },
    )
    .map_err(|e| format!("create lead key: {}", e))?;

    let manifest = json!({
        "sandbox_root": sandbox_root.to_string_lossy(),
        "data_dir": data_dir.to_string_lossy(),
        "db_path": db_path.to_string_lossy(),
        "p1_eng": p1_meta,
        "p2_pm": p2_meta,
        "p4_fin": p4_meta,
        "keys": {
            "poc_fin_rw": fin_key.plaintext_key,
            "poc_lead_rw": lead_key.plaintext_key
        }
    });

    let manifest_path = sandbox_root.join("manifest.json");
    write_text(
        &manifest_path,
        &serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?,
    )?;

    println!("Wave 2 PoC sandbox seeded successfully!");
    println!("Data dir : {}", data_dir.display());
    println!("Git repo : {}", repo_dir.display());
    println!("Manifest : {}", manifest_path.display());
    Ok(())
}
