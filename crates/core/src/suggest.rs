//! Today's suggestion: which projects pull hardest right now, each with the one reason the card
//! shows, and the run built from the ones picked. Plain rules, no model call, so it costs nothing
//! and gives the same answer twice.

use serde::Serialize;

use crate::model::{Move, MoveRef, MoveState};
use crate::stage::Stage;

/// Why a project is suggested. The window turns it into a sentence; `n` carries its number.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Reason {
    /// A Claude session is stopped on a question.
    SessionWaiting,
    /// `n` open moves left and most of the plan is done.
    CloseToDone,
    /// A session is running now.
    InMotion,
    /// `n` pull requests are open.
    PrWaiting,
    /// Nothing happened for `n` days.
    WentQuiet,
    /// `n` open moves, nothing more urgent.
    HasMoves,
    /// No moves yet.
    NothingPlanned,
}

/// What the ranking looks at for one project. Gathered by the caller from sessions, repo and moves.
#[derive(Debug, Clone)]
pub struct Signals {
    pub id: String,
    pub stage: Stage,
    pub open_moves: usize,
    pub progress: f32,
    pub live: bool,
    pub session_waiting: bool,
    pub open_prs: u32,
    pub quiet_days: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Suggestion {
    pub id: String,
    pub reason: Reason,
    pub n: i64,
    /// Pre-picked for the day. At most `PICKED`, so doing nothing is still a small plan.
    pub picked: bool,
}

const PICKED: usize = 3;
const CLOSE_MOVES: usize = 2;
const CLOSE_PROGRESS: f32 = 0.6;
const QUIET_FROM: i64 = 8;
const QUIET_TO: i64 = 30;

fn rate(s: &Signals) -> (i32, Reason, i64) {
    let open = s.open_moves as i64;
    if s.session_waiting {
        (100, Reason::SessionWaiting, 0)
    } else if (1..=CLOSE_MOVES).contains(&s.open_moves) && s.progress >= CLOSE_PROGRESS {
        (80, Reason::CloseToDone, open)
    } else if s.live {
        (70, Reason::InMotion, 0)
    } else if s.open_prs > 0 {
        (50, Reason::PrWaiting, s.open_prs as i64)
    } else if let Some(days) = s.quiet_days.filter(|d| (QUIET_FROM..=QUIET_TO).contains(d)) {
        (30, Reason::WentQuiet, days)
    } else if s.open_moves > 0 {
        (20, Reason::HasMoves, open)
    } else {
        (5, Reason::NothingPlanned, 0)
    }
}

/// Projects worth a day, strongest first. Blocked and shelved ones are left out: nothing to do there.
pub fn suggest(signals: &[Signals]) -> Vec<Suggestion> {
    let mut rated: Vec<(i32, &Signals, Reason, i64)> = signals
        .iter()
        .filter(|s| matches!(s.stage, Stage::Now | Stage::Ideas))
        .map(|s| {
            let (score, reason, n) = rate(s);
            (score, s, reason, n)
        })
        .collect();
    rated.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.id.cmp(&b.1.id)));
    rated
        .into_iter()
        .enumerate()
        .map(|(i, (score, s, reason, n))| Suggestion { id: s.id.clone(), reason, n, picked: i < PICKED && score > 5 })
        .collect()
}

/// A move `login` could do next: open, and not in someone else's hands.
fn available(m: &Move, login: &str) -> bool {
    m.open() && (m.by.is_none() || m.by.as_deref() == Some(login))
}

/// What comes first inside one project: what is already started, then what was left, then the list.
fn rank(m: &Move) -> u8 {
    match m.state {
        MoveState::Doing => 0,
        MoveState::Back => 1,
        _ => 2,
    }
}

/// Builds a run of at most `cap` moves, taking one move per picked project in turn so the day
/// touches each of them before going deeper into any.
pub fn build_run(picked: &[(String, Vec<Move>)], login: &str, cap: usize) -> Vec<MoveRef> {
    let queues: Vec<(&String, Vec<&Move>)> = picked
        .iter()
        .map(|(id, moves)| {
            let mut open: Vec<&Move> = moves.iter().filter(|m| available(m, login)).collect();
            open.sort_by(|a, b| rank(a).cmp(&rank(b)).then(a.order.total_cmp(&b.order)));
            (id, open)
        })
        .collect();
    let deepest = queues.iter().map(|(_, q)| q.len()).max().unwrap_or(0);
    let mut run = Vec::new();
    for round in 0..deepest {
        for (id, queue) in &queues {
            if let Some(m) = queue.get(round) {
                if run.len() < cap {
                    run.push(MoveRef { project: (*id).clone(), id: m.id.clone() });
                }
            }
        }
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sig(id: &str) -> Signals {
        Signals { id: id.into(), stage: Stage::Now, open_moves: 0, progress: 0.0, live: false, session_waiting: false, open_prs: 0, quiet_days: None }
    }

    fn mv(id: &str, order: f64, state: &str, by: Option<&str>) -> Move {
        serde_json::from_value(json!({
            "id": id, "text": id, "order": order, "state": state, "by": by,
            "createdAt": "2026-11-21T09:00:00Z", "createdBy": "alina", "updatedAt": "2026-11-21T09:00:00Z"
        }))
        .unwrap()
    }

    #[test]
    fn ranks_by_pull_and_picks_three() {
        let signals = vec![
            Signals { open_moves: 4, ..sig("plain") },
            Signals { session_waiting: true, ..sig("waiting") },
            Signals { open_moves: 2, progress: 0.8, ..sig("close") },
            Signals { quiet_days: Some(9), stage: Stage::Ideas, ..sig("quiet") },
            Signals { stage: Stage::Blocked, session_waiting: true, ..sig("blocked") },
            sig("empty"),
        ];
        let out = suggest(&signals);
        assert_eq!(out.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(), ["waiting", "close", "quiet", "plain", "empty"]);
        assert_eq!(out.iter().filter(|s| s.picked).count(), 3);
        assert_eq!((out[1].reason, out[1].n), (Reason::CloseToDone, 2));
        assert_eq!((out[2].reason, out[2].n), (Reason::WentQuiet, 9));
        assert!(!out[4].picked, "a project with nothing planned is offered, never pre-picked");
    }

    #[test]
    fn a_run_takes_turns_between_projects_and_stops_at_the_cap() {
        let picked = vec![
            ("a".to_owned(), vec![mv("a2", 2.0, "todo", None), mv("a1", 1.0, "todo", None), mv("a3", 3.0, "todo", None)]),
            ("b".to_owned(), vec![mv("b1", 1.0, "todo", None)]),
        ];
        let run = build_run(&picked, "alina", 3);
        assert_eq!(run.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["a1", "b1", "a2"]);
    }

    #[test]
    fn started_moves_lead_and_other_peoples_moves_are_left_out() {
        let picked = vec![("a".to_owned(), vec![mv("list", 1.0, "todo", None), mv("dors", 2.0, "doing", Some("dor")), mv("left", 3.0, "back", Some("alina")), mv("done", 0.0, "done", None)])];
        let run = build_run(&picked, "alina", 7);
        assert_eq!(run.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["left", "list"]);
    }
}
