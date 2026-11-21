//! Per-machine settings: where the data repo is, who you are, language, terminal, theme.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::terminal::Terminal;
use crate::Result;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Config {
    pub data_dir: PathBuf,
    /// GitHub login; used as owner/collaborator and as `touched.by`.
    pub user: String,
    pub lang: String,
    pub terminal: Terminal,
    pub theme: String,
    /// UI zoom, 0.8–1.6. Applied as CSS zoom on the window root.
    pub text_scale: f32,
    /// 0–100: how far secondary text sits from the background. Higher is brighter.
    pub contrast: u8,
    /// Folders scanned for git repos that are not projects yet.
    pub scan_roots: Vec<PathBuf>,
    /// Repo paths the user said to leave alone.
    pub excluded_paths: Vec<String>,
    /// GitHub `owner/name` whose releases this copy updates from.
    pub update_repo: String,
}

impl Default for Config {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("/"));
        Config {
            data_dir: home.join("outerwordy-data"),
            user: std::env::var("USER").unwrap_or_else(|_| "me".into()),
            // Hebrew is the default for a new install; an existing config keeps its language.
            lang: "he".into(),
            terminal: Terminal::default(),
            theme: "auto".into(),
            text_scale: 1.0,
            contrast: 60,
            scan_roots: vec![home.join("private-projects")],
            excluded_paths: vec![],
            update_repo: crate::update::DEFAULT_REPO.into(),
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

    /// Loads the saved config, or the defaults when none exists yet.
    pub fn load() -> Result<Config> {
        let path = Self::path();
        if !path.exists() {
            return Ok(Config::default());
        }
        Ok(serde_json::from_str(&fs::read_to_string(path)?)?)
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::path();
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }
}
