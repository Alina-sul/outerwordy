//! Headless Claude runs for the window. Tell Claude: one question or idea in, one answer or
//! proposed change out. Digest: a session's latest message, retold short. Last answer: that
//! message word for word, for the clipboard.

use std::path::Path;

use ow_core::ask::{self, AskMode};
use ow_core::digest::{self, DigestKind};
use ow_core::{repo, session_state, write, Envelope, Preview, Store};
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

/// Retells the latest message of the Claude session in terminal `id`, short and in the app's
/// language. Reads the session's transcript; the session itself is not touched.
#[tauri::command(async)]
pub fn digest(state: State<AppState>, id: String, kind: DigestKind) -> CmdResult<String> {
    let transcript = session_state::load(&session_state::dir(), &id).and_then(|s| s.transcript).ok_or("this session has not said anything yet")?;
    digest::run(Path::new(&transcript), kind, &config(&state).lang).map_err(err)
}

/// The latest answer of the Claude session in terminal `id`, word for word, for ⌘A to copy.
/// None when the session has not answered yet.
#[tauri::command(async)]
pub fn last_answer(id: String) -> Option<String> {
    let transcript = session_state::load(&session_state::dir(), &id)?.transcript?;
    session_state::transcript_tail(Path::new(&transcript)).as_deref().and_then(digest::last_answer)
}

/// Runs Claude once in the project's folder. Nothing is written: a proposal comes back as an
/// envelope with its preview, and only `apply` changes anything.
#[tauri::command(async)]
pub fn ask(state: State<AppState>, project: String, mode: AskMode, text: String) -> CmdResult<AskReply> {
    let cfg = config(&state);
    let store = Store::open(&cfg.data_dir);
    let p = store.load(&project).map_err(err)?.ok_or_else(|| format!("no project {project}"))?;
    // A project without code still has a folder: its own in the data repo, where its notes live.
    let dir = p.local_path.as_deref().map(repo::expand_home).filter(|d| d.is_dir()).unwrap_or_else(|| store.root().join("projects").join(&project));
    let prompt = ask::build_prompt(&p, &store.load_moves(&project), &store.load_notes(&project), mode, &text, &cfg.lang);
    let answer = ask::run(&dir, &prompt, mode).map_err(err)?;
    let (preview, preview_error) = match answer.envelope.as_deref().map(|e| Envelope::parse(e).and_then(|env| write::plan_write(&store, &env, &my_login(&cfg), "claude"))) {
        Some(Ok(outcome)) => (Some(outcome.preview), None),
        Some(Err(e)) => (None, Some(e.to_string())),
        None => (None, None),
    };
    Ok(AskReply { text: answer.text, session_id: answer.session_id, envelope: answer.envelope, preview, preview_error })
}
