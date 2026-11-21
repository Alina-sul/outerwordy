//! Tells the window when a terminal's state changes: a session starts needing an answer, a turn
//! ends, a program exits. The hooks write small files; this compares the list once a second and
//! sends it only when something differs.

use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::commands::terminal::term_list;

const TICK: Duration = Duration::from_secs(1);

/// Starts the watcher. Changes arrive in the window as a `sessions` event carrying the full list.
pub fn spawn(app: AppHandle) {
    std::thread::spawn(move || {
        let mut last = String::new();
        loop {
            std::thread::sleep(TICK);
            let list = term_list();
            let Ok(snapshot) = serde_json::to_string(&list) else { continue };
            if snapshot != last {
                last = snapshot;
                let _ = app.emit("sessions", &list);
            }
        }
    });
}
