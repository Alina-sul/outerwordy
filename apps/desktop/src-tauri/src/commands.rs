//! Commands the window calls. Each one is a thin translation to the core; errors become strings.

use chrono::{DateTime, Utc};
use ow_core::sessions::running_claudes;
use ow_core::{derive_stage, sigil, Cell, Config, Envelope, Preview, Project, Session, SessionScanner, Stage, StageInput, Store, SyncReport, NOW_WINDOW_DAYS};
use serde::Serialize;
use tauri::State;

use crate::AppState;

type CmdResult<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectView {
    pub project: Project,
    pub stage: Stage,
    pub progress: f32,
    pub cells: Vec<Cell>,
    pub sessions: Vec<Session>,
    pub live: bool,
    pub last_session_at: Option<DateTime<Utc>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Field {
    pub projects: Vec<ProjectView>,
    pub warnings: Vec<String>,
    pub config: Config,
    pub has_remote: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ApplyResult {
    pub view: ProjectView,
    pub sync: SyncReport,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewItem {
    pub id: String,
    /// `stale-block`: waiting for two weeks or more. `no-next`: in Now without a next step.
    /// `slipped`: left Now in the last week without being shelved or blocked.
    pub kind: String,
    pub days: i64,
}

fn config(state: &State<AppState>) -> Config {
    state.config.lock().map(|c| c.clone()).unwrap_or_default()
}

fn store(state: &State<AppState>) -> Store {
    Store::open(config(state).data_dir)
}

fn view(p: Project, scanner: &SessionScanner, running: &[ow_core::sessions::RunningClaude]) -> ProjectView {
    let sessions: Vec<Session> = p
        .local_path
        .as_deref()
        .map(|lp| scanner.sessions_for(lp, running))
        .unwrap_or_default();
    let last_session_at = sessions.first().map(|s| s.last_at);
    let live = sessions.iter().any(|s| s.running);
    let stage = derive_stage(&p, StageInput { last_session_at, now: None });
    ProjectView {
        progress: p.progress(),
        cells: sigil(&p.id, p.domain),
        sessions: sessions.into_iter().take(6).collect(),
        live,
        last_session_at,
        stage,
        project: p,
    }
}

#[tauri::command]
fn load_field(state: State<AppState>) -> CmdResult<Field> {
    let cfg = config(&state);
    let store = Store::open(&cfg.data_dir);
    store.init().map_err(err)?;
    let (projects, warnings) = store.load_all().map_err(err)?;
    let scanner = SessionScanner::default();
    let running = running_claudes();
    let projects = projects
        .into_iter()
        .filter(|p| !p.archived)
        .map(|p| view(p, &scanner, &running))
        .collect();
    Ok(Field { projects, warnings, has_remote: store.has_remote(), config: cfg })
}

#[tauri::command]
fn preview(state: State<AppState>, text: String) -> CmdResult<Preview> {
    let cfg = config(&state);
    let env = Envelope::parse(&text).map_err(err)?;
    let existing = store(&state).load(&env.id().map_err(err)?).map_err(err)?;
    ow_core::preview_envelope(existing.as_ref(), &env, &cfg.user, "app").map_err(err)
}

/// Applies an envelope and syncs. The window builds envelopes for its own edits too (pin,
/// ship, waiting on, next), so there is exactly one write path.
#[tauri::command]
fn apply(state: State<AppState>, text: String, via: Option<String>) -> CmdResult<ApplyResult> {
    let cfg = config(&state);
    let store = store(&state);
    let env = Envelope::parse(&text).map_err(err)?;
    let id = env.id().map_err(err)?;
    let existing = store.load(&id).map_err(err)?;
    let pv = ow_core::preview_envelope(existing.as_ref(), &env, &cfg.user, via.as_deref().unwrap_or("app")).map_err(err)?;
    store.save(&pv.project).map_err(err)?;
    let fields = pv.changes.iter().map(|c| c.field.as_str()).collect::<Vec<_>>().join(", ");
    let sync = store.sync(&format!("{id}: {}", if fields.is_empty() { "touched".into() } else { fields }));
    let scanner = SessionScanner::default();
    Ok(ApplyResult { view: view(pv.project, &scanner, &running_claudes()), sync })
}

#[tauri::command]
fn sync(state: State<AppState>) -> CmdResult<SyncReport> {
    Ok(store(&state).sync("outerwordy: sync"))
}

#[tauri::command]
fn continue_in_terminal(state: State<AppState>, id: String, session: Option<String>) -> CmdResult<()> {
    let cfg = config(&state);
    let p = store(&state).load(&id).map_err(err)?.ok_or_else(|| format!("no project {id}"))?;
    let dir = p.local_path.ok_or("this project has no local path yet")?;
    let dir = match (dir.strip_prefix("~/"), dirs::home_dir()) {
        (Some(rest), Some(home)) => home.join(rest).to_string_lossy().into_owned(),
        _ => dir,
    };
    ow_core::terminal::open(cfg.terminal, &dir, &ow_core::terminal::claude_command(session.as_deref())).map_err(err)
}

#[tauri::command]
fn save_config(state: State<AppState>, config: Config) -> CmdResult<Config> {
    config.save().map_err(err)?;
    *state.config.lock().map_err(err)? = config.clone();
    Ok(config)
}

#[tauri::command]
fn review(state: State<AppState>) -> CmdResult<Vec<ReviewItem>> {
    let (projects, _) = store(&state).load_all().map_err(err)?;
    let scanner = SessionScanner::default();
    let now = Utc::now();
    let mut items = Vec::new();
    for p in projects.into_iter().filter(|p| !p.archived) {
        let last_session_at = p.local_path.as_deref().and_then(|lp| scanner.last_activity(lp));
        let stage = derive_stage(&p, StageInput { last_session_at, now: None });
        match stage {
            Stage::Blocked => {
                let since = p.waiting_since.or(p.touched.as_ref().map(|t| t.at)).unwrap_or(now);
                let days = (now - since).num_days();
                if days >= 14 {
                    items.push(ReviewItem { id: p.id.clone(), kind: "stale-block".into(), days });
                }
            }
            Stage::Now if p.next.is_none() => items.push(ReviewItem { id: p.id.clone(), kind: "no-next".into(), days: 0 }),
            Stage::Ideas => {
                let last = [p.worked_at, last_session_at].into_iter().flatten().max();
                if let Some(last) = last {
                    let days = (now - last).num_days();
                    if days > NOW_WINDOW_DAYS && days <= NOW_WINDOW_DAYS + 7 {
                        items.push(ReviewItem { id: p.id.clone(), kind: "slipped".into(), days });
                    }
                }
            }
            _ => {}
        }
    }
    Ok(items)
}

pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![load_field, preview, apply, sync, continue_in_terminal, save_config, review]
}
