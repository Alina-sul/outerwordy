//! A self-test for the one path no unit test reaches: a real shell, through the pty host and the
//! window's channel, drawn by the terminal pane. Start the app with `OUTERWORDY_SELFTEST=<file>`;
//! the window runs the check, the verdict lands in that file and the app quits.

use super::{err, CmdResult};

const ENV: &str = "OUTERWORDY_SELFTEST";

/// Whether this run was started as a self-test.
#[tauri::command]
pub fn selftest_wanted() -> bool {
    std::env::var_os(ENV).is_some()
}

/// Writes the window's verdict where the caller asked for it and quits.
#[tauri::command]
pub fn selftest_report(app: tauri::AppHandle, report: String) -> CmdResult<()> {
    let path = std::env::var_os(ENV).ok_or("not a self-test run")?;
    std::fs::write(path, report).map_err(err)?;
    app.exit(0);
    Ok(())
}
