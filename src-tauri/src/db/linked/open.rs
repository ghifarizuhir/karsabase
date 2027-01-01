use super::sync::sync_linked_space;
use crate::db::*;
use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use uuid::Uuid;

const DEFAULT_BLUEPRINT_SUBDIR: &str = ".karsabase";
const BLUEPRINT_STANDARD_DIRS: &[&str] = &["specs", "tasks", "decisions", "boards"];

/// Opens a local directory as a hybrid Linked Folder Space (files on disk are the
/// single source of truth; SQLite holds the FTS5/tree/UI cache).
///
/// When `is_repo_root` is `true` (or omitted for a directory that isn't already `.karsabase`),
/// `repo_root` is stored separately and `<repo_root>/<blueprint_subdir>` (default `.karsabase`)
/// becomes the watched blueprint `root_path` so root repo docs like `README.md` are never indexed
/// as blueprint objects.
///
/// Passing `is_repo_root: Some(false)` opens the selected directory directly as `root_path`
/// (legacy/direct folder mode). If the directory itself is named `.karsabase`, its parent is
/// automatically recognized as `repo_root`.
pub fn open_linked_folder_space(
    conn: &mut Connection,
    input: OpenLinkedFolderInput,
) -> Result<LinkedSyncResult> {
    let raw_path = input.root_path.trim();
    if raw_path.is_empty() {
        return Err(invalid_input("folder path cannot be empty"));
    }
    let selected_canonical = std::fs::canonicalize(raw_path)
        .map_err(|err| invalid_input(format!("failed to open folder: {}", err)))?;
    if !selected_canonical.is_dir() {
        return Err(invalid_input("selected path is not a directory"));
    }

    let selected_is_blueprint_dir = selected_canonical
        .file_name()
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.eq_ignore_ascii_case(DEFAULT_BLUEPRINT_SUBDIR));

    let subdir = input
        .blueprint_subdir
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(DEFAULT_BLUEPRINT_SUBDIR);

    let (blueprint_canonical, repo_root_display, default_name) = if input.is_repo_root == Some(true)
        && !selected_is_blueprint_dir
    {
        let norm_subdir =
            crate::vault::validate_relative_path(subdir, false).map_err(invalid_input)?;
        let (bp_dir, _) = crate::vault::create_jailed_dir_all(&selected_canonical, &norm_subdir)
            .map_err(invalid_input)?;
        let bp_canonical = std::fs::canonicalize(&bp_dir)
            .map_err(|err| invalid_input(format!("failed to open blueprint dir: {}", err)))?;
        let repo_display = crate::vault::normalize_root_display(&selected_canonical);
        let name = crate::vault::folder_basename(&selected_canonical);
        (bp_canonical, Some(repo_display), name)
    } else if selected_is_blueprint_dir {
        let parent = selected_canonical
            .parent()
            .map(std::path::Path::to_path_buf);
        let repo_display = parent.as_deref().map(crate::vault::normalize_root_display);
        let name = parent
            .as_deref()
            .map(crate::vault::folder_basename)
            .unwrap_or_else(|| crate::vault::folder_basename(&selected_canonical));
        (selected_canonical, repo_display, name)
    } else {
        let name = crate::vault::folder_basename(&selected_canonical);
        (selected_canonical, None, name)
    };

    let display_root = crate::vault::normalize_root_display(&blueprint_canonical);

    // Ensure standard blueprint subfolders exist when initializing a Project Repo space.
    if repo_root_display.is_some() {
        for sub in BLUEPRINT_STANDARD_DIRS {
            let _ = crate::vault::create_jailed_dir_all(&blueprint_canonical, sub);
        }
    }

    // Reuse existing linked space if the same root folder is already mounted.
    let existing_id: Option<String> = {
        let mut stmt = conn.prepare(
            "SELECT id, root_path FROM spaces WHERE source_kind = 'folder' AND root_path IS NOT NULL",
        )?;
        let rows = stmt
            .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>>>()?;
        rows.into_iter()
            .find(|(_, rp)| rp.eq_ignore_ascii_case(&display_root))
            .map(|(id, _)| id)
    };

    let space_id = if let Some(id) = existing_id {
        if let Some(ref repo_root) = repo_root_display {
            let _ = conn.execute(
                "UPDATE spaces SET repo_root = ?1 WHERE id = ?2 AND (repo_root IS NULL OR repo_root = '')",
                params![repo_root, id],
            );
        }
        id
    } else {
        let name = input
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or(default_name);
        let icon = input
            .icon
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("")
            .to_string();
        let now = now_epoch_secs();
        let id = Uuid::new_v4().to_string();

        conn.execute(
            "INSERT INTO spaces (id, name, icon, source_kind, root_path, repo_root, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'folder', ?4, ?5, ?6, ?7)",
            params![id, name, icon, display_root, repo_root_display, now, now],
        )?;
        seed_space_defaults(conn, &id)?;
        id
    };

    sync_linked_space(conn, &space_id, None)
}
