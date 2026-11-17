//! Opens the user's terminal at a folder and runs a command there. macOS only for now.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Terminal {
    #[default]
    Terminal,
    Iterm,
    Ghostty,
}

/// The shell line that resumes a Claude session, or starts a fresh one.
pub fn claude_command(resume: Option<&str>) -> String {
    match resume {
        Some(id) => format!("claude --resume {id}"),
        None => "claude".to_owned(),
    }
}

fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

fn osa_quote(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

/// Opens `terminal` in `dir` and runs `command` there.
pub fn open(terminal: Terminal, dir: &str, command: &str) -> Result<()> {
    let line = format!("cd {} && {}", sh_quote(dir), command);
    let status = match terminal {
        Terminal::Terminal => Command::new("osascript")
            .args(["-e", &format!("tell application \"Terminal\"\nactivate\ndo script \"{}\"\nend tell", osa_quote(&line))])
            .status()?,
        Terminal::Iterm => Command::new("osascript")
            .args(["-e", &format!(
                "tell application \"iTerm\"\nactivate\nset w to (create window with default profile)\ntell current session of w to write text \"{}\"\nend tell",
                osa_quote(&line)
            )])
            .status()?,
        Terminal::Ghostty => Command::new("open")
            .args(["-na", "Ghostty", "--args", &format!("--working-directory={dir}"), "-e", "sh", "-c", &line])
            .status()?,
    };
    if status.success() { Ok(()) } else { Err(Error::Other(format!("could not open {terminal:?}"))) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting() {
        assert_eq!(sh_quote("a'b"), "'a'\\''b'");
        assert_eq!(claude_command(Some("abc")), "claude --resume abc");
        assert_eq!(osa_quote(r#"say "hi""#), r#"say \"hi\""#);
    }
}
