use super::*;
use rusqlite::{params, Connection, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const MAX_ATTACHMENT_BYTES: u64 = 25 * 1024 * 1024;
pub const MAX_IMAGE_PREVIEW_BYTES: u64 = 5 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttachmentRecord {
    pub id: String,
    pub space_id: String,
    pub object_id: String,
    pub file_name: String,
    pub mime_type: String,
    pub size_bytes: i64,
    pub sha256: String,
    pub created_at: i64,
}

fn mime_for_extension(ext_lower: &str) -> Option<&'static str> {
    match ext_lower {
        "pdf" => Some("application/pdf"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        "gif" => Some("image/gif"),
        "webp" => Some("image/webp"),
        "txt" => Some("text/plain"),
        "md" | "markdown" => Some("text/markdown"),
        "csv" => Some("text/csv"),
        "json" => Some("application/json"),
        "doc" => Some("application/msword"),
        "docx" => Some("application/vnd.openxmlformats-officedocument.wordprocessingml.document"),
        "xls" => Some("application/vnd.ms-excel"),
        "xlsx" => Some("application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"),
        "ppt" => Some("application/vnd.ms-powerpoint"),
        "pptx" => Some("application/vnd.openxmlformats-officedocument.presentationml.presentation"),
        "zip" => Some("application/zip"),
        _ => None,
    }
}

fn is_safe_segment(s: &str) -> bool {
    !s.is_empty() && !s.contains('/') && !s.contains('\\') && !s.contains("..") && !s.contains('\0')
}

fn attachments_dir_for_space(data_dir: &Path, space_id: &str) -> Result<PathBuf> {
    if !is_safe_segment(space_id) {
        return Err(invalid_input("invalid space id for attachment path"));
    }
    Ok(data_dir.join("attachments").join(space_id))
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 63) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 63) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn list_object_attachments(
    conn: &Connection,
    object_id: &str,
) -> Result<Vec<AttachmentRecord>> {
    let mut stmt = conn.prepare(
        "SELECT id, space_id, object_id, file_name, mime_type, size_bytes, sha256, created_at
         FROM attachments
         WHERE object_id = ?1
         ORDER BY created_at DESC, rowid DESC",
    )?;
    let rows = stmt
        .query_map([object_id], |r| {
            Ok(AttachmentRecord {
                id: r.get(0)?,
                space_id: r.get(1)?,
                object_id: r.get(2)?,
                file_name: r.get(3)?,
                mime_type: r.get(4)?,
                size_bytes: r.get(5)?,
                sha256: r.get(6)?,
                created_at: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>>>()?;
    Ok(rows)
}

pub fn add_attachment_from_path(
    conn: &Connection,
    data_dir: &Path,
    object_id: &str,
    source_path: &Path,
) -> Result<AttachmentRecord> {
    let space_id: String = conn.query_row(
        "SELECT space_id FROM objects WHERE id = ?1",
        [object_id],
        |r| r.get(0),
    )?;

    let meta = fs::metadata(source_path)
        .map_err(|e| invalid_input(format!("cannot read attachment source file: {}", e)))?;
    if !meta.is_file() {
        return Err(invalid_input("selected attachment is not a regular file"));
    }
    if meta.len() == 0 {
        return Err(invalid_input("attachment file is empty"));
    }
    if meta.len() > MAX_ATTACHMENT_BYTES {
        return Err(invalid_input(format!(
            "attachment exceeds {} MB limit",
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        )));
    }

    let raw_name = source_path
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| invalid_input("invalid attachment filename"))?;
    let ext_lower = source_path
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let mime_type = mime_for_extension(&ext_lower).ok_or_else(|| {
        invalid_input(format!(
            "unsupported attachment type '.{}' (allowed: pdf, images, txt/md/csv/json, office docs, zip)",
            ext_lower
        ))
    })?;

    let bytes = fs::read(source_path)
        .map_err(|e| invalid_input(format!("failed to read attachment: {}", e)))?;
    if bytes.len() as u64 > MAX_ATTACHMENT_BYTES {
        return Err(invalid_input(format!(
            "attachment exceeds {} MB limit",
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        )));
    }

    let sha256 = crate::vault::content_hash_hex(&bytes);
    let stem = source_path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let safe_stem = crate::vault::sanitize_filename_stem(stem);
    let id = Uuid::new_v4().to_string();
    let stored_name = format!("{}-{}.{}", id, safe_stem, ext_lower);

    let dest_dir = attachments_dir_for_space(data_dir, &space_id)?;
    fs::create_dir_all(&dest_dir)
        .map_err(|e| invalid_input(format!("failed to create attachments directory: {}", e)))?;
    let dest_path = dest_dir.join(&stored_name);
    let tmp_path = dest_dir.join(format!(".{}.tmp", id));
    fs::write(&tmp_path, &bytes)
        .map_err(|e| invalid_input(format!("failed to write attachment: {}", e)))?;
    fs::rename(&tmp_path, &dest_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        invalid_input(format!("failed to finalize attachment file: {}", e))
    })?;

    let now = now_epoch_secs();
    let size_bytes = bytes.len() as i64;
    if let Err(err) = conn.execute(
        "INSERT INTO attachments (id, space_id, object_id, file_name, stored_name, mime_type, size_bytes, sha256, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            space_id,
            object_id,
            raw_name,
            stored_name,
            mime_type,
            size_bytes,
            sha256,
            now
        ],
    ) {
        let _ = fs::remove_file(&dest_path);
        return Err(err);
    }

    Ok(AttachmentRecord {
        id,
        space_id,
        object_id: object_id.to_string(),
        file_name: raw_name.to_string(),
        mime_type: mime_type.to_string(),
        size_bytes,
        sha256,
        created_at: now,
    })
}

pub fn add_attachment_from_bytes(
    conn: &Connection,
    data_dir: &Path,
    object_id: &str,
    file_name: &str,
    bytes: &[u8],
) -> Result<AttachmentRecord> {
    let space_id: String = conn.query_row(
        "SELECT space_id FROM objects WHERE id = ?1",
        [object_id],
        |r| r.get(0),
    )?;

    if bytes.is_empty() {
        return Err(invalid_input("attachment data is empty"));
    }
    if bytes.len() as u64 > MAX_ATTACHMENT_BYTES {
        return Err(invalid_input(format!(
            "attachment exceeds {} MB limit",
            MAX_ATTACHMENT_BYTES / (1024 * 1024)
        )));
    }

    let raw_name = Path::new(file_name)
        .file_name()
        .and_then(|s| s.to_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| invalid_input("invalid attachment filename"))?;

    let ext_lower = Path::new(raw_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let mime_type = mime_for_extension(&ext_lower).ok_or_else(|| {
        invalid_input(format!(
            "unsupported attachment type '.{}' (allowed: pdf, images, txt/md/csv/json, office docs, zip)",
            ext_lower
        ))
    })?;

    let sha256 = crate::vault::content_hash_hex(bytes);
    let stem = Path::new(raw_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("image");
    let safe_stem = crate::vault::sanitize_filename_stem(stem);
    let id = Uuid::new_v4().to_string();
    let stored_name = format!("{}-{}.{}", id, safe_stem, ext_lower);

    let dest_dir = attachments_dir_for_space(data_dir, &space_id)?;
    fs::create_dir_all(&dest_dir)
        .map_err(|e| invalid_input(format!("failed to create attachments directory: {}", e)))?;
    let dest_path = dest_dir.join(&stored_name);
    let tmp_path = dest_dir.join(format!(".{}.tmp", id));
    fs::write(&tmp_path, bytes)
        .map_err(|e| invalid_input(format!("failed to write attachment: {}", e)))?;
    fs::rename(&tmp_path, &dest_path).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        invalid_input(format!("failed to finalize attachment file: {}", e))
    })?;

    let now = now_epoch_secs();
    let size_bytes = bytes.len() as i64;
    if let Err(err) = conn.execute(
        "INSERT INTO attachments (id, space_id, object_id, file_name, stored_name, mime_type, size_bytes, sha256, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            id,
            space_id,
            object_id,
            raw_name,
            stored_name,
            mime_type,
            size_bytes,
            sha256,
            now
        ],
    ) {
        let _ = fs::remove_file(&dest_path);
        return Err(err);
    }

    Ok(AttachmentRecord {
        id,
        space_id,
        object_id: object_id.to_string(),
        file_name: raw_name.to_string(),
        mime_type: mime_type.to_string(),
        size_bytes,
        sha256,
        created_at: now,
    })
}

