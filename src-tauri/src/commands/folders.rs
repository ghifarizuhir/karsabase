use crate::db::create_folder;
use crate::db::delete_folder;
use crate::db::import_space_from_folder;
use crate::db::rename_folder;
use crate::db::FolderPathInput;
use crate::db::ImportSpaceFromFolderInput;
use crate::db::ImportSpaceFromFolderResult;
use crate::db::RenameFolderInput;
use crate::state::{lock_conn, DbState};
use crate::watcher::WatcherState;

#[tauri::command]
pub fn import_space_from_folder_cmd(
    state: tauri::State<'_, DbState>,
    input: ImportSpaceFromFolderInput,
) -> Result<ImportSpaceFromFolderResult, String> {
    let mut conn = lock_conn(&state)?;
    import_space_from_folder(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn create_folder_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: FolderPathInput,
) -> Result<String, String> {
    watcher.mark_self_write(Some(&input.path));
    let conn = lock_conn(&state)?;
    create_folder(&conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn rename_folder_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: RenameFolderInput,
) -> Result<String, String> {
    watcher.mark_self_write(None);
    let mut conn = lock_conn(&state)?;
    rename_folder(&mut conn, input).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn delete_folder_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: FolderPathInput,
) -> Result<(), String> {
    watcher.mark_self_write(None);
    let mut conn = lock_conn(&state)?;
    delete_folder(&mut conn, input).map_err(|err| err.to_string())
}
