pub mod agent_ops;
pub mod agent_runner;
pub mod auth;
pub mod board_ops;
pub mod commands;
pub mod db;
pub mod local_api;
pub mod state;
pub mod update_check;
pub mod vault;
pub mod watcher;

use crate::agent_runner::AgentRunnerState;
use crate::auth::revoke_all_ephemeral_keys;
use crate::db::{get_setting, open_and_init, recover_interrupted_runs, resolve_db_path};
use crate::local_api::{LocalApiState, DEFAULT_LOCAL_API_PORT};
use crate::state::{AppDataDirState, DbState};
use crate::watcher::WatcherState;
use commands::*;
use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{Manager, RunEvent};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let app_data = app.path().app_data_dir().ok();
            let db_path = resolve_db_path(app_data.as_deref());
            let conn = open_and_init(&db_path)?;
            let _ = recover_interrupted_runs(&conn);
            let _ = revoke_all_ephemeral_keys(&conn);

            let auto_enable = get_setting(&conn, "local_api_enabled")
                .ok()
                .flatten()
                .map(|v| v == "true")
                .unwrap_or(false);
            let saved_port = get_setting(&conn, "local_api_port")
                .ok()
                .flatten()
                .and_then(|v| v.parse::<u16>().ok())
                .unwrap_or(DEFAULT_LOCAL_API_PORT);

            let data_dir = db_path
                .parent()
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("."));
            app.manage(DbState {
                conn: Mutex::new(conn),
            });
            app.manage(AppDataDirState(data_dir));
            app.manage(WatcherState::default());

            let runner_state = AgentRunnerState::default();
            runner_state.set_db_path(db_path.clone());
            app.manage(runner_state);

            let local_api_state = LocalApiState::default();
            local_api_state.set_db_path(db_path);
            local_api_state.set_configured_port(saved_port);
            if auto_enable {
                let _ = local_api_state.start(app.handle().clone(), saved_port);
            }
            app.manage(local_api_state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_workspace_snapshot,
            get_object_detail_cmd,
            create_object_cmd,
            update_object_cmd,
            archive_object_cmd,
            delete_object_cmd,
            set_property_value_cmd,
            create_object_type_cmd,
            create_property_def_cmd,
            save_object_blocks_cmd,
            get_board_cmd,
            save_board_cmd,
            get_object_backlinks_cmd,
            search_objects_cmd,
            list_objects_with_properties_cmd,
            list_views_cmd,
            create_view_cmd,
            update_view_cmd,
            delete_view_cmd,
            list_attachments_cmd,
            attach_file_cmd,
            attach_image_bytes_cmd,
            delete_attachment_cmd,
            open_attachment_cmd,
            get_attachment_preview_cmd,
            create_space_cmd,
            update_space_cmd,
            delete_space_cmd,
            list_archived_objects_cmd,
            export_object_markdown_cmd,
            import_markdown_object_cmd,
            import_space_from_folder_cmd,
            create_folder_cmd,
            rename_folder_cmd,
            delete_folder_cmd,
            open_linked_folder_space_cmd,
            sync_linked_space_cmd,
            watch_linked_space_cmd,
            unwatch_linked_space_cmd,
            check_object_disk_status_cmd,
            reload_object_from_disk_cmd,
            get_setting_cmd,
            set_setting_cmd,
            list_api_keys_cmd,
            clear_audit_log_cmd,
            list_audit_log_cmd,
            export_audit_log_cmd,
            create_api_key_cmd,
            revoke_api_key_cmd,
            delete_api_key_cmd,
            get_local_api_status_cmd,
            set_local_api_enabled_cmd,
            get_db_data_version_cmd,
            check_for_update_cmd,
            open_release_page_cmd,
            list_pending_pairings_cmd,
            approve_pairing_cmd,
            reject_pairing_cmd,
            detect_agent_adapters_cmd,
            list_agent_models_cmd,
            start_agent_run_cmd,
            reply_agent_run_cmd,
            cancel_agent_run_cmd,
            list_agent_runs_cmd,
            get_agent_run_events_cmd,
            get_repo_git_diff_stat_cmd,
            list_agent_secrets_cmd,
            set_agent_secret_cmd,
            delete_agent_secret_cmd,
        ])
        .build(tauri::generate_context!())
        .expect("error while building karsabase");

    app.run(|app_handle, event| {
        if matches!(event, RunEvent::Exit) {
            if let Some(runner) = app_handle.try_state::<AgentRunnerState>() {
                runner.shutdown_all();
            }
        }
    });
}
