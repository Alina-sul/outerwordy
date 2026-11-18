//! GitHub through the `gh` CLI, which is already signed in on each machine. No token handling
//! here: if `gh auth status` fails, everything returns `None` and the app says so.

use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::model::Plan;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GhUser {
    pub login: String,
    pub avatar_url: String,
}

fn gh(args: &[&str]) -> Option<String> {
    let out = Command::new("gh").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// The signed-in user, or `None` when `gh` is missing or logged out.
pub fn me() -> Option<GhUser> {
    serde_json::from_str(&gh(&["api", "user", "--jq", "{login: .login, avatarUrl: .avatar_url}"])?).ok()
}

pub fn user(login: &str) -> Option<GhUser> {
    serde_json::from_str(&gh(&["api", &format!("users/{login}"), "--jq", "{login: .login, avatarUrl: .avatar_url}"])?).ok()
}

/// Closed / total issues (pull requests excluded) and open pull requests for `owner/name`.
pub fn plan(slug: &str) -> Option<Plan> {
    let issues = gh(&["api", "--paginate", &format!("repos/{slug}/issues?state=all&per_page=100"), "--jq", ".[] | select(.pull_request == null) | .state"])?;
    let total = issues.lines().filter(|l| !l.is_empty()).count() as u32;
    let done = issues.lines().filter(|l| *l == "closed").count() as u32;
    let open_prs = gh(&["api", &format!("repos/{slug}/pulls?state=open&per_page=100"), "--jq", "length"])
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let merged_prs = gh(&["api", "--paginate", &format!("repos/{slug}/pulls?state=closed&per_page=100"), "--jq", "[.[] | select(.merged_at != null)] | length"])
        .map(|s| s.lines().filter_map(|l| l.parse::<u32>().ok()).sum())
        .unwrap_or(0);
    Some(Plan { done, total, open_prs, merged_prs })
}
