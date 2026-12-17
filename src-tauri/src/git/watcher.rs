use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

pub struct RepoWatcher {
    _watcher: RecommendedWatcher,
}

impl RepoWatcher {
    pub fn new(path: &str, app_handle: AppHandle) -> Result<Self, String> {
        let (tx, rx) = mpsc::channel();

        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                if let Ok(event) = res {
                    let _ = tx.send(event);
                }
            },
            Config::default().with_poll_interval(Duration::from_secs(2)),
        )
        .map_err(|e| format!("Failed to create watcher: {}", e))?;

        watcher
            .watch(Path::new(path), RecursiveMode::Recursive)
            .map_err(|e| format!("Failed to watch path: {}", e))?;

        let handle = app_handle.clone();
        std::thread::spawn(move || {
            let mut pending = false;
            let mut last_emit = std::time::Instant::now();
            loop {
                match rx.recv_timeout(Duration::from_millis(200)) {
                    Ok(event) => {
                        if is_relevant(&event) {
                            pending = true;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        // Drain phase: if we have a pending change and enough time
                        // has passed since last emit, fire now.
                        if pending && last_emit.elapsed() >= Duration::from_millis(300) {
                            let _ = handle.emit("fs-changed", ());
                            last_emit = std::time::Instant::now();
                            pending = false;
                        }
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => break,
                }

                // Also emit immediately if pending and debounce window elapsed
                if pending && last_emit.elapsed() >= Duration::from_millis(500) {
                    let _ = handle.emit("fs-changed", ());
                    last_emit = std::time::Instant::now();
                    pending = false;
                }
            }
        });

        Ok(RepoWatcher { _watcher: watcher })
    }
}

/// Whether a file system event should trigger a status refresh.
///
/// Access events (a file merely opened or read) are ignored: the app itself
/// reads `.git/index` and work-tree files on every status refresh and diff, so
/// reacting to them makes refreshes trigger themselves in a loop.
/// Changes inside `.git/` are ignored too, except refs, HEAD and the index
/// (branch, commit and staging operations).
fn is_relevant(event: &Event) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    event.paths.iter().any(|p| {
        let p_str = p.to_string_lossy();
        if p_str.contains(".git/refs") || p_str.contains(".git/HEAD") || p_str.contains(".git/index") {
            return true;
        }
        !(p_str.contains(".git/") || p_str.contains(".git\\"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use notify::event::{AccessKind, AccessMode, CreateKind, DataChange, ModifyKind};
    use std::path::PathBuf;

    fn ev(kind: EventKind, path: &str) -> Event {
        Event::new(kind).add_path(PathBuf::from(path))
    }

    #[test]
    fn test_access_events_are_ignored() {
        let open = EventKind::Access(AccessKind::Open(AccessMode::Any));
        assert!(!is_relevant(&ev(open, "/repo/src/main.rs")));
        assert!(!is_relevant(&ev(open, "/repo/.git/index")));
        let close = EventKind::Access(AccessKind::Close(AccessMode::Write));
        assert!(!is_relevant(&ev(close, "/repo/src/main.rs")));
    }

    #[test]
    fn test_worktree_changes_are_relevant() {
        let modify = EventKind::Modify(ModifyKind::Data(DataChange::Any));
        assert!(is_relevant(&ev(modify, "/repo/src/main.rs")));
        assert!(is_relevant(&ev(EventKind::Create(CreateKind::File), "/repo/new.txt")));
    }

    #[test]
    fn test_git_internals_filtered_except_refs_head_index() {
        let modify = EventKind::Modify(ModifyKind::Any);
        assert!(!is_relevant(&ev(modify, "/repo/.git/objects/ab/cdef")));
        assert!(!is_relevant(&ev(modify, "/repo/.git/logs/HEAD")));
        assert!(is_relevant(&ev(modify, "/repo/.git/index")));
        assert!(is_relevant(&ev(modify, "/repo/.git/HEAD")));
        assert!(is_relevant(&ev(modify, "/repo/.git/refs/heads/main")));
    }
}
