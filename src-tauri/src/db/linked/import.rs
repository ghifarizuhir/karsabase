use crate::db::*;
use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use uuid::Uuid;

pub fn is_ignored_import_dir(segment: &str) -> bool {
    if segment.starts_with('.') {
        return true;
    }
    matches!(
        segment.to_ascii_lowercase().as_str(),
        "node_modules" | "target" | "dist" | "build" | "__pycache__"
    )
}

pub fn is_supported_import_filename(filename: &str) -> bool {
    let lower = filename.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown") || lower.ends_with(".txt")
}

pub fn strip_supported_extension(filename: &str) -> String {
    let lower = filename.to_ascii_lowercase();
    let trimmed = if lower.ends_with(".markdown") {
        &filename[..filename.len() - 9]
    } else if lower.ends_with(".txt") {
        &filename[..filename.len() - 4]
    } else if lower.ends_with(".md") {
        &filename[..filename.len() - 3]
    } else {
        filename
    };
    let clean = trimmed.trim();
    if clean.is_empty() {
        "Untitled".to_string()
    } else {
        clean.to_string()
    }
}

/// Atomically creates a new Space seeded with defaults and imports all supported
/// Markdown/text files from the supplied folder entries, recording subfolder paths
/// in the `tags` property and synchronizing FTS5.
pub fn import_space_from_folder(
    conn: &mut Connection,
    input: ImportSpaceFromFolderInput,
) -> Result<ImportSpaceFromFolderResult> {
    let space_name = input.space_name.trim().to_string();
    if space_name.is_empty() {
        return Err(invalid_input("space name cannot be empty"));
    }
    let icon = input
        .icon
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("")
        .to_string();

    struct PreparedFile {
        sort_key: String,
        title: String,
        folder_tag: Option<String>,
        content: String,
    }

    let mut accepted: Vec<PreparedFile> = Vec::new();
    let mut skipped_count: usize = 0;

    for file in input.files {
        let normalized = file.relative_path.replace('\\', "/");
        let segments: Vec<&str> = normalized
            .split('/')
            .map(str::trim)
            .filter(|s| !s.is_empty() && *s != ".")
            .collect();
        if segments.is_empty() {
            skipped_count += 1;
            continue;
        }
        let filename = segments[segments.len() - 1];
        let dir_parts = &segments[..segments.len() - 1];
        if dir_parts.iter().any(|seg| is_ignored_import_dir(seg))
            || !is_supported_import_filename(filename)
            || dir_parts.contains(&"..")
        {
            skipped_count += 1;
            continue;
        }

        let folder_tag = if dir_parts.is_empty() {
            None
        } else {
            Some(dir_parts.join("/"))
        };
        accepted.push(PreparedFile {
            sort_key: segments.join("/").to_ascii_lowercase(),
            title: strip_supported_extension(filename),
            folder_tag,
            content: file.content,
        });
    }

    if accepted.is_empty() {
        return Err(invalid_input(
            "no supported markdown or text files found in folder",
        ));
    }

    accepted.sort_by(|a, b| a.sort_key.cmp(&b.sort_key));

    let now = now_epoch_secs();
    let space_id = Uuid::new_v4().to_string();
    let tx = conn.transaction()?;

    tx.execute(
        "INSERT INTO spaces (id, name, icon, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![space_id, space_name, icon, now, now],
    )?;

    let page_type_id = seed_space_defaults(&tx, &space_id)?;

    let mut first_object_id: Option<String> = None;
    let imported_count = accepted.len();

    for (idx, item) in accepted.into_iter().enumerate() {
        let object_id = Uuid::new_v4().to_string();
        if first_object_id.is_none() {
            first_object_id = Some(object_id.clone());
        }
        // Give earlier sorted items slightly higher updated_at so ordering stays intuitive.
        let ts = now + (imported_count.saturating_sub(idx) as i64);
        let folder_path = item.folder_tag.unwrap_or_default();

        for anc in collect_ancestor_paths(&folder_path) {
            tx.execute(
                "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![Uuid::new_v4().to_string(), space_id, anc, now],
            )?;
        }

        tx.execute(
            "INSERT INTO objects (id, space_id, type_id, title, icon, folder_path, is_archived, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8)",
            params![object_id, space_id, page_type_id, item.title, "", folder_path, ts, ts],
        )?;

        let blocks = parse_markdown_to_blocks(&item.content);
        for (pos, b) in blocks.into_iter().enumerate() {
            let block_id = Uuid::new_v4().to_string();
            tx.execute(
                "INSERT INTO blocks (id, object_id, parent_block_id, position, block_type, content_json, props_json)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![
                    block_id,
                    object_id,
                    b.parent_block_id,
                    pos as i64,
                    b.block_type,
                    b.content_json,
                    b.props_json
                ],
            )?;
        }

        sync_object_fts(&tx, &object_id)?;
    }

    tx.commit()?;

    Ok(ImportSpaceFromFolderResult {
        space: Space {
            id: space_id,
            name: space_name,
            icon,
            source_kind: "db".to_string(),
            root_path: None,
            repo_root: None,
            created_at: now,
            updated_at: now,
        },
        imported_count,
        skipped_count,
        first_object_id,
    })
}
