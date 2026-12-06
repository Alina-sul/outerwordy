//! Self-update from GitHub Releases, through the `gh` CLI so a private repo works with the login
//! the user already has. A release carries `Outerwordy-macos-arm64.tar.gz` (the `.app`, with the
//! `ow` CLI inside it); the app downloads it, swaps its own bundle in place, re-signs ad hoc and
//! reopens. The pattern is crdash's.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, Result};

/// The release asset every installed copy downloads.
pub const ASSET: &str = "Outerwordy-macos-arm64.tar.gz";
/// Where releases are published unless the config says otherwise.
pub const DEFAULT_REPO: &str = "avocadev-labs/outerwordy";
const BUNDLE_NAME: &str = "Outerwordy.app";
const NOTES_MAX: usize = 600;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub tag: String,
    pub version: String,
    pub notes: String,
    pub url: String,
}

fn parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

/// Whether `candidate` is a later version than `current` (numeric, `v` prefix ignored).
pub fn newer(candidate: &str, current: &str) -> bool {
    parts(candidate) > parts(current)
}

/// The `.app` bundle an executable lives in, when it is `<bundle>/Contents/MacOS/<exe>`.
pub fn bundle_of(exe: &Path) -> Option<PathBuf> {
    let bundle = exe.parent()?.parent()?.parent()?;
    (bundle.extension()? == "app").then(|| bundle.to_path_buf())
}

/// Reads a `releases/latest` response: an update only when it is newer and carries the asset.
pub fn parse_release(body: &str, current: &str) -> Option<Update> {
    let v: Value = serde_json::from_str(body).ok()?;
    let has_asset = v["assets"].as_array()?.iter().any(|a| a["name"] == ASSET);
    let tag = v["tag_name"].as_str()?.to_owned();
    if !has_asset || !newer(&tag, current) {
        return None;
    }
    let notes: String = v["body"].as_str().unwrap_or("").chars().take(NOTES_MAX).collect();
    Some(Update { version: tag.trim_start_matches('v').to_owned(), tag, notes, url: v["html_url"].as_str().unwrap_or("").to_owned() })
}

