//! Finds git repos under the scan roots that are not projects yet, so the field can offer them.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::model::Project;
use crate::repo::{contract_home, inspect, RepoInfo};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    /// `~/…` form, the same shape `localPath` uses.
    pub path: String,
    pub name: String,
    pub info: RepoInfo,
}

const SKIP: [&str; 6] = ["node_modules", "target", ".claude", "dist", "build", "vendor"];
/// Directly under the home folder: places macOS asks permission for, and places code never is.
/// Skipping them keeps a first scan from raising a row of permission dialogs.
const HOME_SKIP: [&str; 9] = ["Library", "Applications", "Desktop", "Documents", "Downloads", "Movies", "Music", "Pictures", "Public"];

fn walk(dir: &Path, depth: u8, also_skip: &[&str], out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') || SKIP.contains(&name.as_str()) || also_skip.contains(&name.as_str()) {
            continue;
        }
        if p.join(".git").exists() {
            out.push(p);
        } else if depth > 0 {
            walk(&p, depth - 1, &[], out);
        }
    }
}

/// Repos under `roots` whose path is neither a project's `localPath` nor excluded.
pub fn scan(roots: &[PathBuf], known: &[String], excluded: &[String]) -> Vec<Candidate> {
    let mut found = Vec::new();
    let home = dirs::home_dir();
    for root in roots {
        let at_home = home.as_deref() == Some(root.as_path());
        walk(root, 3, if at_home { &HOME_SKIP } else { &[] }, &mut found);
    }
    let norm = |s: &str| contract_home(&crate::repo::expand_home(s)).trim_end_matches('/').to_owned();
    let known: Vec<String> = known.iter().map(|k| norm(k)).collect();
    let excluded: Vec<String> = excluded.iter().map(|k| norm(k)).collect();
    let mut out: Vec<Candidate> = found
        .into_iter()
        .filter_map(|p| {
            let path = contract_home(&p);
            if known.contains(&path) || excluded.contains(&path) {
                return None;
            }
            let info = inspect(&path)?;
            Some(Candidate { name: p.file_name()?.to_string_lossy().into_owned(), path, info })
        })
        .collect();
    out.sort_by(|a, b| b.info.last_commit_at.cmp(&a.info.last_commit_at));
    out
}

/// The found repo that is a project's folder on this machine: the one whose GitHub remote is
/// the project's `repo`, else the one whose folder is named like the project.
pub fn folder_for<'a>(project: &Project, candidates: &'a [Candidate]) -> Option<&'a Candidate> {
    let same_repo = |c: &&Candidate| matches!((&c.info.slug, &project.repo), (Some(a), Some(b)) if a.eq_ignore_ascii_case(b));
    candidates.iter().find(same_repo).or_else(|| candidates.iter().find(|c| slugify(&c.name) == project.id))
}

/// A project id from a folder name: lowercase, dashes, nothing else.
pub fn slugify(name: &str) -> String {
    let mut s: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    s.trim_matches('-').to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slugs() {
        assert_eq!(slugify("DelugeFirmware-Dorcula"), "delugefirmware-dorcula");
        assert_eq!(slugify("My  Synth (v2)"), "my-synth-v2");
    }

    #[test]
    fn finds_repos_and_respects_exclusions() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["a", "b", "nested/c"] {
            let p = dir.path().join(name);
            fs::create_dir_all(&p).unwrap();
            std::process::Command::new("git").args(["-C", &p.display().to_string(), "init", "-q"]).status().unwrap();
        }
        let excluded = vec![dir.path().join("b").display().to_string()];
        let known = vec![dir.path().join("nested/c").display().to_string()];
        let found = scan(&[dir.path().to_path_buf()], &known, &excluded);
        let names: Vec<_> = found.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["a"]);
        let project = |id: &str| serde_json::from_value::<Project>(serde_json::json!({"id":id,"title":id,"domain":"software","owner":"alina"})).unwrap();
        assert_eq!(folder_for(&project("a"), &found).map(|c| c.name.as_str()), Some("a"), "matched by folder name");
        assert!(folder_for(&project("zzz"), &found).is_none());
    }
}
