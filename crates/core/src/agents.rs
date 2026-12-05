//! Claude's own agents view: the sessions Claude Code is running on this Mac right now, in the
//! background or in another terminal. Read through `claude agents --json`, the interface Claude
//! documents for scripts; the files under `~/.claude/jobs` are not stable.

use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentKind {
    /// Runs without a terminal: `claude attach <id>` opens it in one.
    Background,
    /// Sits in someone's terminal already, so it cannot be opened a second time.
    Interactive,
}

/// What an agent is doing, in the words Claude's list uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AgentState {
    Working,
    /// Stopped on something only the person can give.
    Blocked,
    #[serde(other)]
    Resting,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Agent {
    /// The short id `claude attach` takes. Only a background agent has one.
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub session_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    pub cwd: String,
    pub kind: AgentKind,
    #[serde(default = "resting")]
    pub state: AgentState,
    /// When Claude started it, in milliseconds since 1970; orders the rail like Claude's list.
    #[serde(default)]
    pub started_at: Option<i64>,
    /// The project whose folder the agent works in; filled in by the caller, never by Claude.
    #[serde(default)]
    pub project: Option<String>,
}

fn resting() -> AgentState {
    AgentState::Resting
}

/// Reads Claude's list. An entry this build cannot read is skipped, so a new field or kind in a
/// later Claude never empties the whole list.
pub fn parse(json: &str) -> Vec<Agent> {
    let entries: Vec<serde_json::Value> = serde_json::from_str(json).unwrap_or_default();
    entries.into_iter().filter_map(|entry| serde_json::from_value(entry).ok()).collect()
}

/// The agents running now. Empty when Claude is not installed or has none.
pub fn list() -> Vec<Agent> {
    Command::new("claude")
        .args(["agents", "--json"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map(|out| parse(&String::from_utf8_lossy(&out.stdout)))
        .unwrap_or_default()
}

/// Stops a background agent and takes it off Claude's list. Claude keeps the conversation and
/// refuses `rm` when the agent's worktree has unpushed work, which is then left as it is.
pub fn remove(id: &str) {
    for verb in ["stop", "rm"] {
        let _ = Command::new("claude").args([verb, id]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
}

/// The project an agent belongs to: the one whose folder holds its working folder, the deepest
/// when folders nest. A worktree inside the project's folder counts.
pub fn project_for<'a>(cwd: &str, folders: impl IntoIterator<Item = (&'a str, &'a Path)>) -> Option<String> {
    folders
        .into_iter()
        .filter(|(_, folder)| Path::new(cwd).starts_with(folder))
        .max_by_key(|(_, folder)| folder.components().count())
        .map(|(id, _)| id.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_s_list_is_read_and_unknown_entries_are_skipped() {
        let json = r#"[
            {"id":"0fb3","cwd":"/u/a","kind":"background","sessionId":"0fb3-x","name":"install","state":"blocked","startedAt":1},
            {"pid":7,"cwd":"/u/b","kind":"interactive","sessionId":"s2","state":"done"},
            {"cwd":"/u/c","kind":"hologram"}
        ]"#;
        let agents = parse(json);
        assert_eq!(agents.len(), 2);
        assert_eq!((agents[0].id.as_deref(), agents[0].kind, agents[0].state), (Some("0fb3"), AgentKind::Background, AgentState::Blocked));
        assert_eq!((agents[1].id.as_deref(), agents[1].kind, agents[1].state), (None, AgentKind::Interactive, AgentState::Resting));
        assert_eq!((agents[0].started_at, agents[1].started_at), (Some(1), None));
        assert!(parse("not json").is_empty());
    }

    #[test]
    fn an_agent_belongs_to_the_deepest_project_folder_around_it() {
        let folders = [("apps", Path::new("/u/apps")), ("ow", Path::new("/u/apps/ow")), ("other", Path::new("/u/other"))];
        assert_eq!(project_for("/u/apps/ow/.claude/worktrees/x", folders).as_deref(), Some("ow"));
        assert_eq!(project_for("/u/apps/owl", folders).as_deref(), Some("apps"));
        assert_eq!(project_for("/u", folders), None);
    }
}
