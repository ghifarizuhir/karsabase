use super::*;
use rusqlite::{params, Connection, Result};
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub fn normalize_folder_path(raw: &str) -> String {
    raw.replace('\\', "/")
        .split('/')
        .map(str::trim)
        .filter(|seg| !seg.is_empty() && *seg != "." && *seg != "..")
        .collect::<Vec<_>>()
        .join("/")
}

pub(super) fn collect_ancestor_paths(path: &str) -> Vec<String> {
    let normalized = normalize_folder_path(path);
    if normalized.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut current = String::new();
    for seg in normalized.split('/') {
        if !current.is_empty() {
            current.push('/');
        }
        current.push_str(seg);
        out.push(current.clone());
    }
    out
}

fn parent_folder_path(path: &str) -> String {
    let normalized = normalize_folder_path(path);
    match normalized.rsplit_once('/') {
        Some((parent, _)) => parent.to_string(),
        None => String::new(),
    }
}

pub fn create_folder(conn: &Connection, input: FolderPathInput) -> Result<String> {
    let normalized = normalize_folder_path(&input.path);
    if normalized.is_empty() {
        return Err(invalid_input("folder path cannot be empty"));
    }
    let (source_kind, root_path) = get_space_source(conn, &input.space_id)?;
    if source_kind == "folder" {
        let root = root_path
            .as_deref()
            .ok_or_else(|| invalid_input("linked space is missing root_path"))?;
        crate::vault::create_jailed_dir_all(Path::new(root), &normalized).map_err(invalid_input)?;
    }
    let now = now_epoch_secs();
    for anc in collect_ancestor_paths(&normalized) {
        conn.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), input.space_id, anc, now],
        )?;
    }
    Ok(normalized)
}

pub fn rename_folder(conn: &mut Connection, input: RenameFolderInput) -> Result<String> {
    let old_norm = normalize_folder_path(&input.old_path);
    let new_norm = normalize_folder_path(&input.new_path);
    if old_norm.is_empty() || new_norm.is_empty() {
        return Err(invalid_input("folder paths cannot be empty"));
    }
    if old_norm == new_norm {
        return Ok(new_norm);
    }
    let old_prefix = format!("{}/", old_norm);
    if new_norm.starts_with(&old_prefix) {
        return Err(invalid_input("cannot move a folder into itself"));
    }

    let (source_kind, root_path) = get_space_source(conn, &input.space_id)?;
    if source_kind == "folder" {
        let root = root_path
            .as_deref()
            .ok_or_else(|| invalid_input("linked space is missing root_path"))?;
        let (old_abs, _) = crate::vault::resolve_jailed_path(Path::new(root), &old_norm, false)
            .map_err(invalid_input)?;
        let (new_abs, _) = crate::vault::resolve_jailed_path(Path::new(root), &new_norm, false)
            .map_err(invalid_input)?;
        if new_abs.exists() {
            return Err(invalid_input(format!(
                "folder '{}' already exists on disk",
                new_norm
            )));
        }
        let parent_rel = parent_folder_path(&new_norm);
        crate::vault::create_jailed_dir_all(Path::new(root), &parent_rel).map_err(invalid_input)?;
        if old_abs.exists() {
            std::fs::rename(&old_abs, &new_abs).map_err(|err| {
                invalid_input(format!("failed to rename folder on disk: {}", err))
            })?;
        }
    }

    let now = now_epoch_secs();
    let tx = conn.transaction()?;

    for anc in collect_ancestor_paths(&new_norm) {
        tx.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), input.space_id, anc, now],
        )?;
    }

    let matching_folders: Vec<String> = {
        let mut stmt = tx.prepare(
            "SELECT path FROM folders WHERE space_id = ?1 AND (path = ?2 OR path LIKE ?3)",
        )?;
        let rows = stmt
            .query_map(
                params![input.space_id, old_norm, format!("{}%", old_prefix)],
                |row| row.get::<_, String>(0),
            )?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    for fpath in matching_folders {
        let updated = if fpath == old_norm {
            new_norm.clone()
        } else {
            format!("{}/{}", new_norm, &fpath[old_prefix.len()..])
        };
        tx.execute(
            "DELETE FROM folders WHERE space_id = ?1 AND path = ?2",
            params![input.space_id, fpath],
        )?;
        tx.execute(
            "INSERT OR IGNORE INTO folders (id, space_id, path, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), input.space_id, updated, now],
        )?;
    }

    let matching_objects: Vec<(String, String, Option<String>)> = {
        let mut stmt = tx.prepare(
            "SELECT id, folder_path, file_rel_path FROM objects WHERE space_id = ?1 AND (folder_path = ?2 OR folder_path LIKE ?3)",
        )?;
        let rows = stmt
            .query_map(
                params![input.space_id, old_norm, format!("{}%", old_prefix)],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )?
            .collect::<Result<Vec<_>>>()?;
        rows
    };

    for (oid, fpath, rel_opt) in matching_objects {
        let updated_folder = if fpath == old_norm {
            new_norm.clone()
        } else {
            format!("{}/{}", new_norm, &fpath[old_prefix.len()..])
        };
        let updated_rel = rel_opt.map(|rel| {
            if let Some(rest) = rel.strip_prefix(&old_prefix) {
                format!("{}/{}", new_norm, rest)
            } else {
                rel
            }
        });
        tx.execute(
            "UPDATE objects SET folder_path = ?1, file_rel_path = ?2, updated_at = ?3 WHERE id = ?4",
            params![updated_folder, updated_rel, now, oid],
        )?;
    }

    tx.commit()?;
    Ok(new_norm)
}

