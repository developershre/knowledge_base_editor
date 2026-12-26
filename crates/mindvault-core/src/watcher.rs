use std::path::{Path, PathBuf};
use std::sync::mpsc;

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::error::CoreError;

/// Filesystem change notification emitted by [`VaultWatcher`].
#[derive(Debug, Clone)]
pub struct VaultFsEvent {
    pub paths: Vec<PathBuf>,
}

/// Live recursive filesystem watcher for a MindVault/Orynthia vault directory.
pub struct VaultWatcher {
    _watcher: RecommendedWatcher,
}

impl VaultWatcher {
    /// Start watching `root` recursively, filtering out internal metadata folders
    /// (`.oryntia`, `.mindvault`, `.git`, `node_modules`, `target`).
    pub fn start(root: &Path) -> Result<(Self, mpsc::Receiver<VaultFsEvent>), CoreError> {
        let (tx, rx) = mpsc::channel();
        let root_owned = root.to_path_buf();

        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| {
                let Ok(event) = res else {
                    return;
                };
                if matches!(event.kind, EventKind::Access(_)) {
                    return;
                }
                let relevant: Vec<PathBuf> = event
                    .paths
                    .into_iter()
                    .filter_map(|p| {
                        let rel = p.strip_prefix(&root_owned).ok()?;
                        if should_ignore_rel_path(rel) {
                            return None;
                        }
                        Some(rel.to_path_buf())
                    })
                    .collect();
                if !relevant.is_empty() {
                    let _ = tx.send(VaultFsEvent { paths: relevant });
                }
            },
            Config::default(),
        )
        .map_err(|e| CoreError::InvalidPath(format!("Failed to initialize watcher: {e}")))?;

        watcher
            .watch(root, RecursiveMode::Recursive)
            .map_err(|e| CoreError::InvalidPath(format!("Failed to watch vault: {e}")))?;

        Ok((Self { _watcher: watcher }, rx))
    }
}

fn should_ignore_rel_path(rel: &Path) -> bool {
    rel.components().any(|c| {
        let s = c.as_os_str().to_string_lossy();
        s == ".oryntia"
            || s == ".mindvault"
            || s == ".git"
            || s == "node_modules"
            || s == "target"
            || s.starts_with('.')
    })
}