pub fn get_attachment_abs_path(
    conn: &Connection,
    data_dir: &Path,
    attachment_id: &str,
) -> Result<(AttachmentRecord, PathBuf)> {
    let (record, stored_name): (AttachmentRecord, String) = conn.query_row(
        "SELECT id, space_id, object_id, file_name, mime_type, size_bytes, sha256, created_at, stored_name
         FROM attachments
         WHERE id = ?1",
        [attachment_id],
        |r| {
            Ok((
                AttachmentRecord {
                    id: r.get(0)?,
                    space_id: r.get(1)?,
                    object_id: r.get(2)?,
                    file_name: r.get(3)?,
                    mime_type: r.get(4)?,
                    size_bytes: r.get(5)?,
                    sha256: r.get(6)?,
                    created_at: r.get(7)?,
                },
                r.get(8)?,
            ))
        },
    )?;

    if !is_safe_segment(&stored_name) {
        return Err(invalid_input("invalid stored attachment name"));
    }
    let abs = attachments_dir_for_space(data_dir, &record.space_id)?.join(&stored_name);
    if !abs.exists() {
        return Err(invalid_input("attachment file is missing on disk"));
    }
    Ok((record, abs))
}

pub fn get_attachment_image_data_url(
    conn: &Connection,
    data_dir: &Path,
    attachment_id: &str,
) -> Result<String> {
    let (record, abs) = get_attachment_abs_path(conn, data_dir, attachment_id)?;
    if !record.mime_type.starts_with("image/") {
        return Err(invalid_input(
            "preview is only available for image attachments",
        ));
    }
    if record.size_bytes as u64 > MAX_IMAGE_PREVIEW_BYTES {
        return Err(invalid_input("image is too large for inline preview"));
    }
    let bytes = fs::read(&abs)
        .map_err(|e| invalid_input(format!("failed to read image preview: {}", e)))?;
    Ok(format!(
        "data:{};base64,{}",
        record.mime_type,
        base64_encode(&bytes)
    ))
}

