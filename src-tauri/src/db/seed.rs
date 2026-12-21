use super::*;
use rusqlite::{params, Connection, Result};
use uuid::Uuid;

pub(super) fn ensure_board_type(conn: &Connection, space_id: &str) -> Result<()> {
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
pub(super) fn seed_space_defaults(conn: &Connection, space_id: &str) -> Result<String> {
    let status_prop_id = Uuid::new_v4().to_string();
    let priority_prop_id = Uuid::new_v4().to_string();
    let due_prop_id = Uuid::new_v4().to_string();
    let tags_prop_id = Uuid::new_v4().to_string();
    let url_prop_id = Uuid::new_v4().to_string();

    let props = [
        (
            &status_prop_id,
            "status",
            "Status",
            "select",
            r#"["Todo","In Progress","Done"]"#,
        ),
        (
            &priority_prop_id,
            "priority",
            "Priority",
            "select",
            r#"["Low","Medium","High"]"#,
        ),
        (&due_prop_id, "due_date", "Due Date", "date", "[]"),
        (&tags_prop_id, "tags", "Tags", "multi_select", "[]"),
        (&url_prop_id, "url", "URL", "url", "[]"),
    ];

    for (id, key, name, data_type, options) in props {
        conn.execute(
            "INSERT INTO property_defs (id, space_id, key, name, data_type, options_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, space_id, key, name, data_type, options],
        )?;
    }

    let page_type_id = Uuid::new_v4().to_string();
    let task_type_id = Uuid::new_v4().to_string();
    let bookmark_type_id = Uuid::new_v4().to_string();
    let board_type_id = Uuid::new_v4().to_string();

    let types = [
        (
            &page_type_id,
            "page",
            "Page",
            "file-text",
            format!(r#"["{}"]"#, tags_prop_id),
            "document",
        ),
        (
            &task_type_id,
            "task",
            "Task",
            "check-square",
            format!(
                r#"["{}","{}","{}","{}"]"#,
                status_prop_id, priority_prop_id, due_prop_id, tags_prop_id
            ),
            "task",
        ),
        (
            &bookmark_type_id,
            "bookmark",
            "Bookmark",
            "bookmark",
            format!(r#"["{}","{}"]"#, url_prop_id, tags_prop_id),
            "card",
        ),
        (
            &board_type_id,
            "board",
            "Board",
            "layout-dashboard",
            format!(r#"["{}"]"#, tags_prop_id),
            "board",
        ),
    ];

    for (id, key, name, icon, default_props, layout) in types {
        conn.execute(
            "INSERT INTO object_types (id, space_id, key, name, icon, default_properties_json, layout)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, space_id, key, name, icon, default_props, layout],
        )?;
    }

    // Seed default views for Tasks (Table + Kanban grouped by Status).
    conn.execute(
        "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
         VALUES (?1, ?2, ?3, 'All', 'table', '[]', '[]', NULL, ?4)",
        params![
            Uuid::new_v4().to_string(),
            space_id,
            task_type_id,
            format!(r#"["{}","{}","{}"]"#, status_prop_id, priority_prop_id, due_prop_id)
        ],
    )?;

    conn.execute(
        "INSERT INTO views (id, space_id, source_type_id, name, view_type, filters_json, sorts_json, group_by_property_id, visible_properties_json)
         VALUES (?1, ?2, ?3, 'Board', 'kanban', '[]', '[]', ?4, ?5)",
        params![
            Uuid::new_v4().to_string(),
            space_id,
            task_type_id,
            status_prop_id,
            format!(r#"["{}","{}"]"#, priority_prop_id, due_prop_id)
        ],
    )?;

    Ok(page_type_id)
}

struct SeedBlock {
    block_type: &'static str,
    text: &'static str,
    props_json: &'static str,
}

#[allow(clippy::too_many_arguments)]
fn seed_onboarding_doc(
    conn: &Connection,
    space_id: &str,
    type_id: &str,
    title: &str,
    icon: &str,
    folder_path: &str,
    now: i64,
    blocks: &[SeedBlock],
) -> Result<String> {
    let object_id = Uuid::new_v4().to_string();
    conn.execute(
        "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, is_archived, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8)",
        params![object_id, space_id, type_id, title, icon, folder_path, now, now],
    )?;

    let mut fts_parts: Vec<&str> = Vec::new();
    for (position, blk) in blocks.iter().enumerate() {
        let content_json = if blk.block_type == "divider" || blk.block_type == "table" {
            "[]".to_string()
        } else {
            serde_json::json!([{ "text": blk.text }]).to_string()
        };
        conn.execute(
            "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
             VALUES (?1, ?2, NULL, ?3, ?4, ?5, ?6)",
            params![
                Uuid::new_v4().to_string(),
                object_id,
                position as i64,
                blk.block_type,
                content_json,
                blk.props_json,
            ],
        )?;
        if !blk.text.is_empty() {
            fts_parts.push(blk.text);
        }
    }

    conn.execute(
        "INSERT INTO objects_fts (object_id, title, body) VALUES (?1, ?2, ?3)",
        params![object_id, title, fts_parts.join("\n")],
    )?;

    Ok(object_id)
}

pub fn seed_defaults_if_empty(conn: &Connection) -> Result<()> {
    let space_count: i64 = conn.query_row("SELECT COUNT(*) FROM spaces", [], |row| row.get(0))?;
    if space_count > 0 {
        return Ok(());
    }

    let now = now_epoch_secs();
    let space_id = Uuid::new_v4().to_string();

    conn.execute(
        "INSERT INTO spaces (id, name, icon, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![space_id, "Personal Space", "sparkles", now, now],
    )?;

    let page_type_id = seed_space_defaults(conn, &space_id)?;

    // Create the Getting Started folder for onboarding guides.
    conn.execute(
        "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![Uuid::new_v4().to_string(), space_id, "Getting Started", now],
    )?;

    // 1. Welcome page at root so the workspace opens with immediate orientation.
    seed_onboarding_doc(
        conn,
        &space_id,
        &page_type_id,
        "Welcome to karsabase",
        "sparkles",
        "",
        now,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Local-first object workspace built with Tauri, Svelte 5, and SQLite. Everything stays on your computer — fast, private, and offline-ready.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "What's inside the Getting Started folder",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Editor & Rich Blocks — headings, checklists, tables, syntax-highlighted code, and live Mermaid diagrams.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Objects, Tasks & Views — organize Pages, Tasks, Bookmarks, and Boards with Tags plus Table, Kanban, List, and Gallery views.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Canvas Boards & Linked Folders — sketch freely on infinite boards or sync directly with local Markdown folders.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Shortcuts & AI / MCP Integration — move quickly with keyboard shortcuts and connect AI agents safely via MCP or Local API.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "divider",
                text: "",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Quick start checklist",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "todo",
                text: "Open the Getting Started folder in the sidebar to explore each feature guide.",
                props_json: r#"{"checked":false}"#,
            },
            SeedBlock {
                block_type: "todo",
                text: "Type / inside any editor line to open the slash command menu.",
                props_json: r#"{"checked":false}"#,
            },
            SeedBlock {
                block_type: "todo",
                text: "Press Ctrl+K to jump between docs, commands, and actions.",
                props_json: r#"{"checked":false}"#,
            },
            SeedBlock {
                block_type: "todo",
                text: "Archive or delete these starter docs whenever you are ready to build your own space.",
                props_json: r#"{"checked":false}"#,
            },
        ],
    )?;

    // 2. Editor & Rich Blocks
    seed_onboarding_doc(
        conn,
        &space_id,
        &page_type_id,
        "Editor & Rich Blocks",
        "page",
        "Getting Started",
        now + 1,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "karsabase uses a block-based editor that feels like plain text and exports cleanly to Markdown. Type / on any empty line to insert a block, or @ to mention another object.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Formatting & structure",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Headings (H1–H3) automatically populate the heading outline.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Bullet lists, numbered lists, checklists, quotes, and dividers keep long notes scannable.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "quote",
                text: "Tip: You can import existing .md files from the sidebar or export any document back to Markdown anytime.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Tables",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "table",
                text: "",
                props_json: r#"{"headers":["Block","How to insert","Best for"],"rows":[["Heading","/h1, /h2, /h3","Structuring sections"],["Checklist","/todo","Action items & steps"],["Code Block","/code","Snippets with highlighting"],["Mermaid","/mermaid","Flowcharts & diagrams"],["Table","/table","Structured comparisons"]]}"#,
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Code & Mermaid diagrams",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "code",
                text: "const workspace = {\n  name: \"karsabase\",\n  storage: \"SQLite (local-first)\",\n  diagrams: \"Mermaid live preview\",\n};",
                props_json: r#"{"language":"typescript","title":"example.ts"}"#,
            },
            SeedBlock {
                block_type: "code",
                text: "flowchart LR\n  A[Idea] --> B[Note / Page]\n  B --> C[Task]\n  B --> D[Canvas Board]\n  C --> E[Done]",
                props_json: r#"{"language":"mermaid","title":"Workflow"}"#,
            },
        ],
    )?;

    // 3. Objects, Tasks & Views
    seed_onboarding_doc(
        conn,
        &space_id,
        &page_type_id,
        "Objects, Tasks & Views",
        "layers",
        "Getting Started",
        now + 2,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Every item in karsabase is an object with a type and optional properties. Instead of forcing everything into flat files, you can combine long-form docs with structured data.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Built-in object types",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "table",
                text: "",
                props_json: r#"{"headers":["Type","Default Properties","Use Case"],"rows":[["Page","Tags","Docs, notes, guides, project specs"],["Task","Status, Priority, Due Date, Tags","Trackable work items"],["Bookmark","URL, Tags","Saved links & references"],["Board","Tags","Freeform canvas for diagrams & cards"]]}"#,
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Collection views",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "numbered_list",
                text: "Table View — inspect and edit properties side by side across all objects of a type.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "numbered_list",
                text: "Kanban View — group Tasks by Status (Todo, In Progress, Done) and drag items between columns.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "numbered_list",
                text: "List & Gallery Views — browse collections quickly with clean layouts.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "quote",
                text: "Use the Inspector panel on the right to view or update any object's properties without leaving the editor.",
                props_json: "{}",
            },
        ],
    )?;

    // 4. Canvas Boards & Linked Folders
    seed_onboarding_doc(
        conn,
        &space_id,
        &page_type_id,
        "Canvas Boards & Linked Folders",
        "board",
        "Getting Started",
        now + 3,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "Need space to think visually or want your notes to stay directly on disk as Markdown files? karsabase supports both.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Canvas Boards",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Create a Board object to get an infinite zoomable canvas with a minimap.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Add Markdown cards, sketch freehand strokes with pen and eraser tools, and convert cards into Note objects.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Drag existing objects straight from the sidebar onto a board to link them visually.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Live Folder Spaces",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Open the Spaces menu to link any local folder as a live karsabase space.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "karsabase watches files on disk and alerts you before overwriting external edits.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "You can also copy Markdown files into the local SQLite database if you prefer an all-in-one vault.",
                props_json: "{}",
            },
        ],
    )?;

    // 5. Shortcuts & AI / MCP Integration
    seed_onboarding_doc(
        conn,
        &space_id,
        &page_type_id,
        "Shortcuts & AI / MCP Integration",
        "keyboard",
        "Getting Started",
        now + 4,
        &[
            SeedBlock {
                block_type: "paragraph",
                text: "karsabase is designed for fast keyboard navigation and safe local-first integration with AI coding agents.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Essential shortcuts",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "table",
                text: "",
                props_json: r#"{"headers":["Shortcut","Action"],"rows":[["Ctrl + K","Open Command Palette & global search"],["/ (in editor)","Open Slash Menu to insert blocks"],["@ (in editor)","Mention and link another object"],["Settings → Shortcuts","View the complete shortcut reference"]]}"#,
            },
            SeedBlock {
                block_type: "heading_2",
                text: "Local API, CLI & MCP",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Open Settings → AI & Local API to connect tools like Claude Code, Codex, or Gemini CLI.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "bullet_list",
                text: "Scoped API keys let you control exactly which spaces an AI agent can read or update.",
                props_json: "{}",
            },
            SeedBlock {
                block_type: "code",
                text: "# Run the karsabase MCP server over stdio\nkarsabase-cli mcp --api-key <YOUR_KARSABASE_API_KEY>",
                props_json: r#"{"language":"bash","title":"terminal","variant":"terminal"}"#,
            },
            SeedBlock {
                block_type: "quote",
                text: "Your data stays on this computer. External agents only see what you explicitly approve.",
                props_json: "{}",
            },
        ],
    )?;

    Ok(())
}