/// Removes a folder (and its nested subfolder entries), lifting any contained objects
/// safely to the parent folder (or root `""`) so no documents are deleted.
pub fn delete_folder(conn: &mut Connection, input: FolderPathInput) -> Result<()> {
    let target = normalize_folder_path(&input.path);
    if target.is_empty() {
        return Err(invalid_input("folder path cannot be empty"));
    }
    let prefix = format!("{}/", target);
    let fallback = parent_folder_path(&target);
    let now = now_epoch_secs();

    let (source_kind, root_path) = get_space_source(conn, &input.space_id)?;
    let mut moved_rels: Vec<(String, String)> = Vec::new();
    if source_kind == "folder" {
        let root = root_path
            .as_deref()
            .ok_or_else(|| invalid_input("linked space is missing root_path"))?;
        let objects_in_folder: Vec<(String, String)> = {
            let mut stmt = conn.prepare(
                "SELECT id, file_rel_path FROM objects
                 WHERE space_id = ?1 AND file_rel_path IS NOT NULL
                   AND (folder_path = ?2 OR folder_path LIKE ?3)",
            )?;
            let rows = stmt
                .query_map(
                    params![input.space_id, target, format!("{}%", prefix)],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )?
                .collect::<Result<Vec<_>>>()?;
            rows
        };

        // Pre-validate all target filenames before moving anything on disk.
        let mut plan: Vec<(String, PathBuf, PathBuf, String)> = Vec::new();
        let mut seen_dest = std::collections::HashSet::<String>::new();
        for (oid, rel) in objects_in_folder {
            let (old_abs, _) = crate::vault::resolve_jailed_vault_file(Path::new(root), &rel)
                .map_err(invalid_input)?;
            let filename = rel.rsplit('/').next().unwrap_or(&rel);
            let dest_rel = if fallback.is_empty() {
                filename.to_string()
            } else {
                format!("{}/{}", fallback, filename)
            };
            let (new_abs, norm_dest_rel) =
                crate::vault::resolve_jailed_vault_file(Path::new(root), &dest_rel)
                    .map_err(invalid_input)?;
            if !seen_dest.insert(norm_dest_rel.to_ascii_lowercase())
                || (new_abs != old_abs && new_abs.exists())
            {
                return Err(invalid_input(format!(
                    "cannot remove folder: filename conflict for '{}' in '{}'",
                    filename,
                    if fallback.is_empty() {
                        "root"
                    } else {
                        &fallback
                    }
                )));
            }
            plan.push((oid, old_abs, new_abs, norm_dest_rel));
        }

        for (oid, old_abs, new_abs, norm_dest_rel) in plan {
            if old_abs.exists() && new_abs != old_abs {
                crate::vault::create_jailed_dir_all(Path::new(root), &fallback)
                    .map_err(invalid_input)?;
                std::fs::rename(&old_abs, &new_abs).map_err(|err| {
                    invalid_input(format!("failed to move file out of folder: {}", err))
                })?;
            }
            moved_rels.push((oid, norm_dest_rel));
        }

        // Remove only empty directories (deepest first), never deleting unindexed user files.
        let mut dirs_to_try: Vec<String> = {
            let mut stmt = conn.prepare(
                "SELECT path FROM folders WHERE space_id = ?1 AND (path = ?2 OR path LIKE ?3)",
            )?;
            let rows = stmt
                .query_map(
                    params![input.space_id, target, format!("{}%", prefix)],
                    |row| row.get::<_, String>(0),
                )?
                .collect::<Result<Vec<_>>>()?;
            rows
        };
        dirs_to_try.sort_by_key(|p| std::cmp::Reverse(p.len()));
        for d in dirs_to_try {
            if let Ok((abs_dir, _)) = crate::vault::resolve_jailed_path(Path::new(root), &d, false)
            {
                let _ = std::fs::remove_dir(&abs_dir);
            }
        }
    }

    let tx = conn.transaction()?;
    for (oid, new_rel) in moved_rels {
        tx.execute(
            "UPDATE objects SET folder_path = ?1, file_rel_path = ?2, updated_at = ?3 WHERE id = ?4",
            params![fallback, new_rel, now, oid],
        )?;
    }
    tx.execute(
        "UPDATE objects SET folder_path = ?1, updated_at = ?2
         WHERE space_id = ?3 AND (folder_path = ?4 OR folder_path LIKE ?5)",
        params![
            fallback,
            now,
            input.space_id,
            target,
            format!("{}%", prefix)
        ],
    )?;
    tx.execute(
        "DELETE FROM folders WHERE space_id = ?1 AND (path = ?2 OR path LIKE ?3)",
        params![input.space_id, target, format!("{}%", prefix)],
    )?;
    tx.commit()?;
    Ok(())
}
