//! Who is live on what. Each person writes `presence/<login>.json` into the data repo; the
//! app shows the others' files. The shared git repo is the shared space, nothing else needed.

use std::fs;
use std::path::Path;

use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Presence {
    pub login: String,
    pub at: DateTime<Utc>,
    /// The project with a running Claude session, if any.
    pub project: Option<String>,
    pub machine: String,
    /// The move this person has in progress, as text, so the other can see it without a lookup.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub doing: Option<String>,
}

/// Minutes between heartbeat rewrites when nothing changed, to keep the repo history quiet.
const HEARTBEAT_MINUTES: i64 = 30;

fn file(root: &Path, login: &str) -> std::path::PathBuf {
    root.join("presence").join(format!("{login}.json"))
}

/// Writes the file when the live project changed or the heartbeat is due. Returns whether it wrote.
pub fn write(root: &Path, p: &Presence) -> bool {
    let path = file(root, &p.login);
    if let Some(prev) = fs::read_to_string(&path).ok().and_then(|t| serde_json::from_str::<Presence>(&t).ok()) {
        if prev.project == p.project && prev.doing == p.doing && p.at - prev.at < Duration::minutes(HEARTBEAT_MINUTES) {
            return false;
        }
    }
    let _ = fs::create_dir_all(path.parent().unwrap());
    match serde_json::to_string_pretty(p) {
        Ok(text) => fs::write(path, text + "\n").is_ok(),
        Err(_) => false,
    }
}

/// Everyone's presence, newest first. Entries older than a day are dropped.
pub fn read_all(root: &Path) -> Vec<Presence> {
    let mut out: Vec<Presence> = fs::read_dir(root.join("presence"))
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| fs::read_to_string(e.path()).ok())
                .filter_map(|t| serde_json::from_str(&t).ok())
                .filter(|p: &Presence| Utc::now() - p.at < Duration::days(1))
                .collect()
        })
        .unwrap_or_default();
    out.sort_by(|a, b| b.at.cmp(&a.at));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_only_on_change_or_heartbeat() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = Presence { login: "a".into(), at: Utc::now(), project: Some("x".into()), machine: "m".into(), doing: None };
        assert!(write(dir.path(), &p));
        assert!(!write(dir.path(), &p), "same state, too soon");
        p.project = None;
        assert!(write(dir.path(), &p), "live project changed");
        assert_eq!(read_all(dir.path()).len(), 1);
    }
}
