use crate::db::archive_object;
use crate::db::create_object;
use crate::db::create_object_type;
use crate::db::create_property_def;
use crate::db::delete_object;
use crate::db::export_object_markdown;
use crate::db::get_object_backlinks;
use crate::db::get_object_detail;
use crate::db::get_object_file_rel_path;
use crate::db::import_markdown_object;
use crate::db::list_archived_objects;
use crate::db::list_objects_with_properties;
use crate::db::save_object_blocks;
use crate::db::search_objects;
use crate::db::set_property_value;
use crate::db::update_object;
use crate::db::BacklinkItem;
use crate::db::Block;
use crate::db::CreateObjectInput;
use crate::db::CreateObjectTypeInput;
use crate::db::CreatePropertyDefInput;
use crate::db::ImportMarkdownInput;
use crate::db::ObjectDetail;
use crate::db::ObjectSummary;
use crate::db::ObjectType;
use crate::db::ObjectWithProperties;
use crate::db::PropertyDef;
use crate::db::PropertyValue;
use crate::db::SaveBlocksInput;
use crate::db::SearchResult;
use crate::db::SetPropertyValueInput;
use crate::db::UpdateObjectInput;
use crate::state::{lock_conn, DbState};
use crate::watcher::WatcherState;

#[tauri::command]
pub fn get_object_detail_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<ObjectDetail, String> {
    let conn = lock_conn(&state)?;
    get_object_detail(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_object_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: CreateObjectInput,
) -> Result<ObjectDetail, String> {
    watcher.mark_self_write(None);
    let conn = lock_conn(&state)?;
    create_object(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn update_object_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: UpdateObjectInput,
) -> Result<ObjectSummary, String> {
    let conn = lock_conn(&state)?;
    if input.folder_path.is_some() {
        watcher.mark_self_write(None);
    } else if input.title.is_some() || input.type_id.is_some() {
        if let Some(rel) = get_object_file_rel_path(&conn, &input.id) {
            watcher.mark_self_write(Some(&rel));
        }
    }
    update_object(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn archive_object_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
    archived: bool,
) -> Result<ObjectSummary, String> {
    let conn = lock_conn(&state)?;
    archive_object(&conn, &object_id, archived).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_object_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    object_id: String,
) -> Result<(), String> {
    let conn = lock_conn(&state)?;
    let rel = get_object_file_rel_path(&conn, &object_id);
    watcher.mark_self_write(rel.as_deref());
    delete_object(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn set_property_value_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: SetPropertyValueInput,
) -> Result<PropertyValue, String> {
    let conn = lock_conn(&state)?;
    if let Some(rel) = get_object_file_rel_path(&conn, &input.object_id) {
        watcher.mark_self_write(Some(&rel));
    }
    set_property_value(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_object_type_cmd(
    state: tauri::State<'_, DbState>,
    input: CreateObjectTypeInput,
) -> Result<ObjectType, String> {
    let conn = lock_conn(&state)?;
    create_object_type(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_property_def_cmd(
    state: tauri::State<'_, DbState>,
    input: CreatePropertyDefInput,
) -> Result<PropertyDef, String> {
    let conn = lock_conn(&state)?;
    create_property_def(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn save_object_blocks_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: SaveBlocksInput,
) -> Result<Vec<Block>, String> {
    let mut conn = lock_conn(&state)?;
    if let Some(rel) = get_object_file_rel_path(&conn, &input.object_id) {
        watcher.mark_self_write(Some(&rel));
    }
    save_object_blocks(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn get_object_backlinks_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<Vec<BacklinkItem>, String> {
    let conn = lock_conn(&state)?;
    get_object_backlinks(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn search_objects_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    query: String,
    limit: Option<i64>,
) -> Result<Vec<SearchResult>, String> {
    let conn = lock_conn(&state)?;
    search_objects(&conn, &space_id, &query, limit).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn list_objects_with_properties_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
    type_id: Option<String>,
) -> Result<Vec<ObjectWithProperties>, String> {
    let conn = lock_conn(&state)?;
    list_objects_with_properties(&conn, &space_id, type_id.as_deref())
        .map_err(|err| err.to_string())
}

#[tauri::command]
pub fn list_archived_objects_cmd(
    state: tauri::State<'_, DbState>,
    space_id: String,
) -> Result<Vec<ObjectSummary>, String> {
    let conn = lock_conn(&state)?;
    list_archived_objects(&conn, &space_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn export_object_markdown_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<String, String> {
    let conn = lock_conn(&state)?;
    export_object_markdown(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn import_markdown_object_cmd(
    state: tauri::State<'_, DbState>,
    input: ImportMarkdownInput,
) -> Result<ObjectDetail, String> {
    let mut conn = lock_conn(&state)?;
    import_markdown_object(&mut conn, input).map_err(|err| err.to_string())
}
