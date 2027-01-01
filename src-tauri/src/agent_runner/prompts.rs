use crate::board_ops::inspect_board_summary;
use crate::db::{export_object_markdown, get_board, get_object_detail};
use rusqlite::Connection;
use std::path::Path;

pub const MODE_ARCHITECT: &str = "architect";
pub const MODE_ROADMAP: &str = "roadmap";
pub const MODE_TASK_BUILD: &str = "task_build";

fn list_repo_tree_shallow(root: &Path) -> String {
    if !root.is_dir() {
        return "(directory not found)".to_string();
    }
    let ignored = [
        ".git",
        ".karsabase",
        "node_modules",
        "target",
        "dist",
        "build",
        "__pycache__",
        ".next",
        ".svelte-kit",
    ];
    let mut lines: Vec<String> = Vec::new();
    let Ok(entries) = std::fs::read_dir(root) else {
        return "(unreadable)".to_string();
    };
    let mut items: Vec<_> = entries.filter_map(Result::ok).collect();
    items.sort_by_key(|e| e.file_name());

    for entry in items.into_iter().take(40) {
        let name = entry.file_name().to_string_lossy().to_string();
        if ignored.iter().any(|ig| ig.eq_ignore_ascii_case(&name)) {
            continue;
        }
        let is_dir = entry.file_type().map(|t| t.is_dir()).unwrap_or(false);
        if is_dir {
            lines.push(format!("- {}/", name));
            if let Ok(sub_entries) = std::fs::read_dir(entry.path()) {
                let mut subs: Vec<_> = sub_entries.filter_map(Result::ok).collect();
                subs.sort_by_key(|e| e.file_name());
                for sub in subs.into_iter().take(12) {
                    let sname = sub.file_name().to_string_lossy().to_string();
                    if ignored.iter().any(|ig| ig.eq_ignore_ascii_case(&sname)) {
                        continue;
                    }
                    let sub_dir = sub.file_type().map(|t| t.is_dir()).unwrap_or(false);
                    lines.push(format!("  - {}{}", sname, if sub_dir { "/" } else { "" }));
                }
            }
        } else {
            lines.push(format!("- {}", name));
        }
    }
    if lines.is_empty() {
        "(empty repository)".to_string()
    } else {
        lines.join("\n")
    }
}

fn find_first_board_summary(
    conn: &Connection,
    space_id: &str,
    preferred_id: Option<&str>,
) -> Option<(String, String)> {
    let board_id: String = if let Some(pid) = preferred_id {
        conn.query_row(
            "SELECT o.id FROM objects o JOIN object_types t ON t.id = o.type_id
             WHERE o.id = ?1 AND o.space_id = ?2 AND t.layout = 'board' AND o.is_archived = 0
             LIMIT 1",
            rusqlite::params![pid, space_id],
            |r| r.get(0),
        )
        .ok()?
    } else {
        conn.query_row(
            "SELECT o.id FROM objects o JOIN object_types t ON t.id = o.type_id
             WHERE o.space_id = ?1 AND t.layout = 'board' AND o.is_archived = 0
             ORDER BY o.updated_at DESC
             LIMIT 1",
            [space_id],
            |r| r.get(0),
        )
        .ok()?
    };

    let board = get_board(conn, &board_id).ok()?;
    let detail = get_object_detail(conn, &board_id).ok()?;
    let summary =
        inspect_board_summary(&board.doc_json, &detail.object.title, board.schema_version).ok()?;
    let summary_json = serde_json::to_string_pretty(&summary).ok()?;
    Some((board_id, summary_json))
}

fn find_brief_markdown(conn: &Connection, space_id: &str) -> Option<String> {
    let brief_id: String = conn
        .query_row(
            "SELECT o.id FROM objects o JOIN object_types t ON t.id = o.type_id
             WHERE o.space_id = ?1 AND t.key = 'brief' AND o.is_archived = 0
             ORDER BY o.updated_at DESC
             LIMIT 1",
            [space_id],
            |r| r.get(0),
        )
        .ok()?;
    export_object_markdown(conn, &brief_id).ok()
}

fn list_object_titles_by_type(conn: &Connection, space_id: &str, type_key: &str) -> Vec<String> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT o.id, o.title FROM objects o JOIN object_types t ON t.id = o.type_id
         WHERE o.space_id = ?1 AND t.key = ?2 AND o.is_archived = 0
         ORDER BY o.updated_at DESC",
    ) else {
        return Vec::new();
    };
    stmt.query_map(rusqlite::params![space_id, type_key], |r| {
        Ok(format!(
            "- {} (id: {})",
            r.get::<_, String>(1)?,
            r.get::<_, String>(0)?
        ))
    })
    .ok()
    .map(|rows| rows.filter_map(Result::ok).collect())
    .unwrap_or_default()
}