pub fn delete_attachment(
    conn: &Connection,
    data_dir: &Path,
    attachment_id: &str,
) -> Result<AttachmentRecord> {
    let (record, stored_name): (AttachmentRecord, String) = conn.query_row(
        "SELECT id, space_id, object_id, file_name, mime_type, size_bytes, sha256, created_at, stored_name
         FROM attachments
         WHERE id = ?1",
        [attachment_id],
        |r| {
            Ok((
                AttachmentRecord {
                    id: r.get(0)?,
                    space_id: r.get(1)?,
                    object_id: r.get(2)?,
                    file_name: r.get(3)?,
                    mime_type: r.get(4)?,
                    size_bytes: r.get(5)?,
                    sha256: r.get(6)?,
                    created_at: r.get(7)?,
                },
                r.get(8)?,
            ))
        },
    )?;

    conn.execute("DELETE FROM attachments WHERE id = ?1", [attachment_id])?;
    if is_safe_segment(&stored_name) {
        if let Ok(dir) = attachments_dir_for_space(data_dir, &record.space_id) {
            let _ = fs::remove_file(dir.join(&stored_name));
        }
    }
    Ok(record)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_attachments_test_db() -> Connection {
        let conn = Connection::open_in_memory().expect("open in-memory db");
        configure_connection(&conn).expect("configure");
        run_migrations(&conn).expect("migrate");
        seed_defaults_if_empty(&conn).expect("seed");
        conn
    }

    #[test]
    fn attachments_lifecycle_validation_and_preview() {
        let conn = setup_attachments_test_db();
        let snap = load_workspace_snapshot(&conn).expect("snap");
        let object_id = snap.objects[0].id.clone();

        let dir = std::env::temp_dir().join(format!("karsabase_attach_test_{}", Uuid::new_v4()));
        let data_dir = dir.join("data");
        let src_dir = dir.join("src");
        fs::create_dir_all(&src_dir).expect("mkdir src");

        // Reject unsupported extension
        let bad_file = src_dir.join("script.exe");
        fs::write(&bad_file, b"nope").expect("write bad");
        assert!(add_attachment_from_path(&conn, &data_dir, &object_id, &bad_file).is_err());

        // Valid PNG image
        let png_file = src_dir.join("diagram.png");
        fs::write(&png_file, [137u8, 80, 78, 71, 13, 10, 26, 10]).expect("write png");
        let rec =
            add_attachment_from_path(&conn, &data_dir, &object_id, &png_file).expect("attach png");
        assert_eq!(rec.mime_type, "image/png");
        assert_eq!(rec.size_bytes, 8);

        let list = list_object_attachments(&conn, &object_id).expect("list");
        assert_eq!(list.len(), 1);

        let data_url = get_attachment_image_data_url(&conn, &data_dir, &rec.id).expect("preview");
        assert!(data_url.starts_with("data:image/png;base64,"));

        let (_, abs) = get_attachment_abs_path(&conn, &data_dir, &rec.id).expect("abs path");
        assert!(abs.exists());

        delete_attachment(&conn, &data_dir, &rec.id).expect("delete");
        assert!(!abs.exists());
        assert!(list_object_attachments(&conn, &object_id)
            .expect("list after")
            .is_empty());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn image_bytes_and_markdown_roundtrip() {
        let mut conn = setup_attachments_test_db();
        let snap = load_workspace_snapshot(&conn).expect("snap");
        let object_id = snap.objects[0].id.clone();

        let dir = std::env::temp_dir().join(format!("karsabase_img_bytes_{}", Uuid::new_v4()));
        let data_dir = dir.join("data");

        assert!(add_attachment_from_bytes(&conn, &data_dir, &object_id, "bad.exe", b"x").is_err());
        assert!(add_attachment_from_bytes(&conn, &data_dir, &object_id, "empty.png", b"").is_err());

        let png = [137u8, 80, 78, 71, 13, 10, 26, 10];
        let rec = add_attachment_from_bytes(&conn, &data_dir, &object_id, "paste.png", &png)
            .expect("attach bytes");
        assert_eq!(rec.mime_type, "image/png");

        let md = format!("# Title\n\n![Paste Caption](attachment://{})\n", rec.id);
        let parsed = parse_markdown_to_blocks(&md);
        let img_blk = parsed
            .iter()
            .find(|b| b.block_type == "image")
            .expect("image block parsed");
        let props: serde_json::Value = serde_json::from_str(&img_blk.props_json).unwrap();
        assert_eq!(props["attachmentId"], rec.id);

        save_object_blocks(
            &mut conn,
            SaveBlocksInput {
                object_id: object_id.clone(),
                blocks: parsed,
                expected_hash: None,
                force_overwrite: Some(true),
            },
        )
        .expect("save image block");
        let exported = export_object_markdown(&conn, &object_id).expect("export md");
        assert!(exported.contains(&format!("![Paste Caption](attachment://{})", rec.id)));

        let _ = fs::remove_dir_all(&dir);
    }
}