fn run(cmd: &str, args: &[&str]) -> Result<String> {
    let out = Command::new(cmd).args(args).output().map_err(|e| Error::Other(format!("couldn't run {cmd}: {e}")))?;
    if !out.status.success() {
        return Err(Error::Other(format!("{cmd}: {}", String::from_utf8_lossy(&out.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Looks for a newer release. `Ok(None)` when up to date or the repo has no release yet; an
/// error when `gh` is missing or has no access, so the window can say why there are no updates.
pub fn check(repo: &str, current: &str) -> Result<Option<Update>> {
    let out = Command::new("gh")
        .args(["api", &format!("repos/{repo}/releases/latest")])
        .output()
        .map_err(|e| Error::Other(format!("couldn't run gh: {e}")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        // A repo without releases answers 404 too; only a missing login or access is worth a warning.
        if stderr.contains("HTTP 404") {
            return Ok(None);
        }
        // The API allows 5,000 calls an hour shared by every tool on the account; once other
        // sessions use them up, git still answers, so the button shows anyway.
        if let Some(found) = latest_tag(repo).filter(|tag| newer(tag, current)) {
            return Ok(Some(from_tag(repo, &found)));
        }
        return Err(Error::Other(format!("updates need GitHub access to {repo}: {}", stderr.trim())));
    }
    Ok(parse_release(&String::from_utf8_lossy(&out.stdout), current))
}

/// The highest `v*` tag on the repo, read through git rather than GitHub's rate-limited API.
fn latest_tag(repo: &str) -> Option<String> {
    let out = Command::new("git")
        .args(["-c", "credential.https://github.com.helper=!gh auth git-credential"])
        .args(["ls-remote", "--tags", "--refs", &format!("https://github.com/{repo}.git"), "v*"])
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .ok()?;
    out.status.success().then(|| highest_tag(&String::from_utf8_lossy(&out.stdout)))?
}

/// The highest version among `ls-remote` lines (`<sha>\trefs/tags/v1.2.3`).
fn highest_tag(listing: &str) -> Option<String> {
    listing.lines().filter_map(|l| l.split("refs/tags/").nth(1)).map(str::to_owned).max_by_key(|t| parts(t))
}

/// An update known only from its tag: the notes wait for the release page.
fn from_tag(repo: &str, tag: &str) -> Update {
    Update { version: tag.trim_start_matches('v').to_owned(), tag: tag.to_owned(), notes: String::new(), url: format!("https://github.com/{repo}/releases/tag/{tag}") }
}

/// The version a bundle says it is, from its `Info.plist`.
pub fn bundle_version(bundle: &Path) -> Result<String> {
    let plist = bundle.join("Contents/Info.plist");
    run("/usr/libexec/PlistBuddy", &["-c", "Print :CFBundleShortVersionString", &plist.to_string_lossy()])
}

/// Downloads `update`, checks it is the version it claims, and puts it where `bundle` is.
/// `work_dir` is scratch space; the running process keeps working until it is restarted.
pub fn apply(repo: &str, update: &Update, bundle: &Path, work_dir: &Path) -> Result<()> {
    let _ = std::fs::remove_dir_all(work_dir);
    std::fs::create_dir_all(work_dir)?;
    let dir = work_dir.to_string_lossy();
    run("gh", &["release", "download", &update.tag, "-R", repo, "-p", ASSET, "-D", &dir, "--clobber"]).map_err(|e| match e {
        Error::Other(m) if m.contains("rate limit") => Error::Other("GitHub's hourly limit is used up by other tools; try again in a few minutes".into()),
        e => e,
    })?;
    run("tar", &["-xzf", &work_dir.join(ASSET).to_string_lossy(), "-C", &dir])?;
    let fresh = work_dir.join(BUNDLE_NAME);
    let _ = run("xattr", &["-cr", &fresh.to_string_lossy()]);
    let reported = bundle_version(&fresh)?;
    if reported != update.version {
        return Err(Error::Other(format!("downloaded build reports {reported}, expected {}", update.version)));
    }
    swap(&fresh, bundle)?;
    let _ = run("codesign", &["--force", "--deep", "--sign", "-", &bundle.to_string_lossy()]);
    Ok(())
}

/// Replaces `bundle` with `fresh`, keeping the old one until the new one is in place.
fn swap(fresh: &Path, bundle: &Path) -> Result<()> {
    let parent = bundle.parent().ok_or_else(|| Error::Other("bundle has no parent folder".into()))?;
    let staged = parent.join(".Outerwordy.app.new");
    let old = parent.join(".Outerwordy.app.old");
    let _ = std::fs::remove_dir_all(&staged);
    let _ = std::fs::remove_dir_all(&old);
    // `ditto` keeps symlinks and permissions inside the bundle; a plain copy would not.
    run("ditto", &[&fresh.to_string_lossy(), &staged.to_string_lossy()])?;
    std::fs::rename(bundle, &old)?;
    if let Err(e) = std::fs::rename(&staged, bundle) {
        std::fs::rename(&old, bundle)?;
        return Err(e.into());
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(())
}

/// Reopens the bundle a moment after the caller exits.
pub fn relaunch(bundle: &Path) {
    let cmd = format!("sleep 1; open -n '{}'", bundle.to_string_lossy().replace('\'', "'\\''"));
    let _ = Command::new("sh").args(["-c", &cmd]).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_numerically() {
        assert!(newer("v0.10.0", "0.9.3"));
        assert!(newer("0.2.0", "0.1.9"));
        assert!(!newer("v0.2.0", "0.2.0"));
        assert!(!newer("0.1.0", "0.2.0"));
    }

    #[test]
    fn finds_the_bundle_around_an_executable() {
        let exe = Path::new("/Applications/Outerwordy.app/Contents/MacOS/outerwordy");
        assert_eq!(bundle_of(exe), Some(PathBuf::from("/Applications/Outerwordy.app")));
        assert_eq!(bundle_of(Path::new("/repo/target/debug/outerwordy")), None);
    }

    #[test]
    fn the_highest_tag_wins_numerically() {
        let listing = "a\trefs/tags/v0.8.9\nb\trefs/tags/v0.8.24\nc\trefs/tags/v0.8.10\n";
        assert_eq!(highest_tag(listing).as_deref(), Some("v0.8.24"));
        assert_eq!(highest_tag(""), None);
    }

    #[test]
    fn a_release_is_an_update_only_when_newer_and_complete() {
        let body = |tag: &str, asset: &str| format!(r#"{{"tag_name":"{tag}","body":"notes","html_url":"u","assets":[{{"name":"{asset}"}}]}}"#);
        let found = parse_release(&body("v0.3.0", ASSET), "0.2.0").expect("newer with asset");
        assert_eq!((found.tag.as_str(), found.version.as_str(), found.notes.as_str()), ("v0.3.0", "0.3.0", "notes"));
        assert_eq!(parse_release(&body("v0.2.0", ASSET), "0.2.0"), None, "same version");
        assert_eq!(parse_release(&body("v0.3.0", "other.dmg"), "0.2.0"), None, "asset missing");
    }

    #[test]
    fn swap_replaces_the_bundle_and_cleans_up() {
        let tmp = tempfile::tempdir().unwrap();
        let bundle = tmp.path().join("apps").join(BUNDLE_NAME);
        let fresh = tmp.path().join("new").join(BUNDLE_NAME);
        std::fs::create_dir_all(bundle.join("Contents")).unwrap();
        std::fs::create_dir_all(fresh.join("Contents")).unwrap();
        std::fs::write(bundle.join("Contents/v"), "old").unwrap();
        std::fs::write(fresh.join("Contents/v"), "new").unwrap();
        swap(&fresh, &bundle).unwrap();
        assert_eq!(std::fs::read_to_string(bundle.join("Contents/v")).unwrap(), "new");
        assert_eq!(std::fs::read_dir(bundle.parent().unwrap()).unwrap().count(), 1, "no staging leftovers");
    }
}
