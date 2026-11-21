//! A move: one small piece of work in a project, stored as `projects/<id>/moves/<moveId>.json`.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MoveState {
    #[default]
    Todo,
    Doing,
    /// Started and left unfinished: "come back to".
    Back,
    Done,
}

/// How big a move is. Set when the move is written, so its reward never changes afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
pub enum Size {
    #[default]
    S,
    M,
    L,
}

impl Size {
    pub fn xp(self) -> u32 {
        match self {
            Size::S => 10,
            Size::M => 25,
            Size::L => 50,
        }
    }
}

/// Who does the work, which decides what Start does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MoveKind {
    /// Handed to a Claude session.
    #[default]
    Claude,
    /// Done by a person away from the terminal: watch, solder, try, decide.
    Own,
    /// A session is waiting for a yes or an answer.
    Answer,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Move {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub state: MoveState,
    #[serde(default)]
    pub size: Size,
    #[serde(default)]
    pub kind: MoveKind,
    /// Position in the project's list; lower comes first.
    #[serde(default)]
    pub order: f64,
    /// Who is on it while it is doing or waiting to be come back to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    pub created_at: DateTime<Utc>,
    pub created_by: String,
    /// Decides which side wins when two people changed the same move between syncs.
    pub updated_at: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub done_by: Option<String>,
    /// Removed from every list. The file stays, so a removal never fights an edit in git.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dropped: bool,
    /// Fields this version does not know, kept verbatim.
    #[serde(flatten)]
    pub extra: serde_json::Map<String, serde_json::Value>,
}

impl Move {
    /// Still to be worked on.
    pub fn open(&self) -> bool {
        !self.dropped && self.state != MoveState::Done
    }

    /// A fresh id: time based, so ids sort roughly by creation; `n` separates moves made together.
    pub fn new_id(now: DateTime<Utc>, n: usize) -> String {
        format!("m{}{}", base36(now.timestamp_millis().max(0) as u64), base36(n as u64))
    }

    /// Moves a state forward or back, stamping the facts that follow from it.
    pub fn transition(&mut self, to: MoveState, actor: &str, now: DateTime<Utc>) {
        match to {
            MoveState::Todo => {
                self.by = None;
                self.done_at = None;
                self.done_by = None;
            }
            MoveState::Doing => {
                self.started_at.get_or_insert(now);
                self.by = Some(actor.to_owned());
                self.done_at = None;
                self.done_by = None;
            }
            MoveState::Back => {
                self.by.get_or_insert_with(|| actor.to_owned());
            }
            MoveState::Done => {
                self.done_at = Some(now);
                self.done_by = Some(self.by.clone().unwrap_or_else(|| actor.to_owned()));
            }
        }
        self.state = to;
    }
}

fn base36(mut n: u64) -> String {
    const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut out = Vec::new();
    loop {
        out.push(DIGITS[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Move {
        serde_json::from_value(serde_json::json!({
            "id": "m1", "text": "Flash the build", "createdAt": "2026-11-21T10:00:00Z",
            "createdBy": "alina", "updatedAt": "2026-11-21T10:00:00Z", "future": 1
        }))
        .unwrap()
    }

    #[test]
    fn defaults_and_unknown_fields_survive_a_roundtrip() {
        let m = sample();
        assert_eq!((m.state, m.size, m.kind), (MoveState::Todo, Size::S, MoveKind::Claude));
        let back: Move = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(back.extra.get("future"), Some(&serde_json::json!(1)));
        assert!(!serde_json::to_string(&m).unwrap().contains("dropped"), "false flags stay out of the file");
    }

    #[test]
    fn transitions_stamp_who_and_when() {
        let now = Utc::now();
        let mut m = sample();
        m.transition(MoveState::Doing, "dor", now);
        assert_eq!((m.by.as_deref(), m.started_at), (Some("dor"), Some(now)));
        m.transition(MoveState::Back, "alina", now);
        assert_eq!(m.by.as_deref(), Some("dor"), "coming back keeps who started it");
        m.transition(MoveState::Done, "alina", now);
        assert_eq!((m.done_by.as_deref(), m.open()), (Some("dor"), false));
        m.transition(MoveState::Todo, "alina", now);
        assert_eq!((m.by, m.done_at, m.done_by), (None, None, None));
    }

    #[test]
    fn ids_made_together_differ() {
        let now = Utc::now();
        assert_ne!(Move::new_id(now, 0), Move::new_id(now, 1));
        assert!(Move::new_id(now, 0).starts_with('m'));
    }
}
