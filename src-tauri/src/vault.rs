use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;
use uuid::Uuid;

pub const MAX_FILE_BYTES: u64 = 2 * 1024 * 1024;
pub const MAX_SCAN_FILES: usize = 5000;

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

pub const BOARD_FILE_EXTENSION: &str = ".kboard.json";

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

/// Legacy 64-bit FNV-1a hex digest kept only to verify pre-SHA-256 stored hashes.
pub fn fnv1a_hex(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{:016x}", hash)
}

/// Current content hash for linked-folder files (SHA-256 hex).
pub fn content_hash_hex(bytes: &[u8]) -> String {
    crate::auth::sha256_hex(bytes)
}

/// Checks a stored `file_hash` against file bytes, accepting both the current SHA-256
/// format (64 hex chars) and legacy FNV-1a hashes (16 hex chars) for smooth migration.
pub fn stored_hash_matches(stored: &str, bytes: &[u8]) -> bool {
    let trimmed = stored.trim();
    if trimmed.len() == 16 {
        fnv1a_hex(bytes) == trimmed
    } else {
        content_hash_hex(bytes) == trimmed
    }
}

pub fn is_ignored_dir(segment: &str) -> bool {
    if segment.starts_with('.') {
        return true;
    }
    matches!(
        segment.to_ascii_lowercase().as_str(),
        "node_modules" | "target" | "dist" | "build" | "__pycache__" | "vendor"
    )
}

pub fn is_secret_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.starts_with(".env")
        || lower.ends_with(".pem")
        || lower.ends_with(".key")
        || lower.ends_with(".pfx")
        || lower.ends_with(".p12")
        || matches!(
            lower.as_str(),
            "id_rsa"
                | "id_ed25519"
                | "id_ecdsa"
                | "id_dsa"
                | "credentials"
                | "secrets.json"
                | "secrets.yaml"
                | "secrets.yml"
        )
}

pub fn is_supported_markdown_filename(name: &str) -> bool {
    if name.starts_with(".karsabase-") || is_secret_filename(name) {
        return false;
    }
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".md") || lower.ends_with(".markdown") || lower.ends_with(".txt")
}

pub fn is_supported_board_filename(name: &str) -> bool {
    if name.starts_with(".karsabase-") || is_secret_filename(name) {
        return false;
    }
    name.to_ascii_lowercase().ends_with(BOARD_FILE_EXTENSION)
}

pub fn is_supported_vault_filename(name: &str) -> bool {
    is_supported_markdown_filename(name) || is_supported_board_filename(name)
}

pub fn strip_board_extension(filename: &str) -> String {
    let lower = filename.to_ascii_lowercase();
    let stem = if lower.ends_with(BOARD_FILE_EXTENSION) {
        &filename[..filename.len() - BOARD_FILE_EXTENSION.len()]
    } else {
        filename
    };
    let clean = stem.trim();
    if clean.is_empty() {
        "Untitled".to_string()
    } else {
        clean.to_string()
    }
}

