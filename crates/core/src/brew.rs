//! Claude Code installed with Homebrew: whether a newer version is out, and upgrading it. The
//! top bar offers the upgrade the way it offers Outerwordy's own update. A Claude installed any
//! other way is not this module's business, so the check simply finds nothing.

use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, Result};

/// The Homebrew name of Claude Code, as a cask or a formula.
const PACKAGE: &str = "claude-code";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClaudeUpdate {
    pub current: String,
    pub latest: String,
}

/// Reads `brew outdated --json=v2`: the Claude Code entry, cask or formula, when there is one.
pub fn parse_outdated(body: &str) -> Option<ClaudeUpdate> {
    let v: Value = serde_json::from_str(body).ok()?;
    let entries = ["casks", "formulae"].into_iter().filter_map(|k| v[k].as_array()).flatten();
    let entry = entries.into_iter().find(|e| e["name"] == PACKAGE)?;
    let current = entry["installed_versions"].as_array()?.last()?.as_str()?.to_owned();
    let latest = entry["current_version"].as_str()?.to_owned();
    Some(ClaudeUpdate { current, latest })
}

fn brew(args: &[&str]) -> Result<std::process::Output> {
    Command::new("brew").args(args).output().map_err(|e| Error::Other(format!("couldn't run brew: {e}")))
}

/// Refreshes Homebrew's package list, then asks whether Claude Code is behind. `Ok(None)` when it
/// is current, not installed with Homebrew, or there is no Homebrew at all.
pub fn check() -> Result<Option<ClaudeUpdate>> {
    if Command::new("brew").arg("--version").output().is_err() {
        return Ok(None);
    }
    // Offline is fine: the list on disk still answers, just possibly a little late.
    let _ = brew(&["update", "--quiet"]);
    // `--greedy` because a self-updating cask is otherwise never reported as outdated.
    let out = brew(&["outdated", "--greedy", "--json=v2", PACKAGE])?;
    Ok(parse_outdated(&String::from_utf8_lossy(&out.stdout)))
}

/// Upgrades Claude Code. Running sessions keep the version they started with; new ones get the
/// upgrade.
pub fn upgrade() -> Result<()> {
    let out = brew(&["upgrade", PACKAGE])?;
    if out.status.success() {
        return Ok(());
    }
    Err(Error::Other(format!("brew upgrade: {}", String::from_utf8_lossy(&out.stderr).trim())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_an_outdated_cask() {
        let body = r#"{"formulae":[],"casks":[{"name":"claude-code","installed_versions":["2.1.300"],"current_version":"2.1.326"}]}"#;
        assert_eq!(parse_outdated(body), Some(ClaudeUpdate { current: "2.1.300".into(), latest: "2.1.326".into() }));
    }

    #[test]
    fn finds_an_outdated_formula() {
        let body = r#"{"formulae":[{"name":"claude-code","installed_versions":["1.0.0"],"current_version":"1.1.0"}],"casks":[]}"#;
        assert_eq!(parse_outdated(body).map(|u| u.latest), Some("1.1.0".into()));
    }

    #[test]
    fn nothing_when_current_or_unreadable() {
        assert_eq!(parse_outdated(r#"{"formulae":[],"casks":[]}"#), None);
        assert_eq!(parse_outdated(""), None);
    }
}
