//! Text copied out of a terminal. The webview's own Copy does not see xterm's selection, and
//! Claude Code's copy arrives as an OSC 52 escape, so the window hands the text to `pbcopy`.

use std::io::Write;
use std::process::{Command, Stdio};

use super::{err, CmdResult};

/// Puts `text` on the Mac's clipboard.
#[tauri::command]
pub fn clipboard_write(text: String) -> CmdResult<()> {
    let mut child = Command::new("pbcopy").stdin(Stdio::piped()).spawn().map_err(err)?;
    child.stdin.take().ok_or("pbcopy has no input")?.write_all(text.as_bytes()).map_err(err)?;
    let status = child.wait().map_err(err)?;
    if status.success() { Ok(()) } else { Err(format!("pbcopy failed: {status}")) }
}
