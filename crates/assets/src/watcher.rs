//! Debounced filesystem watching of library roots.

use std::path::PathBuf;
use std::sync::mpsc;
use std::time::Duration;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use crate::{AssetError, Result};

/// Quiet period after the last filesystem event before a rescan fires.
pub const DEBOUNCE: Duration = Duration::from_millis(600);

/// Watches directories and invokes a callback (debounced) when they change.
/// Watching stops when this value is dropped.
pub struct LibraryWatcher {
    _watcher: RecommendedWatcher,
}

impl LibraryWatcher {
    pub fn start(roots: &[PathBuf], on_change: impl Fn() + Send + 'static) -> Result<Self> {
        let (tx, rx) = mpsc::channel::<()>();
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
            if let Ok(event) = event
                && !event.kind.is_access()
            {
                let _ = tx.send(());
            }
        })
        .map_err(|e| AssetError::Watch(e.to_string()))?;
        for root in roots.iter().filter(|r| r.is_dir()) {
            watcher.watch(root, RecursiveMode::Recursive).map_err(|e| AssetError::Watch(e.to_string()))?;
        }
        std::thread::Builder::new()
            .name("asset-watcher".to_owned())
            .spawn(move || {
                while rx.recv().is_ok() {
                    loop {
                        match rx.recv_timeout(DEBOUNCE) {
                            Ok(()) => {}
                            Err(mpsc::RecvTimeoutError::Timeout) => break,
                            Err(mpsc::RecvTimeoutError::Disconnected) => return,
                        }
                    }
                    on_change();
                }
            })
            .map_err(|e| AssetError::Watch(e.to_string()))?;
        Ok(Self { _watcher: watcher })
    }
}