fn load_accepted_adrs(conn: &Connection, space_id: &str) -> Vec<String> {
    let Ok(mut stmt) = conn.prepare(
        "SELECT o.id FROM objects o JOIN object_types t ON t.id = o.type_id
         WHERE o.space_id = ?1 AND t.key = 'decision' AND o.is_archived = 0
         ORDER BY o.updated_at DESC",
    ) else {
        return Vec::new();
    };
    let ids: Vec<String> = stmt
        .query_map([space_id], |r| r.get(0))
        .ok()
        .map(|rows| rows.filter_map(Result::ok).collect())
        .unwrap_or_default();

    let mut accepted = Vec::new();
    let mut fallback_all = Vec::new();
    for id in ids.into_iter().take(12) {
        if let Ok(md) = export_object_markdown(conn, &id) {
            if md.contains("decision_status: \"Accepted\"")
                || md.contains("decision_status: Accepted")
            {
                accepted.push(md);
            } else {
                fallback_all.push(md);
            }
        }
    }
    if accepted.is_empty() {
        fallback_all.into_iter().take(5).collect()
    } else {
        accepted
    }
}

fn find_linked_spec_markdown(conn: &Connection, task_id: &str) -> Option<String> {
    let detail = get_object_detail(conn, task_id).ok()?;
    let spec_prop_id: String = conn
        .query_row(
            "SELECT id FROM property_defs WHERE space_id = ?1 AND key = 'spec' LIMIT 1",
            [&detail.object.space_id],
            |r| r.get(0),
        )
        .ok()?;
    let pv = detail
        .property_values
        .iter()
        .find(|p| p.property_id == spec_prop_id)?;
    let val: serde_json::Value = serde_json::from_str(&pv.value_json).ok()?;
    let target_id = val.as_str()?.trim();
    if target_id.is_empty() {
        return None;
    }
    export_object_markdown(conn, target_id).ok()
}

/// Compiles a stage-gated prompt for `architect`, `roadmap`, or `task_build` modes.
/// Returns `raw_prompt` unchanged for `"custom"` mode.
pub(crate) fn compile_stage_prompt(
    conn: &Connection,
    space_id: &str,
    mode: &str,
    target_object_id: Option<&str>,
    repo_root: &Path,
    raw_prompt: &str,
) -> String {
    match mode {
        MODE_ARCHITECT => compile_architect_prompt(repo_root, raw_prompt),
        MODE_ROADMAP => compile_roadmap_prompt(conn, space_id, target_object_id, raw_prompt),
        MODE_TASK_BUILD => compile_task_build_prompt(conn, space_id, target_object_id, raw_prompt),
        _ => raw_prompt.to_string(),
    }
}

