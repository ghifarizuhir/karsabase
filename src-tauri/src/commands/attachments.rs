use crate::db::add_attachment_from_bytes;
use crate::db::add_attachment_from_path;
use crate::db::delete_attachment;
use crate::db::get_attachment_abs_path;
use crate::db::get_attachment_image_data_url;
use crate::db::list_object_attachments;
use crate::db::AttachmentRecord;
use crate::state::{lock_conn, record_local_audit, AppDataDirState, DbState};

#[tauri::command]
pub fn list_attachments_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<Vec<AttachmentRecord>, String> {
    let conn = lock_conn(&state)?;
    list_object_attachments(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn attach_file_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    object_id: String,
    source_path: String,
) -> Result<AttachmentRecord, String> {
    let conn = lock_conn(&state)?;
    let rec = add_attachment_from_path(
        &conn,
        &data_dir.0,
        &object_id,
        std::path::Path::new(&source_path),
    )
    .map_err(|err| err.to_string())?;
    record_local_audit(
        &conn,
        "attachment.add",
        "ok",
        None,
        None,
        serde_json::json!({ "space_id": rec.space_id, "object_id": rec.object_id, "attachment_id": rec.id, "mime_type": rec.mime_type, "size_bytes": rec.size_bytes }),
    );
    Ok(rec)
}

#[tauri::command]
pub fn attach_image_bytes_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    object_id: String,
    file_name: String,
    bytes: Vec<u8>,
) -> Result<AttachmentRecord, String> {
    let conn = lock_conn(&state)?;
    let rec = add_attachment_from_bytes(&conn, &data_dir.0, &object_id, &file_name, &bytes)
        .map_err(|err| err.to_string())?;
    record_local_audit(
        &conn,
        "attachment.add",
        "ok",
        None,
        None,
        serde_json::json!({ "space_id": rec.space_id, "object_id": rec.object_id, "attachment_id": rec.id, "mime_type": rec.mime_type, "size_bytes": rec.size_bytes, "via": "paste" }),
    );
    Ok(rec)
}

#[tauri::command]
pub fn delete_attachment_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    attachment_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let rec =
        delete_attachment(&conn, &data_dir.0, &attachment_id).map_err(|err| err.to_string())?;
    record_local_audit(
        &conn,
        "attachment.delete",
        "ok",
        None,
        None,
        serde_json::json!({ "space_id": rec.space_id, "object_id": rec.object_id, "attachment_id": rec.id }),
    );
    Ok(())
}

#[tauri::command]
pub fn open_attachment_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    attachment_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let (_, abs_path) = get_attachment_abs_path(&conn, &data_dir.0, &attachment_id)
        .map_err(|err| err.to_string())?;
    drop(conn);

    #[cfg(target_os = "windows")]
    let spawn_res = std::process::Command::new("explorer.exe")
        .arg(&abs_path)
        .spawn();
    #[cfg(target_os = "macos")]
    let spawn_res = std::process::Command::new("open").arg(&abs_path).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let spawn_res = std::process::Command::new("xdg-open")
        .arg(&abs_path)
        .spawn();

    spawn_res
        .map(|_| ())
        .map_err(|err| format!("failed to open attachment: {}", err))
}

#[tauri::command]
pub fn get_attachment_preview_cmd(
    state: tauri::State<'_, DbState>,
    data_dir: tauri::State<'_, AppDataDirState>,
    attachment_id: String,
) -> Result<String, String> {
    let conn = lock_conn(&state)?;
    get_attachment_image_data_url(&conn, &data_dir.0, &attachment_id).map_err(|err| err.to_string())
}
