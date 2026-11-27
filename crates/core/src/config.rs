//! Per-machine settings: where the data repo is, who you are, language, terminal, theme.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::terminal::Terminal;
use crate::Result;

/// The app is English only since 0.6 (decided 2026-11-25); a config saved in Hebrew loads as English.
const ENGLISH: &str = "en";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub data_dir: PathBuf,
    /// GitHub login; used as owner/collaborator and as `touched.by`.
    pub user: String,
    pub lang: String,
    pub terminal: Terminal,
    pub theme: String,
    /// UI zoom. The window applies it in fixed steps: 1, 1.15, 1.3 and 1.8.
    pub text_scale: f32,
    /// 0–100: how far secondary text sits from the background. Higher is brighter.
    pub contrast: u8,
    /// Folders scanned for git repos that are not projects yet.
    pub scan_roots: Vec<PathBuf>,
    /// Repo paths the user said to leave alone.
    pub excluded_paths: Vec<String>,
    /// GitHub `owner/name` whose releases this copy updates from.
    pub update_repo: String,
    /// What the person said no to for good, so it is never offered again: a Coach finding's id,
    /// `assess:<project>` for an analysis, `session:<id>` for a deleted session.
    pub dismissed: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        Config {
            data_dir: home.join("outerwordy-data"),
            user: std::env::var("USER").unwrap_or_else(|_| "me".into()),
            lang: ENGLISH.into(),
            terminal: Terminal::default(),
            theme: "auto".into(),
            text_scale: 1.0,
            contrast: 60,
            // The home folder works on anyone's Mac; `discover` knows which parts of it to leave alone.
            scan_roots: vec![home],
            excluded_paths: vec![],
            update_repo: crate::update::DEFAULT_REPO.into(),
            dismissed: vec![],
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("outerwordy")
            .join("config.json")
    }

    /// The folders to look for repos in: the configured ones that exist on this Mac, or the home
    /// folder when none does (a config written for another machine, or before a folder moved).
    pub fn roots_to_scan(&self) -> Vec<PathBuf> {
        let existing: Vec<PathBuf> = self.scan_roots.iter().filter(|root| root.is_dir()).cloned().collect();
        if existing.is_empty() {
            dirs::home_dir().into_iter().collect()
        } else {
            existing
        }
    }

    /// Loads the saved config, or the defaults when none exists yet.
    pub fn load() -> Result<Config> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Config::default());
        }
        let mut config: Config = serde_json::from_str(&fs::read_to_string(path)?)?;
        config.lang = ENGLISH.into();
        Ok(config)
    }

    /// This config with the named fields replaced. Fields the patch leaves out keep their value,
    /// and a value of the wrong shape is refused instead of saved.
    pub fn patched(&self, patch: &serde_json::Map<String, serde_json::Value>) -> Result<Config> {
        let mut whole = serde_json::to_value(self)?;
        if let Some(fields) = whole.as_object_mut() {
            fields.extend(patch.clone());
        }
        Ok(serde_json::from_value(whole)?)
    }

    /// Changes only the named fields of the config on disk and returns the result. Every writer
    /// goes through the file as it is now, so a window holding an older copy cannot undo a
    /// setting it never touched.
    pub fn update(patch: &serde_json::Map<String, serde_json::Value>) -> Result<Config> {
        let config = Self::load()?.patched(patch)?;
        config.save()?;
        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_changes_only_the_fields_it_names() {
        let before = Config { dismissed: vec!["assess:x".into()], text_scale: 1.6, ..Config::default() };
        let patch = serde_json::json!({ "textScale": 1.2 });
        let after = before.patched(patch.as_object().unwrap()).unwrap();
        assert!(after.dismissed == ["assess:x"] && (after.text_scale - 1.2).abs() < 1e-6);
        let wrong = serde_json::json!({ "textScale": "big" });
        assert!(before.patched(wrong.as_object().unwrap()).is_err());
    }
}