pub fn strip_markdown_extension(filename: &str) -> String {
    let lower = filename.to_ascii_lowercase();
    let stem = if lower.ends_with(".markdown") {
        &filename[..filename.len() - 9]
    } else if lower.ends_with(".txt") {
        &filename[..filename.len() - 4]
    } else if lower.ends_with(".md") {
        &filename[..filename.len() - 3]
    } else {
        filename
    };
    let clean = stem.trim();
    if clean.is_empty() {
        "Untitled".to_string()
    } else {
        clean.to_string()
    }
}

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
fn reject_symlink_components(canonical_root: &Path, normalized: &str) -> Result<(), String> {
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

/// Converts a board document JSON string into deterministic, Git-friendly canonical JSON
/// (keys sorted alphabetically via serde_json::Map/BTreeMap, pretty-printed, trailing newline)
/// with `viewport` stripped out so camera pan/zoom never dirties Git history.
///
/// Returns `(canonical_doc_json, extracted_viewport_json)`.
pub fn canonicalize_board_disk_json(
    doc_json: &str,
    title: &str,
    schema_version: i64,
) -> Result<(String, Option<String>), String> {
    let mut map = serde_json::Map::new();
    let mut viewport_json: Option<String> = None;

    if doc_json.trim().is_empty() {
        map.insert("v".to_string(), serde_json::json!(schema_version));
        map.insert("title".to_string(), serde_json::json!(title));
        map.insert(
            "elements".to_string(),
            serde_json::Value::Object(serde_json::Map::new()),
        );
    } else {
        let value: serde_json::Value =
            serde_json::from_str(doc_json).map_err(|err| format!("invalid board JSON: {}", err))?;
        let obj = value
            .as_object()
            .ok_or_else(|| "board JSON must be an object".to_string())?;

        if let Some(vp) = obj.get("viewport") {
            if vp.is_object() {
                viewport_json = Some(serde_json::to_string(vp).unwrap_or_default());
            }
        }

        let v = obj
            .get("v")
            .and_then(|val| val.as_i64())
            .unwrap_or(schema_version);
        let effective_title = if !title.trim().is_empty() {
            title.trim().to_string()
        } else {
            obj.get("title")
                .and_then(|val| val.as_str())
                .unwrap_or("Untitled")
                .to_string()
        };
        let elements = obj
            .get("elements")
            .cloned()
            .filter(|val| val.is_object())
            .unwrap_or_else(|| serde_json::Value::Object(serde_json::Map::new()));

        map.insert("v".to_string(), serde_json::json!(v));
        map.insert("title".to_string(), serde_json::json!(effective_title));
        map.insert("elements".to_string(), elements);
    }

    let mut pretty = serde_json::to_string_pretty(&serde_json::Value::Object(map))
        .map_err(|err| format!("failed to serialize board JSON: {}", err))?;
    pretty.push('\n');
    Ok((pretty, viewport_json))
}

/// Re-attaches the local-only `viewport` object onto a canonical board JSON string for the UI.
pub fn merge_board_disk_json_with_viewport(disk_json: &str, viewport_json: &str) -> String {
    if disk_json.trim().is_empty() {
        return String::new();
    }
    let Ok(mut value) = serde_json::from_str::<serde_json::Value>(disk_json) else {
        return disk_json.to_string();
    };
    let Some(obj) = value.as_object_mut() else {
        return disk_json.to_string();
    };
    if !viewport_json.trim().is_empty() {
        if let Ok(vp) = serde_json::from_str::<serde_json::Value>(viewport_json) {
            if vp.is_object() {
                obj.insert("viewport".to_string(), vp);
            }
        }
    }
    serde_json::to_string(&value).unwrap_or_else(|_| disk_json.to_string())
}

/// Extracts optional `title` and `v` fields from a `.kboard.json` file on disk.
pub fn parse_board_disk_metadata(
    raw_json: &str,
    fallback_title: &str,
) -> Result<(String, i64, String), String> {
    let value: serde_json::Value =
        serde_json::from_str(raw_json).map_err(|err| format!("invalid board JSON: {}", err))?;
    let obj = value
        .as_object()
        .ok_or_else(|| "board JSON must be an object".to_string())?;
    let schema_version = obj.get("v").and_then(|v| v.as_i64()).unwrap_or(1);
    let title = obj
        .get("title")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(fallback_title)
        .to_string();
    let (canonical, _) = canonicalize_board_disk_json(raw_json, &title, schema_version)?;
    Ok((title, schema_version, canonical))
}

/// Splits leading YAML frontmatter (`---\n...\n---\n`) verbatim so roundtrips stay lossless.
pub fn split_frontmatter_verbatim(raw: &str) -> (String, String) {
    let starts_lf = raw.starts_with("---\n");
    let starts_crlf = raw.starts_with("---\r\n");
    if !starts_lf && !starts_crlf {
        return (String::new(), raw.to_string());
    }

    let first_line_end = if starts_crlf { 5 } else { 4 };
    let rest = &raw[first_line_end..];
    let mut offset = 0;

    for chunk in rest.split_inclusive('\n') {
        let line_no_nl = chunk.trim_end_matches(['\r', '\n']);
        offset += chunk.len();
        if line_no_nl == "---" {
            let split_at = first_line_end + offset;
            return (raw[..split_at].to_string(), raw[split_at..].to_string());
        }
    }

    // No closing `---` fence found; treat entire file as body.
    (String::new(), raw.to_string())
}

pub fn join_frontmatter_and_body(frontmatter_raw: &str, body: &str) -> String {
    if frontmatter_raw.is_empty() {
        return body.to_string();
    }
    if frontmatter_raw.ends_with('\n') {
        format!("{}{}", frontmatter_raw, body)
    } else {
        format!("{}\n{}", frontmatter_raw, body)
    }
}

pub fn file_mtime_ms(path: &Path) -> i64 {
    fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Writes UTF-8 content via a sibling temp file + atomic rename so external tools
/// (AI agents, editors, Git) never observe a half-written file.
pub fn atomic_write_text(target: &Path, content: &str) -> Result<(i64, String), String> {
    write_atomic_inner(None, target, content)
}

/// Atomically writes to a relative path jailed inside `root`, re-validating the path
/// before creating the parent directory, before writing the temp file, and before rename.
pub fn atomic_write_jailed(
    root: &Path,
    rel_path: &str,
    content: &str,
) -> Result<(i64, String), String> {
    let (target, normalized) = resolve_jailed_path(root, rel_path, false)?;
    write_atomic_inner(Some((root, normalized.as_str())), &target, content)
}

fn write_atomic_inner(
    jail: Option<(&Path, &str)>,
    target: &Path,
    content: &str,
) -> Result<(i64, String), String> {
    if let Some((root, rel)) = jail {
        resolve_jailed_path(root, rel, false)?;
    }

    let parent = target
        .parent()
        .ok_or_else(|| "target path has no parent directory".to_string())?;
    fs::create_dir_all(parent).map_err(|err| format!("failed to create directory: {}", err))?;

    if let Some((root, rel)) = jail {
        let (resolved, _) = resolve_jailed_path(root, rel, false)?;
        if resolved != target {
            return Err("access denied: path changed during write validation".to_string());
        }
    }

    let tmp_name = format!(".karsabase-{}.tmp", Uuid::new_v4());
    let tmp_path = parent.join(tmp_name);

    let write_res = (|| -> std::io::Result<()> {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(content.as_bytes())?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed to write temp file: {}", err));
    }

    if let Some((root, rel)) = jail {
        match resolve_jailed_path(root, rel, false) {
            Ok((resolved, _)) if resolved == target => {}
            Ok(_) => {
                let _ = fs::remove_file(&tmp_path);
                return Err("access denied: path escaped linked folder during write".to_string());
            }
            Err(err) => {
                let _ = fs::remove_file(&tmp_path);
                return Err(err);
            }
        }
    }

    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(format!("failed to replace target file: {}", err));
    }

    let hash = content_hash_hex(content.as_bytes());
    let mtime_ms = file_mtime_ms(target);
    Ok((mtime_ms, hash))
}

/// Applies restrictive owner-only permissions (`0600`) to a sensitive file on Unix platforms
/// and an owner-only DACL on Windows. Returns an error if permissions could not be restricted.
pub fn restrict_file_permissions(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let meta = fs::metadata(path)
            .map_err(|err| format!("failed to read metadata for permissions: {}", err))?;
        let mut perms = meta.permissions();
        perms.set_mode(0o600);
        fs::set_permissions(path, perms)
            .map_err(|err| format!("failed to restrict file permissions: {}", err))?;
        Ok(())
    }
    #[cfg(windows)]
    {
        restrict_file_permissions_windows(path)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Ok(())
    }
}

#[cfg(windows)]
fn restrict_file_permissions_windows(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, LocalFree, HANDLE};
    use windows_sys::Win32::Security::Authorization::{
        BuildTrusteeWithSidW, SetEntriesInAclW, SetNamedSecurityInfoW, EXPLICIT_ACCESS_W,
        SET_ACCESS, SE_FILE_OBJECT,
    };
    use windows_sys::Win32::Security::{
        GetTokenInformation, TokenUser, ACL, DACL_SECURITY_INFORMATION, NO_INHERITANCE,
        TOKEN_QUERY, TOKEN_USER,
    };
    use windows_sys::Win32::Storage::FileSystem::FILE_ALL_ACCESS;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return Err("failed to open process token for permissions".to_string());
        }
        let mut needed: u32 = 0;
        GetTokenInformation(token, TokenUser, std::ptr::null_mut(), 0, &mut needed);
        if needed == 0 {
            CloseHandle(token);
            return Err("failed to query current user token".to_string());
        }
        let mut buffer = vec![0u8; needed as usize];
        let ok = GetTokenInformation(
            token,
            TokenUser,
            buffer.as_mut_ptr() as *mut core::ffi::c_void,
            needed,
            &mut needed,
        );
        CloseHandle(token);
        if ok == 0 {
            return Err("failed to read current user token".to_string());
        }
        let token_user = &*(buffer.as_ptr() as *const TOKEN_USER);
        let sid = token_user.User.Sid;
        if sid.is_null() {
            return Err("current user SID unavailable".to_string());
        }

        let mut explicit: EXPLICIT_ACCESS_W = std::mem::zeroed();
        explicit.grfAccessPermissions = FILE_ALL_ACCESS;
        explicit.grfAccessMode = SET_ACCESS;
        explicit.grfInheritance = NO_INHERITANCE;
        BuildTrusteeWithSidW(&mut explicit.Trustee, sid);

        let mut new_acl: *mut ACL = std::ptr::null_mut();
        let err = SetEntriesInAclW(1, &explicit, std::ptr::null(), &mut new_acl);
        if err != 0 || new_acl.is_null() {
            return Err(format!("failed to build owner-only ACL (error {})", err));
        }

        let wide: Vec<u16> = path
            .as_os_str()
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let res = SetNamedSecurityInfoW(
            wide.as_ptr(),
            SE_FILE_OBJECT,
            DACL_SECURITY_INFORMATION,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            new_acl as *const ACL,
            std::ptr::null(),
        );
        LocalFree(new_acl as *mut core::ffi::c_void);
        if res != 0 {
            return Err(format!(
                "failed to set owner-only file permissions (error {})",
                res
            ));
        }
        Ok(())
    }
}

