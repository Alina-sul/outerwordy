//! The data repo on disk: `projects/<id>/project.json`, plus git sync through the `git` CLI.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

use crate::model::Project;
use crate::{Error, Result};

#[derive(Debug, Clone)]
pub struct Store {
    root: PathBuf,
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct SyncReport {
    pub pulled: bool,
    pub committed: Option<String>,
    pub pushed: bool,
    pub warnings: Vec<String>,
}

impl Store {
    pub fn open(root: impl Into<PathBuf>) -> Store {
        Store { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Creates the folder layout and a git repo if missing. Safe to call repeatedly.
    pub fn init(&self) -> Result<()> {
        fs::create_dir_all(self.root.join("projects"))?;
        if !self.root.join(".git").exists() {
            self.git(&["init", "-q", "-b", "main"])?;
        }
        let readme = self.root.join("README.md");
        if !readme.exists() {
            fs::write(readme, "# outerwordy data\n\nOne folder per project: `projects/<id>/project.json`. Edited by the Outerwordy app and the `ow` CLI.\n")?;
        }
        Ok(())
    }

    fn file(&self, id: &str) -> PathBuf {
        self.root.join("projects").join(id).join("project.json")
    }

    pub fn load(&self, id: &str) -> Result<Option<Project>> {
        let path = self.file(id);
        if !path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(path)?;
        Ok(Some(serde_json::from_str(&text)?))
    }

    /// Every project on disk, including archived ones, sorted by id. Unreadable files are skipped
    /// and reported so one bad paste never hides the rest.
    pub fn load_all(&self) -> Result<(Vec<Project>, Vec<String>)> {
        let dir = self.root.join("projects");
        let mut out = Vec::new();
        let mut warnings = Vec::new();
        if !dir.exists() {
            return Ok((out, warnings));
        }
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path().join("project.json");
            if !path.is_file() {
                continue;
            }
            match fs::read_to_string(&path).map_err(Error::from).and_then(|t| Ok(serde_json::from_str::<Project>(&t)?)) {
                Ok(p) => out.push(p),
                Err(e) => warnings.push(format!("{}: {e}", path.display())),
            }
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok((out, warnings))
    }

    pub fn save(&self, p: &Project) -> Result<()> {
        let path = self.file(&p.id);
        fs::create_dir_all(path.parent().unwrap())?;
        let mut text = serde_json::to_string_pretty(p)?;
        text.push('\n');
        fs::write(path, text)?;
        Ok(())
    }

    fn git(&self, args: &[&str]) -> Result<String> {
        let out = Command::new("git").arg("-C").arg(&self.root).args(args).output()?;
        if !out.status.success() {
            return Err(Error::Git(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim())));
        }
        Ok(String::from_utf8_lossy(&out.stdout).trim().to_owned())
    }

    pub fn has_remote(&self) -> bool {
        self.git(&["remote"]).map(|r| !r.is_empty()).unwrap_or(false)
    }

    pub fn is_dirty(&self) -> bool {
        self.git(&["status", "--porcelain"]).map(|s| !s.is_empty()).unwrap_or(false)
    }

    /// Pull, commit whatever changed under `message`, push. Each step that fails becomes a
    /// warning rather than an error, so the local write always survives a flaky network.
    pub fn sync(&self, message: &str) -> SyncReport {
        let mut r = SyncReport::default();
        let remote = self.has_remote();
        if remote {
            match self.git(&["pull", "--rebase", "--autostash", "-q"]) {
                Ok(_) => r.pulled = true,
                Err(e) => r.warnings.push(e.to_string()),
            }
        }
        if self.is_dirty() {
            let res = self.git(&["add", "-A"]).and_then(|_| self.git(&["commit", "-q", "-m", message]));
            match res {
                Ok(_) => r.committed = Some(message.to_owned()),
                Err(e) => r.warnings.push(e.to_string()),
            }
        }
        if remote {
            match self.git(&["push", "-q"]) {
                Ok(_) => r.pushed = true,
                Err(e) => r.warnings.push(e.to_string()),
            }
        }
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Domain;

    #[test]
    fn roundtrip_and_sync_without_remote() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path());
        store.init().unwrap();
        let p: Project = serde_json::from_value(serde_json::json!({
            "id": "demo", "title": "Demo", "domain": "software", "owner": "alina", "extraField": 1
        })).unwrap();
        assert_eq!(p.domain, Domain::Software);
        store.save(&p).unwrap();
        let (all, warnings) = store.load_all().unwrap();
        assert_eq!(all.len(), 1);
        assert!(warnings.is_empty());
        assert_eq!(all[0].extra.get("extraField"), Some(&serde_json::json!(1)), "unknown fields survive");
        let report = store.sync("demo: created");
        assert_eq!(report.committed.as_deref(), Some("demo: created"));
        assert!(!report.pushed);
        assert!(!store.is_dirty());
    }
}
