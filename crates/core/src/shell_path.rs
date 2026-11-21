//! A Mac app opened from Finder gets a bare `PATH` without Homebrew or `~/.local/bin`, so `gh`,
//! `git` and `claude` would not be found. This adopts the `PATH` the user's login shell has.

use std::path::PathBuf;
use std::process::{Command, Stdio};

const MARK: &str = "__OW_PATH__";

/// Pulls the value between the two markers out of whatever else the shell printed at startup.
fn between_marks(out: &str) -> Option<&str> {
    let start = out.find(MARK)? + MARK.len();
    let end = out[start..].find(MARK)? + start;
    Some(&out[start..end]).filter(|p| !p.is_empty())
}

/// Adds the usual tool folders that `path` lacks, keeping its order.
fn with_fallbacks(path: &str, home: Option<PathBuf>) -> String {
    let mut dirs: Vec<String> = path.split(':').filter(|d| !d.is_empty()).map(str::to_owned).collect();
    let mut extra = vec!["/opt/homebrew/bin".to_owned(), "/usr/local/bin".to_owned()];
    if let Some(home) = home {
        extra.push(home.join(".local/bin").to_string_lossy().into_owned());
        extra.push(home.join(".claude/local").to_string_lossy().into_owned());
    }
    for d in extra {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    dirs.join(":")
}

/// Sets this process's `PATH` from the login shell. Call once at startup, before any thread
/// spawns a command.
pub fn adopt_login_path() {
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/zsh".into());
    let script = format!("printf '{MARK}%s{MARK}' \"$PATH\"");
    let from_shell = Command::new(shell)
        .args(["-ilc", &script])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()
        .and_then(|o| between_marks(&String::from_utf8_lossy(&o.stdout)).map(str::to_owned));
    let current = from_shell.or_else(|| std::env::var("PATH").ok()).unwrap_or_default();
    std::env::set_var("PATH", with_fallbacks(&current, dirs::home_dir()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_path_between_marks_and_ignores_shell_noise() {
        let out = format!("welcome banner\n{MARK}/a:/b{MARK}\n");
        assert_eq!(between_marks(&out), Some("/a:/b"));
        assert_eq!(between_marks("no marks"), None);
        assert_eq!(between_marks(&format!("{MARK}{MARK}")), None);
    }

    #[test]
    fn fallbacks_are_appended_once() {
        let p = with_fallbacks("/usr/bin:/opt/homebrew/bin", Some(PathBuf::from("/Users/x")));
        assert_eq!(p, "/usr/bin:/opt/homebrew/bin:/usr/local/bin:/Users/x/.local/bin:/Users/x/.claude/local");
    }
}
