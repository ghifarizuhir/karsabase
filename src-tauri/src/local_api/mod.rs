mod docs;
mod http;
mod pairing;
mod routes;
mod server;

pub use pairing::{ApprovePairingInput, PendingPairingView};
pub use server::{LocalApiState, LocalApiStatus};

use crate::watcher::WatcherState;
use std::time::{SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Manager};

pub const DEFAULT_LOCAL_API_PORT: u16 = 31019;
pub(super) const PAIRING_TTL_SECS: i64 = 300; // 5 minutes
pub(super) const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;
pub(super) const MAX_REQUEST_LINE_BYTES: usize = 8 * 1024;
pub(super) const MAX_HEADER_COUNT: usize = 64;
pub(super) const MAX_HEADER_BYTES: usize = 16 * 1024;
pub(super) const MAX_PENDING_PAIRINGS: usize = 10;
pub(super) const MAX_PAIRING_ATTEMPTS: u32 = 5;
pub(super) const MAX_PAIRING_REQUESTS_PER_WINDOW: usize = 20;
pub(super) const PAIRING_RATE_WINDOW_SECS: i64 = 60;
pub(super) const MAX_CONCURRENT_CONNECTIONS: usize = 32;
pub(super) const AUTH_FAILURE_WINDOW_SECS: i64 = 60;
pub(super) const MAX_AUTH_FAILURES: usize = 30;
pub(super) const AUTH_LOCKOUT_SECS: i64 = 30;

pub(super) fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

pub(super) fn mark_watcher_self_write(app_handle: &AppHandle, rel_path: Option<&str>) {
    if let Some(watcher) = app_handle.try_state::<WatcherState>() {
        watcher.mark_self_write(rel_path);
    }
}

#[cfg(test)]
mod tests;
