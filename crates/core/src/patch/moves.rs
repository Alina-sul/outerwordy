//! `project.moves` in an envelope: each item changes one move (it has a known `id`) or adds one.
//! Fields: `text`, `state` (todo, doing, back, done), `size` (S, M, L), `kind` (claude, own,
//! answer), `by`, `dropped`, and `before: <moveId>` to place it in the list.

use chrono::{DateTime, Utc};
use serde_json::{Map, Value};

use super::Change;
use crate::model::{Move, MoveState};
use crate::{Error, Result};

fn typed<T: serde::de::DeserializeOwned>(obj: &Map<String, Value>, key: &str) -> Result<Option<T>> {
    match obj.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => serde_json::from_value(v.clone()).map(Some).map_err(|e| Error::Invalid(format!("move.{key}: {e}"))),
    }
}

fn summary(m: &Move) -> String {
    let state = serde_json::to_value(m.state).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default();
    if m.dropped {
        format!("{} (removed)", m.text)
    } else {
        format!("{} · {state}", m.text)
    }
}

/// The order value that puts a move just before `target`, or at the end without one.
fn order_for(all: &[Move], target: Option<&str>, skip: &str) -> f64 {
    let mut sorted: Vec<&Move> = all.iter().filter(|m| m.id != skip).collect();
    sorted.sort_by(|a, b| a.order.total_cmp(&b.order));
    let last = sorted.last().map(|m| m.order + 1.0).unwrap_or(1.0);
    let Some(pos) = target.and_then(|t| sorted.iter().position(|m| m.id == t)) else { return last };
    let at = sorted[pos].order;
    let prev = if pos == 0 { at - 1.0 } else { sorted[pos - 1].order };
    (prev + at) / 2.0
}

