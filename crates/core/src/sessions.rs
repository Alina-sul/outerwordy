//! Reads what Claude Code leaves on this machine: transcripts under `~/.claude/projects/` and
//! the `claude` processes currently running. Nothing here drives Claude; it only looks.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub cwd: String,
    pub title: Option<String>,
    pub last_at: DateTime<Utc>,
    pub running: bool,
}

#[derive(Debug, Clone)]
pub struct RunningClaude {
    pub pid: u32,
    pub cwd: Option<String>,
    pub resume_id: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SessionScanner {
    projects_dir: PathBuf,
}

/// Claude Code names a project folder after its path with every `/` and `.` turned into `-`.
pub fn encode_path(path: &str) -> String {
    path.chars().map(|c| if c == '/' || c == '.' { '-' } else { c }).collect()
}

fn expand_home(p: &str) -> String {
    match (p.strip_prefix("~/"), dirs::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest).to_string_lossy().into_owned(),
        _ => p.to_owned(),
    }
}

impl Default for SessionScanner {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        SessionScanner { projects_dir: home.join(".claude").join("projects") }
    }
}

impl SessionScanner {
    pub fn new(projects_dir: impl Into<PathBuf>) -> Self {
        SessionScanner { projects_dir: projects_dir.into() }
    }

    /// Sessions whose working directory is `local_path` or a folder inside it (worktrees
    /// included), newest first. Background-job folders are skipped.
    pub fn sessions_for(&self, local_path: &str, running: &[RunningClaude]) -> Vec<Session> {
        let local = expand_home(local_path);
        let key = encode_path(&local);
        let mut out = Vec::new();
        let Ok(dirs) = fs::read_dir(&self.projects_dir) else { return out };
        for d in dirs.flatten() {
            let name = d.file_name().to_string_lossy().into_owned();
            if !(name == key || name.starts_with(&format!("{key}-"))) || name.contains("-claude-jobs-") {
                continue;
            }
            let Ok(files) = fs::read_dir(d.path()) else { continue };
            for f in files.flatten() {
                let path = f.path();
                if path.extension().is_none_or(|e| e != "jsonl") {
                    continue;
                }
                if let Some(s) = read_session(&path, running) {
                    out.push(s);
                }
            }
        }
        out.sort_by(|a, b| b.last_at.cmp(&a.last_at));
        out
    }

    /// Most recent session activity for a path, if any.
    pub fn last_activity(&self, local_path: &str) -> Option<DateTime<Utc>> {
        self.sessions_for(local_path, &[]).first().map(|s| s.last_at)
    }

    /// Where Claude Code keeps conversation `session_id`, in whichever project folder it lives.
    /// For a session whose hooks never reported its transcript (resumed and not yet run).
    pub fn transcript_of(&self, session_id: &str) -> Option<PathBuf> {
        let name = format!("{session_id}.jsonl");
        fs::read_dir(&self.projects_dir).ok()?.flatten().map(|dir| dir.path().join(&name)).find(|path| path.is_file())
    }
}

/// Reads only the lines we need: the id and cwd from the first message line, the AI title and
/// last prompt wherever they appear. Transcripts can be megabytes; this is a few string scans.
fn read_session(path: &Path, running: &[RunningClaude]) -> Option<Session> {
    let meta = fs::metadata(path).ok()?;
    if meta.len() > 64 * 1024 * 1024 {
        return None;
    }
    let text = fs::read_to_string(path).ok()?;
    let id = path.file_stem()?.to_string_lossy().into_owned();
    let mut cwd = None;
    let mut title = None;
    let mut last_prompt = None;
    let mut first_user = None;
    for line in text.lines() {
        if line.len() > 200_000 {
            continue;
        }
        if cwd.is_none() && line.contains("\"cwd\"") {
            cwd = field(line, "cwd");
        }
        if line.contains("\"type\":\"ai-title\"") {
            title = field(line, "aiTitle");
        } else if line.contains("\"type\":\"last-prompt\"") {
            last_prompt = field(line, "lastPrompt");
        } else if first_user.is_none() && line.starts_with("{\"parentUuid\":null") && line.contains("\"type\":\"user\"") {
            first_user = field(line, "content").map(|s| s.chars().take(120).collect());
        }
    }
    let cwd = cwd?;
    let last_at: DateTime<Utc> = meta.modified().ok()?.into();
    let is_running = running.iter().any(|r| r.resume_id.as_deref() == Some(id.as_str()))
        || running.iter().any(|r| r.cwd.as_deref() == Some(cwd.as_str()) && Utc::now().signed_duration_since(last_at).num_minutes() < 30);
    Some(Session { id, cwd, title: title.or(last_prompt).or(first_user), last_at, running: is_running })
}

