use crate::db::get_board;
use crate::db::get_object_file_rel_path;
use crate::db::save_board;
use crate::db::BoardData;
use crate::db::SaveBoardInput;
use crate::state::{lock_conn, DbState};
use crate::watcher::WatcherState;

#[tauri::command]
pub fn get_board_cmd(
    state: tauri::State<'_, DbState>,
    object_id: String,
) -> Result<BoardData, String> {
    let conn = lock_conn(&state)?;
    get_board(&conn, &object_id).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn save_board_cmd(
    state: tauri::State<'_, DbState>,
    watcher: tauri::State<'_, WatcherState>,
    input: SaveBoardInput,
) -> Result<BoardData, String> {
    let conn = lock_conn(&state)?;
    if let Some(rel) = get_object_file_rel_path(&conn, &input.object_id) {
        watcher.mark_self_write(Some(&rel));
    }
    save_board(&conn, input).map_err(|err| err.to_string())
}