fn compile_architect_prompt(repo_root: &Path, user_idea: &str) -> String {
    let tree = list_repo_tree_shallow(repo_root);
    format!(
        r#"You are the Principal Software Architect running inside **karsabase** (Gate 1 · Architect Discovery).

## Guardrails (STRICT)
- **DO NOT create or modify application source code** in this stage.
- You may inspect repository files (read-only) and mutate the karsabase blueprint ONLY via `karsabase-cli` (which is already configured with `KARSABASE_API_KEY`, `KARSABASE_SPACE`, and `KARSABASE_DB_PATH` in your environment).

## Repository snapshot
```
{tree}
```

## User idea
{user_idea}

## Instructions
1. If key architectural choices are still ambiguous (platform, auth, storage/DB, core MVP scope), ask **at most 3 concise multiple-choice questions** using this exact fenced JSON block and then STOP to wait for the user's answers:

```karsabase-questions
{{
  "questions": [
    {{
      "id": "q1",
      "question": "Short clear question?",
      "options": ["Option A", "Option B", "Option C"]
    }}
  ]
}}
```

2. Once the direction is clear (or if the user's prompt already specifies enough), immediately build the initial blueprint using `karsabase-cli`:
   - Create `Project Brief`:
     `karsabase-cli doc create --title "Project Brief" --type brief --body "<markdown with Problem, Target User, MVP Scope vs Out-of-Scope table>"`
   - Create `Architecture Map` board:
     `karsabase-cli board create --title "Architecture Map" --folder boards`
   - Populate it left-to-right using groups and cards (auto-layout handles coordinates cleanly when omitted):
     - `karsabase-cli board add-group "Architecture Map" --label "1 · User Flow" --color amber`
     - `karsabase-cli board add-group "Architecture Map" --label "2 · Core Modules" --color blue`
     - `karsabase-cli board add-group "Architecture Map" --label "3 · Data & API" --color green`
     - `karsabase-cli board add-card "Architecture Map" --group <group_id> --text "<concise module>"`
     - `karsabase-cli board connect "Architecture Map" --from <id1> --to <id2> --label "<flow>"`
3. End with a short summary telling the user to review/adjust the visual board before clicking **Generate Roadmap**."#
    )
}

fn compile_roadmap_prompt(
    conn: &Connection,
    space_id: &str,
    target_board_id: Option<&str>,
    user_instruction: &str,
) -> String {
    let board_section = match find_first_board_summary(conn, space_id, target_board_id) {
        Some((bid, json)) => format!("Board ID: `{bid}`\n```json\n{json}\n```"),
        None => "(No board found in this space yet.)".to_string(),
    };
    let brief_section = find_brief_markdown(conn, space_id)
        .unwrap_or_else(|| "(No Project Brief found yet.)".to_string());
    let existing_specs = list_object_titles_by_type(conn, space_id, "spec");
    let existing_adrs = list_object_titles_by_type(conn, space_id, "decision");
    let existing_tasks = list_object_titles_by_type(conn, space_id, "task");

    format!(
        r#"You are the Technical Lead running inside **karsabase** (Gate 2 · Roadmap & Specs).

## Guardrails (STRICT)
- **DO NOT create or modify application source code** in this stage.
- Only create/update blueprint objects using `karsabase-cli` (pre-configured via env vars).
- Do not duplicate items that already exist below.

## Project Brief
{brief_section}

## Current Architecture Board (Source of Truth)
{board_section}

## Existing Objects
Specs:
{specs}

Decisions (ADRs):
{adrs}

Tasks:
{tasks}

## User instruction
{user_instruction}

## Instructions
1. Ensure at least one `ADR-001 · Tech Stack & Constraints` (`--type decision --folder decisions --props-json '{{"decision_status":"Proposed"}}'`) captures stack choices and boundaries.
2. For each major module/group on the Architecture Board, create a focused `Spec` (`--type spec --folder specs --props-json '{{"spec_status":"Draft","phase":"Phase 1 · Foundation"}}'`) containing a short Mermaid flowchart, data model/interfaces, and checkbox acceptance criteria. Link each spec onto the board group with `karsabase-cli board add-ref <board_id> --object-id <spec_id> --group <group_id>`.
3. Break execution into ordered `Task` items (`--type task --folder tasks`) across:
   - `"Phase 1 · Foundation"`
   - `"Phase 2 · Core MVP"`
   - `"Phase 3 · Polish"`
   Set the very first actionable task to `"status":"Ready"` and the rest to `"status":"Backlog"`.
4. Finish with a concise roadmap summary showing the recommended build order."#,
        specs = if existing_specs.is_empty() {
            "(none)".to_string()
        } else {
            existing_specs.join("\n")
        },
        adrs = if existing_adrs.is_empty() {
            "(none)".to_string()
        } else {
            existing_adrs.join("\n")
        },
        tasks = if existing_tasks.is_empty() {
            "(none)".to_string()
        } else {
            existing_tasks.join("\n")
        },
    )
}

fn compile_task_build_prompt(
    conn: &Connection,
    space_id: &str,
    target_task_id: Option<&str>,
    user_instruction: &str,
) -> String {
    let task_id = target_task_id.unwrap_or("");
    let task_md = if !task_id.is_empty() {
        export_object_markdown(conn, task_id)
            .unwrap_or_else(|_| "(Task markdown could not be loaded.)".to_string())
    } else {
        "(No task ID specified.)".to_string()
    };
    let spec_md = if !task_id.is_empty() {
        find_linked_spec_markdown(conn, task_id)
            .unwrap_or_else(|| "(No linked spec on this task.)".to_string())
    } else {
        "(none)".to_string()
    };
    let adrs = load_accepted_adrs(conn, space_id);
    let adr_section = if adrs.is_empty() {
        "(No ADRs recorded yet.)".to_string()
    } else {
        adrs.join("\n---\n")
    };
    let board_summary = find_first_board_summary(conn, space_id, None)
        .map(|(_, json)| json)
        .unwrap_or_else(|| "(No board.)".to_string());

    format!(
        r#"You are the Implementation Engineer running inside **karsabase** (Gate 3 · Scoped Task Build).

## Guardrails (STRICT)
- Implement **ONLY** the scope and acceptance criteria of the target Task below.
- Respect all Architecture Decisions (ADRs) and do not perform unrelated refactors.
- Use `karsabase-cli` (pre-configured via env vars) to keep the task status accurate.

## Target Task (ID: `{task_id}`)
{task_md}

## Linked Feature Spec
{spec_md}

## Active Architecture Decisions (ADRs)
{adr_section}

## Architecture Board Summary
```json
{board_summary}
```

## User instruction
{user_instruction}

## Execution steps
1. Mark task as In Progress:
   `karsabase-cli doc update {task_id} --props-json '{{"status":"In Progress"}}'`
2. Implement the task in the repository and run the relevant check/test commands.
3. Mark task ready for Review:
   `karsabase-cli doc update {task_id} --props-json '{{"status":"Review"}}'`
4. Provide a concise final summary listing modified files and verification command results."#
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::{
        configure_connection, create_object, run_migrations, seed_defaults_if_empty,
        set_property_value, CreateObjectInput, SetPropertyValueInput,
    };
    use rusqlite::Connection;

    #[test]
    fn task_build_prompt_includes_task_spec_adr_and_board_context() {
        let conn = Connection::open_in_memory().expect("mem db");
        configure_connection(&conn).expect("cfg");
        run_migrations(&conn).expect("migrate");
        seed_defaults_if_empty(&conn).expect("seed");
        let snap = crate::db::load_workspace_snapshot(&conn).unwrap();
        let task = snap
            .objects
            .iter()
            .find(|o| o.title == "Review Architecture Map & lock ADRs")
            .expect("task");

        let prompt = compile_stage_prompt(
            &conn,
            &snap.active_space_id,
            MODE_TASK_BUILD,
            Some(&task.id),
            Path::new("."),
            "Execute this task.",
        );
        assert!(prompt.contains("Review Architecture Map & lock ADRs"));
        assert!(prompt.contains("Spec · Core Workflow"));
        assert!(prompt.contains("ADR-001"));
        assert!(prompt.contains("Architecture Map"));
        assert!(prompt.contains("In Progress"));
        assert!(prompt.contains("Review"));

        let arch_prompt = compile_stage_prompt(
            &conn,
            &snap.active_space_id,
            MODE_ARCHITECT,
            None,
            Path::new("."),
            "Build a todo app",
        );
        assert!(arch_prompt.contains("DO NOT create or modify application source code"));
        assert!(arch_prompt.contains("karsabase-questions"));

        let roadmap_prompt = compile_stage_prompt(
            &conn,
            &snap.active_space_id,
            MODE_ROADMAP,
            None,
            Path::new("."),
            "Generate roadmap",
        );
        assert!(roadmap_prompt.contains("DO NOT create or modify application source code"));
        assert!(roadmap_prompt.contains("Phase 1 · Foundation"));

        // Verify custom mode passes through verbatim.
        let custom = compile_stage_prompt(
            &conn,
            &snap.active_space_id,
            "custom",
            None,
            Path::new("."),
            "raw prompt",
        );
        assert_eq!(custom, "raw prompt");

        // Ensure extra task with no linked spec still compiles cleanly.
        let task_type = snap.object_types.iter().find(|t| t.key == "task").unwrap();
        let extra = create_object(
            &conn,
            CreateObjectInput {
                space_id: snap.active_space_id.clone(),
                type_id: task_type.id.clone(),
                title: Some("Standalone".to_string()),
                icon: None,
                folder_path: None,
            },
        )
        .unwrap();
        let status_prop = snap
            .property_defs
            .iter()
            .find(|p| p.key == "status")
            .unwrap();
        set_property_value(
            &conn,
            SetPropertyValueInput {
                object_id: extra.object.id.clone(),
                property_id: status_prop.id.clone(),
                value_json: "\"Ready\"".to_string(),
            },
        )
        .unwrap();
        let p2 = compile_stage_prompt(
            &conn,
            &snap.active_space_id,
            MODE_TASK_BUILD,
            Some(&extra.object.id),
            Path::new("."),
            "Go",
        );
        assert!(p2.contains("No linked spec"));
    }
}
