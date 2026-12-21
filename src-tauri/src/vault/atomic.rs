use super::hash::content_hash_hex;
use super::path::resolve_jailed_path;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::time::UNIX_EPOCH;
use uuid::Uuid;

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

pub fn write_atomic_inner(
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
pub fn restrict_file_permissions_windows(path: &Path) -> Result<(), String> {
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
