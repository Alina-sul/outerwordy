//! Keeps the data repo in step with GitHub without making a click wait for git. Writes ask for
//! a sync; a quiet moment later one commit carries the whole burst. The same thread pulls on a
//! timer so the other person's changes arrive on their own.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use ow_core::Store;
use tauri::{AppHandle, Emitter, Manager};

use crate::AppState;

/// How long writes must stop before they are committed and pushed together.
const QUIET: Duration = Duration::from_secs(4);
/// How often to pull when nothing is waiting to be pushed.
const PULL_EVERY: Duration = Duration::from_secs(60);
const TICK: Duration = Duration::from_secs(1);
const MESSAGE_MAX: usize = 160;

#[derive(Default)]
pub struct SyncQueue {
    /// What changed since the last sync, and when the latest change was asked for.
    pending: Mutex<(Vec<String>, Option<Instant>)>,
}

impl SyncQueue {
    /// Notes that something was written. Returns at once; the worker syncs after `QUIET`.
    pub fn request(&self, what: impl Into<String>) {
        if let Ok(mut p) = self.pending.lock() {
            let what = what.into();
            if !p.0.contains(&what) {
                p.0.push(what);
            }
            p.1 = Some(Instant::now());
        }
    }

    /// The commit message for everything waiting, once writes have been quiet for `quiet`.
    fn take_due(&self, quiet: Duration) -> Option<String> {
        let mut p = self.pending.lock().ok()?;
        if p.1.is_none_or(|at| at.elapsed() < quiet) {
            return None;
        }
        p.1 = None;
        let message: String = std::mem::take(&mut p.0).join("; ").chars().take(MESSAGE_MAX).collect();
        Some(message)
    }
}

/// Starts the worker. Every sync is reported to the window as a `synced` event.
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last = Instant::now();
        loop {
            std::thread::sleep(TICK);
            let state = app.state::<AppState>();
            let due = state.sync.take_due(QUIET);
            if due.is_none() && last.elapsed() < PULL_EVERY {
                continue;
            }
            let data_dir = match state.config.lock() {
                Ok(c) => c.data_dir.clone(),
                Err(_) => continue,
            };
            let report = Store::open(data_dir).sync(due.as_deref().unwrap_or("outerwordy: sync"));
            last = Instant::now();
            let _ = app.emit("synced", &report);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_burst_becomes_one_message_after_the_quiet_time() {
        let q = SyncQueue::default();
        assert_eq!(q.take_due(Duration::ZERO), None, "nothing waiting");
        q.request("p: move");
        q.request("p: move");
        q.request("q: note");
        assert_eq!(q.take_due(Duration::from_secs(60)), None, "still inside the quiet time");
        assert_eq!(q.take_due(Duration::ZERO).as_deref(), Some("p: move; q: note"));
        assert_eq!(q.take_due(Duration::ZERO), None, "taken once");
    }
}
