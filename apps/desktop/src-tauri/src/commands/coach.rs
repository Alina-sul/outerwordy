//! The Coach's scan, for the window: what on this Mac is worth setting up in Claude.

use ow_core::coach::{self, App, Finding};
use ow_core::repo;
use tauri::State;

use super::{config, err, my_login, store, CmdResult};
use crate::AppState;

/// Claude Code's own prompt history and the person's global rules, under `~/.claude`.
const HISTORY: &str = "history.jsonl";
const GLOBAL_RULES: &str = "CLAUDE.md";

/// Looks at the person's projects and prompt history and returns what the Coach would suggest.
/// Reads only; a suggestion is carried out by a Claude session the person starts with a button.
#[tauri::command(async)]
pub fn coach_scan(state: State<AppState>) -> CmdResult<Vec<Finding>> {
    let login = my_login(&config(&state));
    let (projects, _) = store(&state).load_all().map_err(err)?;
    let apps: Vec<App> = projects
        .into_iter()
        .filter(|p| !p.archived && p.involves(&login))
        .filter_map(|p| p.local_path.as_deref().map(|dir| App { id: p.id.clone(), dir: repo::expand_home(dir) }))
        .collect();
    let claude = dirs::home_dir().ok_or("no home folder")?.join(".claude");
    Ok(coach::scan(&coach::text_of(&claude.join(HISTORY)), &coach::text_of(&claude.join(GLOBAL_RULES)), &apps))
}