/// Pulls a top-level-ish string field out of a JSON line without parsing the whole thing.
fn field(line: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = line.find(&needle)? + needle.len();
    let rest = &line[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push(' '),
                't' => out.push(' '),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        out.push(ch);
                    }
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

/// Interactive `claude` processes with their working directories. Daemons and pty hosts are
/// skipped. Uses `ps` and `lsof`, so it is macOS/Linux only and best effort.
pub fn running_claudes() -> Vec<RunningClaude> {
    let Ok(out) = Command::new("ps").args(["-eo", "pid=,args="]).output() else { return vec![] };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut found = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        let Some((pid, args)) = line.split_once(' ') else { continue };
        let Ok(pid) = pid.trim().parse::<u32>() else { continue };
        let first = args.split_whitespace().next().unwrap_or("");
        let is_claude = first == "claude" || first.ends_with("/claude");
        if !is_claude || args.contains(" daemon ") || args.contains("bg-pty") || args.contains("--bg-spare") {
            continue;
        }
        let resume_id = args
            .split_whitespace()
            .skip_while(|a| *a != "--resume" && *a != "-r")
            .nth(1)
            .map(str::to_owned);
        found.push(RunningClaude { pid, cwd: cwd_of(pid), resume_id });
    }
    found
}

fn cwd_of(pid: u32) -> Option<String> {
    let out = Command::new("lsof").args(["-a", "-p", &pid.to_string(), "-d", "cwd", "-Fn"]).output().ok()?;
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix('n').map(str::to_owned))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_like_claude_code() {
        assert_eq!(
            encode_path("/Users/a/.claude/jobs"),
            "-Users-a--claude-jobs"
        );
    }

    #[test]
    fn extracts_fields_cheaply() {
        let line = r#"{"type":"ai-title","aiTitle":"Fix the \"thing\" — now","sessionId":"x"}"#;
        assert_eq!(field(line, "aiTitle").as_deref(), Some("Fix the \"thing\" — now"));
        assert_eq!(field(line, "missing"), None);
    }

    #[test]
    fn finds_sessions_in_matching_and_worktree_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let key = encode_path("/Users/a/proj");
        for (sub, id) in [(key.clone(), "s1"), (format!("{key}--claude-worktrees-x"), "s2"), (format!("{key}ect"), "s3")] {
            let d = dir.path().join(sub);
            fs::create_dir_all(&d).unwrap();
            fs::write(d.join(format!("{id}.jsonl")), "{\"parentUuid\":null,\"type\":\"user\",\"cwd\":\"/Users/a/proj\",\"message\":{\"content\":\"hello\"}}\n{\"type\":\"ai-title\",\"aiTitle\":\"Hello\"}\n").unwrap();
        }
        let s = SessionScanner::new(dir.path()).sessions_for("/Users/a/proj", &[]);
        let mut ids: Vec<_> = s.iter().map(|s| s.id.as_str()).collect();
        ids.sort();
        assert_eq!(ids, ["s1", "s2"], "sibling `project` folder is not ours");
        assert_eq!(s[0].title.as_deref(), Some("Hello"));
    }
}
