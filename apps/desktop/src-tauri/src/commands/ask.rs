//! Tell Claude from the window: one question or idea in, one answer or proposed change out.

use ow_core::ask::{self, AskMode};
use ow_core::{repo, write, Envelope, Preview, Store};
use serde::Serialize;
use tauri::State;

use super::{config, err, my_login, CmdResult};
use crate::AppState;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AskReply {
    pub text: String,
    /// Resume this in a terminal to keep talking.
    pub session_id: Option<String>,
    /// The proposed change, to hand to `apply` unchanged when the person accepts it.
    pub envelope: Option<String>,
    /// What applying it would do. Missing when there is no proposal or it does not parse.
    pub preview: Option<Preview>,
    /// Why a proposal could not be previewed, so the card can say so instead of offering Apply.
    pub preview_error: Option<String>,
}

/// Runs Claude once in the project's folder. Nothing is written: a proposal comes back as an
/// envelope with its preview, and only `apply` changes anything.
#[tauri::command(async)]
pub fn ask(state: State<AppState>, project: String, mode: AskMode, text: String) -> CmdResult<AskReply> {
    let cfg = config(&state);
    let store = Store::open(&cfg.data_dir);
    let p = store.load(&project).map_err(err)?.ok_or_else(|| format!("no project {project}"))?;
    let dir = p.local_path.as_deref().ok_or("this project has no local folder yet; add one in its details")?;
    let prompt = ask::build_prompt(&p, &store.load_moves(&project), &store.load_notes(&project), mode, &text, &cfg.lang);
    let answer = ask::run(&repo::expand_home(dir), &prompt).map_err(err)?;
    let (preview, preview_error) = match answer.envelope.as_deref().map(|e| Envelope::parse(e).and_then(|env| write::plan_write(&store, &env, &my_login(&cfg), "claude"))) {
        Some(Ok(outcome)) => (Some(outcome.preview), None),
        Some(Err(e)) => (None, Some(e.to_string())),
        None => (None, None),
    };
    Ok(AskReply { text: answer.text, session_id: answer.session_id, envelope: answer.envelope, preview, preview_error })
}
