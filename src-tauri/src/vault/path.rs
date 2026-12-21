use super::filenames::{
    is_ignored_dir, is_supported_markdown_filename, is_supported_vault_filename,
};
use std::fs;
use std::path::Component;
use std::path::Path;
use std::path::PathBuf;

/// Validates and normalizes a relative POSIX-style path inside a linked folder root.
/// Rejects null bytes, drive prefixes, absolute paths, and `..` traversal segments.
pub fn validate_relative_path(raw: &str, allow_empty: bool) -> Result<String, String> {
    if raw.contains('\0') {
        return Err("invalid path: null byte not allowed".to_string());
    }
    let slash_norm = raw.replace('\\', "/");
    if slash_norm.starts_with('/') {
        return Err("invalid path: absolute path not allowed".to_string());
    }
    // Reject Windows drive prefixes like "C:/..." or "C:...".
    let bytes = slash_norm.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err("invalid path: drive prefix not allowed".to_string());
    }

    let mut clean_parts: Vec<&str> = Vec::new();
    for seg in slash_norm.split('/') {
        if seg.is_empty() || seg == "." {
            continue;
        }
        if seg == ".." {
            return Err("invalid path: parent traversal ('..') not allowed".to_string());
        }
        clean_parts.push(seg);
    }

    if clean_parts.is_empty() {
        if allow_empty {
            return Ok(String::new());
        }
        return Err("invalid path: path cannot be empty".to_string());
    }

    Ok(clean_parts.join("/"))
}

/// Rejects any existing path component under `canonical_root` that is a symlink.
pub fn reject_symlink_components(canonical_root: &Path, normalized: &str) -> Result<(), String> {
    let mut current = canonical_root.to_path_buf();
    for part in normalized.split('/') {
        current.push(part);
        match fs::symlink_metadata(&current) {
            Ok(meta) => {
                if meta.file_type().is_symlink() {
                    return Err(format!(
                        "access denied: symlink path component '{}' is not allowed",
                        part
                    ));
                }
            }
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => break,
            Err(err) => {
                return Err(format!(
                    "failed to inspect path component '{}': {}",
                    part, err
                ))
            }
        }
    }
    Ok(())
}

/// Resolves a relative path strictly within `root`, blocking traversal and symlink escapes.
pub fn resolve_jailed_path(
    root: &Path,
    rel_path: &str,
    allow_empty: bool,
) -> Result<(PathBuf, String), String> {
    let canonical_root =
        fs::canonicalize(root).map_err(|err| format!("linked folder unavailable: {}", err))?;
    if !canonical_root.is_dir() {
        return Err("linked folder path is not a directory".to_string());
    }

    let normalized = validate_relative_path(rel_path, allow_empty)?;
    if normalized.is_empty() {
        return Ok((canonical_root, normalized));
    }

    let mut candidate = canonical_root.clone();
    for part in normalized.split('/') {
        let comp = Path::new(part);
        // Double-check each segment is a single Normal component.
        let mut comps = comp.components();
        match (comps.next(), comps.next()) {
            (Some(Component::Normal(os)), None) => candidate.push(os),
            _ => return Err(format!("invalid path segment: {}", part)),
        }
    }

    reject_symlink_components(&canonical_root, &normalized)?;

    // Check the deepest existing ancestor (or target itself) stays inside `canonical_root`.
    let mut probe = candidate.as_path();
    while !probe.exists() {
        match probe.parent() {
            Some(parent) => probe = parent,
            None => return Err("invalid path outside linked folder".to_string()),
        }
    }
    let canonical_probe =
        fs::canonicalize(probe).map_err(|err| format!("failed to resolve path: {}", err))?;
    if !canonical_probe.starts_with(&canonical_root) {
        return Err("access denied: path escapes linked folder root".to_string());
    }

    Ok((candidate, normalized))
}

pub fn resolve_jailed_markdown_file(
    root: &Path,
    rel_path: &str,
) -> Result<(PathBuf, String), String> {
    let (resolved, normalized) = resolve_jailed_path(root, rel_path, false)?;
    let parts: Vec<&str> = normalized.split('/').collect();
    let filename = parts[parts.len() - 1];
    let dir_parts = &parts[..parts.len() - 1];
    if dir_parts.iter().any(|s| is_ignored_dir(s)) {
        return Err("access denied: ignored directory".to_string());
    }
    if !is_supported_markdown_filename(filename) {
        return Err("access denied: unsupported or protected file type".to_string());
    }
    Ok((resolved, normalized))
}

pub fn resolve_jailed_vault_file(root: &Path, rel_path: &str) -> Result<(PathBuf, String), String> {
    let (resolved, normalized) = resolve_jailed_path(root, rel_path, false)?;
    let parts: Vec<&str> = normalized.split('/').collect();
    let filename = parts[parts.len() - 1];
    let dir_parts = &parts[..parts.len() - 1];
    if dir_parts.iter().any(|s| is_ignored_dir(s)) {
        return Err("access denied: ignored directory".to_string());
    }
    if !is_supported_vault_filename(filename) {
        return Err("access denied: unsupported or protected file type".to_string());
    }
    Ok((resolved, normalized))
}

/// Creates directories for a jailed relative path inside `root`, re-validating after creation.
pub fn create_jailed_dir_all(root: &Path, rel_path: &str) -> Result<(PathBuf, String), String> {
    let (target, normalized) = resolve_jailed_path(root, rel_path, true)?;
    if normalized.is_empty() {
        return Ok((target, normalized));
    }
    fs::create_dir_all(&target).map_err(|err| format!("failed to create directory: {}", err))?;
    let (revalidated, normalized) = resolve_jailed_path(root, rel_path, true)?;
    Ok((revalidated, normalized))
}

/// Reads a file without following a final symlink on Unix (`O_NOFOLLOW`).
pub fn read_file_nofollow(path: &Path) -> std::io::Result<Vec<u8>> {
    #[cfg(unix)]
    {
        use std::io::Read;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_NOFOLLOW)
            .open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
    #[cfg(not(unix))]
    {
        fs::read(path)
    }
}
