use super::sync::sync_linked_space;
use crate::db::*;
use rusqlite::params;
use rusqlite::Connection;
use rusqlite::Result;
use uuid::Uuid;

/// Opens a local directory as a hybrid Linked Folder Space (files on disk are the
/// single source of truth; SQLite holds the FTS5/tree/UI cache).
pub fn open_linked_folder_space(
    conn: &mut Connection,
    input: OpenLinkedFolderInput,
) -> Result<LinkedSyncResult> {
    let raw_path = input.root_path.trim();
    if raw_path.is_empty() {
        return Err(invalid_input("folder path cannot be empty"));
    }
    let canonical = std::fs::canonicalize(raw_path)
        .map_err(|err| invalid_input(format!("failed to open folder: {}", err)))?;
    if !canonical.is_dir() {
        return Err(invalid_input("selected path is not a directory"));
    }
    let display_root = crate::vault::normalize_root_display(&canonical);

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
        id
    } else {
        let name = input
            .name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| crate::vault::folder_basename(&canonical));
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
            "INSERT INTO spaces (id, name, icon, source_kind, root_path, created_at, updated_at)
             VALUES (?1, ?2, ?3, 'folder', ?4, ?5, ?6)",
            params![id, name, icon, display_root, now, now],
        )?;
        seed_space_defaults(conn, &id)?;
        id
    };

    sync_linked_space(conn, &space_id, None)
}