/// Applies the `moves` list of an envelope to a project's moves. Returns the moves that changed
/// or were created, and one line per change for the preview. Nothing is written here.
pub fn merge_moves(existing: &[Move], patches: &Value, actor: &str, now: DateTime<Utc>) -> Result<(Vec<Move>, Vec<Change>)> {
    let Some(items) = patches.as_array() else { return Err(Error::Invalid("project.moves must be a list".into())) };
    // Later items see the effect of earlier ones, so a batch can add a move and place another before it.
    let mut all: Vec<Move> = existing.to_vec();
    let mut touched: Vec<String> = Vec::new();
    let mut changes = Vec::new();
    for (n, item) in items.iter().enumerate() {
        let obj = item.as_object().ok_or_else(|| Error::Invalid("each move must be an object".into()))?;
        let given_id = obj.get("id").and_then(Value::as_str);
        let known = given_id.and_then(|id| all.iter().position(|m| m.id == id));
        let before = known.map(|i| summary(&all[i]));
        let mut m = match known {
            Some(i) => all[i].clone(),
            None => Move {
                id: given_id.map(str::to_owned).unwrap_or_else(|| Move::new_id(now, n)),
                text: obj.get("text").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()).ok_or_else(|| Error::Invalid("a new move needs text".into()))?.to_owned(),
                state: MoveState::Todo,
                size: Default::default(),
                kind: Default::default(),
                order: order_for(&all, None, ""),
                by: None,
                created_at: now,
                created_by: actor.to_owned(),
                updated_at: now,
                started_at: None,
                done_at: None,
                done_by: None,
                dropped: false,
                extra: Map::new(),
            },
        };
        if let Some(text) = obj.get("text").and_then(Value::as_str).map(str::trim).filter(|t| !t.is_empty()) {
            m.text = text.to_owned();
        }
        if let Some(size) = typed(obj, "size")? {
            m.size = size;
        }
        if let Some(kind) = typed(obj, "kind")? {
            m.kind = kind;
        }
        if let Some(dropped) = typed(obj, "dropped")? {
            m.dropped = dropped;
        }
        if let Some(target) = obj.get("before").and_then(Value::as_str) {
            m.order = order_for(&all, Some(target), &m.id);
        }
        if let Some(state) = typed::<MoveState>(obj, "state")? {
            if state != m.state {
                m.transition(state, actor, now);
            }
        }
        // A move that arrives already done is history being written down (an assessment, a first
        // import), not work done today: it shows as finished and earns nobody XP or a streak day.
        if known.is_none() && m.state == MoveState::Done {
            m.done_by = None;
        }
        // An explicit `by` wins over what the transition inferred; `null` clears it.
        match obj.get("by") {
            Some(Value::String(by)) => m.by = Some(by.clone()),
            Some(Value::Null) => m.by = None,
            _ => {}
        }
        m.updated_at = now;
        let moved = obj.contains_key("before");
        let after = if moved && before.as_deref() == Some(&summary(&m)) { format!("{} (moved)", summary(&m)) } else { summary(&m) };
        if before.as_deref() != Some(after.as_str()) {
            changes.push(Change { field: "move".into(), before, after: Some(after) });
        }
        match known {
            Some(i) => all[i] = m.clone(),
            None => all.push(m.clone()),
        }
        touched.retain(|id| id != &m.id);
        touched.push(m.id);
    }
    let out = touched.iter().filter_map(|id| all.iter().find(|m| &m.id == id).cloned()).collect();
    Ok((out, changes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{MoveKind, Size};
    use serde_json::json;

    fn seed() -> Vec<Move> {
        let now = Utc::now();
        merge_moves(&[], &json!([{"id":"a","text":"First"},{"id":"b","text":"Second","size":"M","kind":"own"}]), "alina", now).unwrap().0
    }

    #[test]
    fn adds_moves_in_order_with_defaults() {
        let moves = seed();
        assert_eq!(moves.len(), 2);
        assert!(moves[0].order < moves[1].order);
        assert_eq!((moves[1].size, moves[1].kind, moves[1].created_by.as_str()), (Size::M, MoveKind::Own, "alina"));
    }

    #[test]
    fn a_state_change_stamps_the_move_and_shows_in_the_preview() {
        let (changed, changes) = merge_moves(&seed(), &json!([{"id":"a","state":"done"}]), "dor", Utc::now()).unwrap();
        assert_eq!((changed.len(), changed[0].done_by.as_deref()), (1, Some("dor")));
        assert_eq!(changes[0].before.as_deref(), Some("First · todo"));
        assert_eq!(changes[0].after.as_deref(), Some("First · done"));
    }

    #[test]
    fn a_move_that_arrives_done_is_history_and_credits_nobody() {
        let (changed, changes) = merge_moves(&seed(), &json!([{"text":"Shipped the first build","state":"done"}]), "alina", Utc::now()).unwrap();
        assert_eq!((changed[0].state, changed[0].done_by.as_deref()), (MoveState::Done, None));
        assert!(changed[0].done_at.is_some());
        assert_eq!(changes[0].after.as_deref(), Some("Shipped the first build · done"));
    }

    #[test]
    fn before_places_a_new_move_ahead_of_another() {
        let (changed, _) = merge_moves(&seed(), &json!([{"text":"Squeezed in","before":"b"}]), "alina", Utc::now()).unwrap();
        let (a, b) = (seed()[0].order, seed()[1].order);
        assert!(a < changed[0].order && changed[0].order < b);
    }

    #[test]
    fn a_new_move_without_text_is_refused() {
        assert!(merge_moves(&[], &json!([{"size":"L"}]), "alina", Utc::now()).is_err());
        assert!(merge_moves(&[], &json!({"text":"not a list"}), "alina", Utc::now()).is_err());
    }

    #[test]
    fn dropping_is_a_flag_not_a_delete() {
        let (changed, changes) = merge_moves(&seed(), &json!([{"id":"b","dropped":true}]), "alina", Utc::now()).unwrap();
        assert!(changed[0].dropped && !changed[0].open());
        assert_eq!(changes[0].after.as_deref(), Some("Second (removed)"));
    }
}
