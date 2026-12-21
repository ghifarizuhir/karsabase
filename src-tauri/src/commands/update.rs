use crate::state::{lock_conn, DbState};
use crate::update_check;

#[tauri::command]
pub async fn check_for_update_cmd(
    app: tauri::AppHandle,
    state: tauri::State<'_, DbState>,
    force: Option<bool>,
) -> Result<update_check::UpdateCheckResult, String> {
    let force = force.unwrap_or(false);
    let current_version = app.package_info().version.to_string();
    let now = update_check::unix_now();
    let cached = {
        let conn = lock_conn(&state)?;
        update_check::load_cache(&conn)
    };

    if !force {
        if let Some(cache) = cached.as_ref() {
            if update_check::is_cache_fresh(cache.last_checked_at, now) {
                return Ok(update_check::result_from_cache(
                    cache,
                    &current_version,
                    true,
                ));
            }
        }
    }

    match update_check::fetch_latest_release(&current_version).await {
        Ok(cache) => {
            if let Ok(conn) = lock_conn(&state) {
                if let Err(err) = update_check::save_cache(&conn, &cache) {
                    eprintln!("failed to persist update check cache: {}", err);
                }
            }
            Ok(update_check::result_from_cache(
                &cache,
                &current_version,
                false,
            ))
        }
        Err(err) => {
            // Offline / GitHub unreachable: keep showing a previously known
            // newer version instead of making the button flicker away.
            if let Some(cache) = cached.as_ref() {
                let cached_result = update_check::result_from_cache(cache, &current_version, true);
                if cached_result.available {
                    return Ok(cached_result);
                }
            }
            Err(err)
        }
    }
}

#[tauri::command]
pub fn open_release_page_cmd(url: String) -> Result<(), String> {
    update_check::open_release_page(&url)
}