/// Atomically writes sensitive text (e.g. MCP config containing an API key) and restricts
/// file permissions to owner-only.
pub fn atomic_write_secret_text(target: &Path, content: &str) -> Result<(i64, String), String> {
    let res = atomic_write_text(target, content)?;
    restrict_file_permissions(target)?;
    Ok(res)
}

pub fn move_to_recycle_bin(target: &Path) -> Result<(), String> {
    trash::delete(target).map_err(|err| format!("failed to move file to Recycle Bin: {}", err))
}

pub fn sanitize_filename_stem(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|ch| {
            if ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')
            {
                ' '
            } else {
                ch
            }
        })
        .collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim().trim_matches('.');
    if trimmed.is_empty() {
        "Untitled".to_string()
    } else {
        trimmed.chars().take(120).collect()
    }
}

pub fn pick_unique_markdown_filename(dir: &Path, title: &str) -> String {
    let stem = sanitize_filename_stem(title);
    let candidate = format!("{}.md", stem);
    if !dir.join(&candidate).exists() {
        return candidate;
    }
    for n in 2..=9999 {
        let next = format!("{} {}.md", stem, n);
        if !dir.join(&next).exists() {
            return next;
        }
    }
    format!("{}-{}.md", stem, Uuid::new_v4().simple())
}

pub fn pick_unique_board_filename(dir: &Path, title: &str) -> String {
    let stem = sanitize_filename_stem(title);
    let candidate = format!("{}{}", stem, BOARD_FILE_EXTENSION);
    if !dir.join(&candidate).exists() {
        return candidate;
    }
    for n in 2..=9999 {
        let next = format!("{} {}{}", stem, n, BOARD_FILE_EXTENSION);
        if !dir.join(&next).exists() {
            return next;
        }
    }
    format!(
        "{}-{}{}",
        stem,
        Uuid::new_v4().simple(),
        BOARD_FILE_EXTENSION
    )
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
