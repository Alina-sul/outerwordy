//! Where each project's folder is on this Mac. The project record is shared through git, and a
//! folder path means nothing on someone else's machine, so paths live beside the data in a
//! file git ignores: `<data>/.local/paths.json`, project id to path.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::Result;

/// The folder inside the data repo that never leaves this machine.
const LOCAL_DIR: &str = ".local";
const IGNORE_LINE: &str = ".local/";

pub type LocalPaths = BTreeMap<String, String>;

pub fn file(data_root: &Path) -> PathBuf {
    data_root.join(LOCAL_DIR).join("paths.json")
}

/// This machine's paths; empty when none were recorded yet or the file is unreadable.
pub fn load(data_root: &Path) -> LocalPaths {
    fs::read_to_string(file(data_root)).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

/// Writes the paths and makes sure git ignores the folder they are in.
pub fn save(data_root: &Path, paths: &LocalPaths) -> Result<()> {
    let path = file(data_root);
    fs::create_dir_all(path.parent().unwrap_or(data_root))?;
    fs::write(path, serde_json::to_string_pretty(paths)?)?;
    let ignore = data_root.join(".gitignore");
    let current = fs::read_to_string(&ignore).unwrap_or_default();
    if !current.lines().any(|line| line.trim() == IGNORE_LINE) {
        let gap = if current.is_empty() || current.ends_with('\n') { "" } else { "\n" };
        fs::write(ignore, format!("{current}{gap}{IGNORE_LINE}\n"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_round_trip_and_stay_out_of_git() {
        let dir = tempfile::tempdir().unwrap();
        assert!(load(dir.path()).is_empty());
        fs::write(dir.path().join(".gitignore"), "*.tmp").unwrap();
        let paths = LocalPaths::from([("dorcula".to_owned(), "~/code/dorcula".to_owned())]);
        save(dir.path(), &paths).unwrap();
        save(dir.path(), &paths).unwrap();
        assert_eq!(load(dir.path()), paths);
        assert_eq!(fs::read_to_string(dir.path().join(".gitignore")).unwrap(), "*.tmp\n.local/\n", "added once, after what was there");
    }
}
