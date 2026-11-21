//! The one write path, end to end: an envelope becomes a project record plus the move and note
//! files it touches. `plan_write` computes everything without touching the disk (the preview);
//! `commit` writes what it computed.

use chrono::Utc;
use serde_json::Value;

use crate::model::{Move, MoveState, Note};
use crate::patch::{merge_moves, merge_notes, preview_envelope, Envelope, Preview};
use crate::store::Store;
use crate::Result;

/// What an envelope would change: the merged record, and the moves and notes to write.
#[derive(Debug, Clone)]
pub struct Outcome {
    pub preview: Preview,
    pub moves: Vec<Move>,
    pub notes: Vec<Note>,
}

/// Starting or finishing a move is work on the project, which is what keeps it in Now. A move
/// that arrives already done is history being written down, and moves no project into Now.
fn is_work(before: &[Move], after: &[Move]) -> bool {
    after.iter().any(|m| {
        let was = before.iter().find(|b| b.id == m.id).map(|b| b.state);
        let history = was.is_none() && m.state == MoveState::Done;
        matches!(m.state, MoveState::Doing | MoveState::Done) && was != Some(m.state) && !history
    })
}

pub fn plan_write(store: &Store, env: &Envelope, actor: &str, via: &str) -> Result<Outcome> {
    let id = env.id()?;
    let existing = store.load(&id)?;
    let now = Utc::now();
    let current_moves = store.load_moves(&id);
    let (moves, move_changes) = match env.project.get("moves") {
        Some(patch) => merge_moves(&current_moves, patch, actor, now)?,
        None => Default::default(),
    };
    let (notes, note_changes) = match env.project.get("notes") {
        Some(patch) => merge_notes(&store.load_notes(&id), patch, actor, now)?,
        None => Default::default(),
    };
    let mut env = env.clone();
    if is_work(&current_moves, &moves) {
        if let Some(obj) = env.project.as_object_mut() {
            obj.entry("workedAt").or_insert(Value::String(now.to_rfc3339()));
        }
    }
    let mut preview = preview_envelope(existing.as_ref(), &env, actor, via)?;
    preview.changes.extend(move_changes);
    preview.changes.extend(note_changes);
    Ok(Outcome { preview, moves, notes })
}

pub fn commit(store: &Store, outcome: &Outcome) -> Result<()> {
    let id = &outcome.preview.id;
    store.save(&outcome.preview.project)?;
    for m in &outcome.moves {
        store.save_move(id, m)?;
    }
    for n in &outcome.notes {
        store.save_note(id, n)?;
    }
    Ok(())
}

/// A one-line commit message naming what changed.
pub fn describe(outcome: &Outcome) -> String {
    let mut fields: Vec<&str> = outcome.preview.changes.iter().map(|c| c.field.as_str()).collect();
    fields.dedup();
    format!("{}: {}", outcome.preview.id, if fields.is_empty() { "touched".to_owned() } else { fields.join(", ") })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(json: &str) -> Envelope {
        Envelope::parse(json).unwrap()
    }

    #[test]
    fn one_envelope_writes_the_record_its_moves_and_notes() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path());
        store.init().unwrap();
        let out = plan_write(&store, &env(r#"{"schema":"outerwordy/v1","op":"upsert","project":{"id":"p","title":"P","domain":"software",
            "moves":[{"id":"a","text":"First"},{"text":"Second","kind":"own"}],"notes":[{"kind":"idea","title":"Later"}]}}"#), "alina", "app").unwrap();
        assert!(store.load("p").unwrap().is_none(), "planning writes nothing");
        commit(&store, &out).unwrap();
        assert_eq!((store.load_moves("p").len(), store.load_notes("p").len()), (2, 1));
        let stored = std::fs::read_to_string(dir.path().join("projects/p/project.json")).unwrap();
        assert!(!stored.contains("moves"), "moves never land inside project.json");
        assert_eq!(describe(&out), "p: domain, id, owner, title, move, note");
    }

    #[test]
    fn starting_a_move_counts_as_work_on_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path());
        store.init().unwrap();
        let seed = plan_write(&store, &env(r#"{"schema":"outerwordy/v1","op":"upsert","project":{"id":"p","title":"P","domain":"web","moves":[{"id":"a","text":"First"}]}}"#), "alina", "app").unwrap();
        commit(&store, &seed).unwrap();
        assert!(seed.preview.project.worked_at.is_none(), "adding a move is not work yet");
        let started = plan_write(&store, &env(r#"{"schema":"outerwordy/v1","op":"upsert","project":{"id":"p","moves":[{"id":"a","state":"doing"}]}}"#), "dor", "app").unwrap();
        assert!(started.preview.project.worked_at.is_some());
        assert_eq!(started.moves[0].by.as_deref(), Some("dor"));
        let history = plan_write(&store, &env(r#"{"schema":"outerwordy/v1","op":"upsert","project":{"id":"q","title":"Q","domain":"web","moves":[{"text":"Shipped long ago","state":"done"}]}}"#), "alina", "app").unwrap();
        assert!(history.preview.project.worked_at.is_none(), "writing history down is not work today");
    }
}
