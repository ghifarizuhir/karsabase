use crate::vault::{
    is_ignored_dir, is_secret_filename, is_supported_vault_filename, normalize_root_display,
};
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use serde::Serialize;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};

const DEBOUNCE_WINDOW: Duration = Duration::from_millis(300);
const SELF_WRITE_TTL: Duration = Duration::from_millis(1600);
const BULK_SELF_WRITE_TTL: Duration = Duration::from_millis(1200);

#[derive(Debug, Clone, Serialize)]
pub struct VaultFsChangedPayload {
    pub space_id: String,
    pub rel_paths: Vec<String>,
}

#[derive(Default)]
pub struct SelfWriteTracker {
    entries: Mutex<HashMap<String, Instant>>,
}

impl SelfWriteTracker {
    pub fn mark_rel_path(&self, rel_path: &str) {
        let key = rel_path
            .replace('\\', "/")
            .trim_matches('/')
            .to_ascii_lowercase();
        if key.is_empty() {
            self.mark_bulk();
            return;
        }
        if let Ok(mut map) = self.entries.lock() {
            map.insert(key, Instant::now() + SELF_WRITE_TTL);
        }
    }

    pub fn mark_bulk(&self) {
        if let Ok(mut map) = self.entries.lock() {
            map.insert("*".to_string(), Instant::now() + BULK_SELF_WRITE_TTL);
        }
    }

    pub fn is_suppressed(&self, rel_path: &str) -> bool {
        let now = Instant::now();
        let key = rel_path
            .replace('\\', "/")
            .trim_matches('/')
            .to_ascii_lowercase();
        let Ok(mut map) = self.entries.lock() else {
            return false;
        };
        map.retain(|_, exp| *exp > now);
        if map.contains_key("*") {
            return true;
        }
        map.contains_key(&key)
    }

    pub fn clear(&self) {
        if let Ok(mut map) = self.entries.lock() {
            map.clear();
        }
    }
}

struct ActiveWatcher {
    space_id: String,
    stop_tx: Sender<()>,
    _watcher: RecommendedWatcher,
}

#[derive(Default)]
pub struct WatcherState {
    active: Mutex<Option<ActiveWatcher>>,
    self_writes: Arc<SelfWriteTracker>,
}

impl WatcherState {
    pub fn mark_self_write(&self, rel_path: Option<&str>) {
        match rel_path {
            Some(rel) => self.self_writes.mark_rel_path(rel),
            None => self.self_writes.mark_bulk(),
        }
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.active.lock() {
            if let Some(prev) = guard.take() {
                let _ = prev.stop_tx.send(());
            }
        }
        self.self_writes.clear();
    }

