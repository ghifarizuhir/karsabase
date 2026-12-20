use super::SpaceTemplateInfo;

pub(super) const GETTING_STARTED_MD: &str = "\
# Getting Started

Welcome to your new karsabase space! Everything here is local-first and fully editable.

## Quick Tips
- Press `/` in the editor to insert headings, todos, tables, code blocks, or Mermaid diagrams.
- Mention another object with `@` to build automatic backlinks.
- Press `Ctrl + K` to search across documents and boards.
- Connect AI agents safely in **Settings → AI & Local API** using scoped API keys.
";

pub(super) fn info() -> SpaceTemplateInfo {
    SpaceTemplateInfo {
        key: "blank".to_string(),
        name: "Blank Space".to_string(),
        tagline: "Flexible starter with Page, Note, Task, Bookmark, and Board.".to_string(),
        icon: "✨".to_string(),
        recommended_for: "Custom workflows from scratch".to_string(),
        default_space_name: "New Space".to_string(),
        landing_type_key: None,
        object_type_names: vec![
            "Page".to_string(),
            "Note".to_string(),
            "Task".to_string(),
            "Bookmark".to_string(),
            "Board".to_string(),
        ],
        view_names: vec!["All (Table)".to_string(), "Board (Kanban)".to_string()],
        folders: Vec::new(),
        sample_doc_titles: vec!["Getting Started".to_string()],
        sample_board_title: None,
    }
}
