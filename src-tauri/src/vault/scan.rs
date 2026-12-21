use super::board_json::parse_board_disk_metadata;
use super::filenames::{
    is_ignored_dir, is_supported_board_filename, is_supported_markdown_filename,
    strip_board_extension, strip_markdown_extension, MAX_FILE_BYTES, MAX_SCAN_FILES,
};
use super::frontmatter::split_frontmatter_verbatim;
use super::hash::content_hash_hex;
use super::path::read_file_nofollow;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
pub struct ScannedFile {
    pub rel_path: String,
    pub folder_path: String,
    pub title: String,
    pub mtime_ms: i64,
    pub hash: String,
    pub frontmatter_raw: String,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct ScannedBoardFile {
    pub rel_path: String,
    pub folder_path: String,
    pub title: String,
    pub mtime_ms: i64,
    pub hash: String,
    pub schema_version: i64,
    pub doc_json: String,
}

#[derive(Debug, Clone)]
pub struct ScanOutput {
    pub files: Vec<ScannedFile>,
    pub boards: Vec<ScannedBoardFile>,
    pub folders: Vec<String>,
    pub skipped_count: usize,
    pub truncated: bool,
}

pub fn scan_folder_markdown(root: &Path) -> Result<ScanOutput, String> {
    let canonical_root =
        fs::canonicalize(root).map_err(|err| format!("linked folder unavailable: {}", err))?;
    if !canonical_root.is_dir() {
        return Err("selected path is not a directory".to_string());
    }

    let mut files: Vec<ScannedFile> = Vec::new();
    let mut boards: Vec<ScannedBoardFile> = Vec::new();
    let mut folders: Vec<String> = Vec::new();
    let mut skipped_count: usize = 0;
    let mut truncated = false;

    #[allow(clippy::too_many_arguments)]
    fn walk(
        dir: &Path,
        rel_dir: &str,
        files: &mut Vec<ScannedFile>,
        boards: &mut Vec<ScannedBoardFile>,
        folders: &mut Vec<String>,
        skipped_count: &mut usize,
        truncated: &mut bool,
    ) -> Result<(), String> {
        let read_dir = fs::read_dir(dir)
            .map_err(|err| format!("failed to read directory '{}': {}", rel_dir, err))?;

        let mut entries = Vec::new();
        for entry_res in read_dir {
            if let Ok(entry) = entry_res {
                entries.push(entry);
            } else {
                *skipped_count += 1;
            }
        }
        entries.sort_by(|a, b| {
            a.file_name()
                .to_string_lossy()
                .to_ascii_lowercase()
                .cmp(&b.file_name().to_string_lossy().to_ascii_lowercase())
        });

        for entry in entries {
            let name = entry.file_name().to_string_lossy().to_string();
            let ft = match entry.file_type() {
                Ok(t) => t,
                Err(_) => {
                    *skipped_count += 1;
                    continue;
                }
            };
            // Never traverse symlinks (prevents cycles & root escapes).
            if ft.is_symlink() {
                *skipped_count += 1;
                continue;
            }

            let child_rel = if rel_dir.is_empty() {
                name.clone()
            } else {
                format!("{}/{}", rel_dir, name)
            };
            let child_path = entry.path();

            if ft.is_dir() {
                if is_ignored_dir(&name) {
                    continue;
                }
                folders.push(child_rel.clone());
                walk(
                    &child_path,
                    &child_rel,
                    files,
                    boards,
                    folders,
                    skipped_count,
                    truncated,
                )?;
                if *truncated {
                    return Ok(());
                }
            } else if ft.is_file() {
                let is_md = is_supported_markdown_filename(&name);
                let is_board = is_supported_board_filename(&name);
                if !is_md && !is_board {
                    *skipped_count += 1;
                    continue;
                }
                if files.len() + boards.len() >= MAX_SCAN_FILES {
                    *truncated = true;
                    return Ok(());
                }
                let meta = match entry.metadata() {
                    Ok(m) => m,
                    Err(_) => {
                        *skipped_count += 1;
                        continue;
                    }
                };
                if meta.len() > MAX_FILE_BYTES {
                    *skipped_count += 1;
                    continue;
                }
                let bytes = match read_file_nofollow(&child_path) {
                    Ok(b) => b,
                    Err(_) => {
                        *skipped_count += 1;
                        continue;
                    }
                };
                let text = match String::from_utf8(bytes) {
                    Ok(s) => s,
                    Err(_) => {
                        *skipped_count += 1;
                        continue;
                    }
                };
                let hash = content_hash_hex(text.as_bytes());
                let mtime_ms = meta
                    .modified()
                    .ok()
                    .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
                    .map(|d| d.as_millis() as i64)
                    .unwrap_or(0);

                if is_board {
                    let fallback_title = strip_board_extension(&name);
                    match parse_board_disk_metadata(&text, &fallback_title) {
                        Ok((title, schema_version, doc_json)) => {
                            boards.push(ScannedBoardFile {
                                rel_path: child_rel,
                                folder_path: rel_dir.to_string(),
                                title,
                                mtime_ms,
                                hash,
                                schema_version,
                                doc_json,
                            });
                        }
                        Err(_) => {
                            *skipped_count += 1;
                        }
                    }
                } else {
                    let (frontmatter_raw, body) = split_frontmatter_verbatim(&text);

                    files.push(ScannedFile {
                        rel_path: child_rel,
                        folder_path: rel_dir.to_string(),
                        title: strip_markdown_extension(&name),
                        mtime_ms,
                        hash,
                        frontmatter_raw,
                        body,
                    });
                }
            }
        }
        Ok(())
    }

    walk(
        &canonical_root,
        "",
        &mut files,
        &mut boards,
        &mut folders,
        &mut skipped_count,
        &mut truncated,
    )?;

    Ok(ScanOutput {
        files,
        boards,
        folders,
        skipped_count,
        truncated,
    })
}

pub fn normalize_root_display(path: &Path) -> String {
    let raw = path.to_string_lossy().to_string();
    // Strip Windows extended-length prefix (\\?\) for clean UI display & comparison.
    raw.strip_prefix(r"\\?\").unwrap_or(&raw).to_string()
}

pub fn folder_basename(path: &Path) -> String {
    path.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| normalize_root_display(path))
}