    pub fn stop_if_space(&self, space_id: &str) {
        let should_stop = self
            .active
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|w| w.space_id == space_id))
            .unwrap_or(false);
        if should_stop {
            self.stop();
        }
    }

    pub fn watch_space(
        &self,
        app_handle: AppHandle,
        space_id: String,
        root_path: PathBuf,
    ) -> Result<(), String> {
        let canonical_root = std::fs::canonicalize(&root_path)
            .map_err(|err| format!("failed to watch folder: {}", err))?;
        if !canonical_root.is_dir() {
            return Err("linked folder path is not a directory".to_string());
        }

        // Reuse watcher if already watching the exact same space.
        if let Ok(guard) = self.active.lock() {
            if let Some(current) = guard.as_ref() {
                if current.space_id == space_id {
                    return Ok(());
                }
            }
        }

        self.stop();

        let root_display = normalize_root_display(&canonical_root);
        let (event_tx, event_rx) = mpsc::channel::<String>();
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let tracker = Arc::clone(&self.self_writes);
        let root_for_cb = root_display.clone();

        let mut watcher = notify::recommended_watcher(move |res: notify::Result<Event>| {
            let Ok(event) = res else { return };
            if !is_relevant_event_kind(&event.kind) {
                return;
            }
            for path in &event.paths {
                let Some(rel) = relative_path_if_relevant(&root_for_cb, path) else {
                    continue;
                };
                if tracker.is_suppressed(&rel) {
                    continue;
                }
                let _ = event_tx.send(rel);
            }
        })
        .map_err(|err| format!("failed to initialize file watcher: {}", err))?;

        watcher
            .watch(&canonical_root, RecursiveMode::Recursive)
            .map_err(|err| format!("failed to watch directory: {}", err))?;

        let emit_space_id = space_id.clone();
        thread::spawn(move || {
            let mut pending: HashSet<String> = HashSet::new();
            loop {
                if stop_rx.try_recv().is_ok() {
                    break;
                }
                let wait = if pending.is_empty() {
                    Duration::from_millis(250)
                } else {
                    DEBOUNCE_WINDOW
                };
                match event_rx.recv_timeout(wait) {
                    Ok(rel) => {
                        pending.insert(rel);
                        // Drain any immediately queued events before waiting again.
                        while let Ok(more) = event_rx.try_recv() {
                            pending.insert(more);
                        }
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        if !pending.is_empty() {
                            let mut rel_paths: Vec<String> = pending.drain().collect();
                            rel_paths.sort();
                            let _ = app_handle.emit(
                                "vault-fs-changed",
                                VaultFsChangedPayload {
                                    space_id: emit_space_id.clone(),
                                    rel_paths,
                                },
                            );
                        }
                    }
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
        });

        let mut guard = self
            .active
            .lock()
            .map_err(|_| "watcher lock poisoned".to_string())?;
        *guard = Some(ActiveWatcher {
            space_id,
            stop_tx,
            _watcher: watcher,
        });
        Ok(())
    }
}

fn is_relevant_event_kind(kind: &EventKind) -> bool {
    matches!(
        kind,
        EventKind::Create(_) | EventKind::Modify(_) | EventKind::Remove(_)
    )
}

pub fn relative_path_if_relevant(root_display: &str, event_path: &Path) -> Option<String> {
    let root_norm = root_display.replace('\\', "/");
    let root_clean = root_norm.trim_end_matches('/');
    let event_display = normalize_root_display(event_path).replace('\\', "/");

    let rel_raw = if cfg!(windows) {
        let root_lower = root_clean.to_ascii_lowercase();
        let event_lower = event_display.to_ascii_lowercase();
        if event_lower == root_lower {
            return None;
        }
        let prefix = format!("{}/", root_lower);
        if !event_lower.starts_with(&prefix) {
            return None;
        }
        &event_display[prefix.len()..]
    } else {
        if event_display == root_clean {
            return None;
        }
        let prefix = format!("{}/", root_clean);
        event_display.strip_prefix(&prefix)?
    };

    let parts: Vec<&str> = rel_raw.split('/').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }

    let dir_parts = &parts[..parts.len() - 1];
    let last = parts[parts.len() - 1];
    if dir_parts.iter().any(|s| is_ignored_dir(s)) {
        return None;
    }
    if last.starts_with(".karsabase-") || is_secret_filename(last) {
        return None;
    }
    // Skip hidden dot-dirs/files and non-markdown files (unless it is a directory event).
    if is_ignored_dir(last) {
        return None;
    }
    if !is_supported_vault_filename(last) && !event_path.is_dir() {
        // For removed directories, `event_path.is_dir()` is false; allow entries without a dot extension
        // only when they don't exist anymore so folder deletions refresh the tree cleanly.
        if event_path.exists() || last.contains('.') {
            return None;
        }
    }

    Some(parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watcher_filters_ignored_dirs_secrets_and_temp_files() {
        let root = if cfg!(windows) {
            r"C:\Users\dev\vault"
        } else {
            "/tmp/vault"
        };

        let p = |rel: &str| {
            let mut pb = PathBuf::from(root);
            for part in rel.split('/') {
                pb.push(part);
            }
            pb
        };

        assert_eq!(
            relative_path_if_relevant(root, &p("docs/plan.md")),
            Some("docs/plan.md".to_string())
        );
        assert_eq!(
            relative_path_if_relevant(root, &p("README.markdown")),
            Some("README.markdown".to_string())
        );
        assert_eq!(
            relative_path_if_relevant(root, &p("notes/scratch.txt")),
            Some("notes/scratch.txt".to_string())
        );

        assert_eq!(relative_path_if_relevant(root, &p(".git/HEAD")), None);
        assert_eq!(
            relative_path_if_relevant(root, &p("node_modules/a/README.md")),
            None
        );
        assert_eq!(relative_path_if_relevant(root, &p(".env")), None);
        assert_eq!(relative_path_if_relevant(root, &p("keys/secret.pem")), None);
        assert_eq!(
            relative_path_if_relevant(root, &p("docs/.karsabase-123.tmp")),
            None
        );
        assert_eq!(relative_path_if_relevant(root, &p("docs/image.png")), None);
    }

    #[test]
    fn self_write_tracker_suppresses_matching_and_bulk_writes() {
        let tracker = SelfWriteTracker::default();
        assert!(!tracker.is_suppressed("docs/spec.md"));

        tracker.mark_rel_path(r"docs\Spec.md");
        assert!(tracker.is_suppressed("docs/spec.md"));
        assert!(!tracker.is_suppressed("docs/other.md"));

        tracker.mark_bulk();
        assert!(tracker.is_suppressed("docs/other.md"));

        tracker.clear();
        assert!(!tracker.is_suppressed("docs/spec.md"));
        assert!(!tracker.is_suppressed("docs/other.md"));
    }
}
