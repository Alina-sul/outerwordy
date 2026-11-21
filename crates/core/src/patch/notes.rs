//! `project.notes` in an envelope: each item changes one notebook entry (known `id`) or adds one.
//! Fields: `kind` (idea, link, doc), `title`, `url`, `body`, `dropped`.

use chrono::{DateTime, Utc};
use serde_json::Value;

use super::Change;
use crate::model::{Note, NoteKind};
use crate::{Error, Result};

fn text<'a>(obj: &'a serde_json::Map<String, Value>, key: &str) -> Option<&'a str> {
    obj.get(key).and_then(Value::as_str)
}

fn summary(n: &Note) -> String {
    if n.dropped {
        format!("{} (removed)", n.title)
    } else {
        format!("{}: {}", n.kind.as_str(), n.title)
    }
}

/// Applies the `notes` list of an envelope. Returns the notes to write and the preview lines.
pub fn merge_notes(existing: &[Note], patches: &Value, actor: &str, now: DateTime<Utc>) -> Result<(Vec<Note>, Vec<Change>)> {
    let Some(items) = patches.as_array() else { return Err(Error::Invalid("project.notes must be a list".into())) };
    let mut out = Vec::new();
    let mut changes = Vec::new();
    for (n, item) in items.iter().enumerate() {
        let obj = item.as_object().ok_or_else(|| Error::Invalid("each note must be an object".into()))?;
        let known = text(obj, "id").and_then(|id| existing.iter().find(|x| x.id == id));
        let before = known.map(summary);
        let mut note = match known {
            Some(found) => found.clone(),
            None => Note {
                id: text(obj, "id").map(str::to_owned).unwrap_or_else(|| format!("n{}{n}", now.timestamp_millis())),
                kind: NoteKind::default(),
                title: text(obj, "title").map(str::trim).filter(|t| !t.is_empty()).ok_or_else(|| Error::Invalid("a new note needs a title".into()))?.to_owned(),
                url: None,
                body: String::new(),
                by: actor.to_owned(),
                at: now,
                dropped: false,
            },
        };
        if let Some(kind) = obj.get("kind").filter(|k| !k.is_null()) {
            note.kind = serde_json::from_value(kind.clone()).map_err(|e| Error::Invalid(format!("note.kind: {e}")))?;
        }
        if let Some(title) = text(obj, "title").map(str::trim).filter(|t| !t.is_empty()) {
            note.title = title.to_owned();
        }
        if let Some(body) = text(obj, "body") {
            note.body = body.to_owned();
        }
        match obj.get("url") {
            Some(Value::String(u)) => note.url = Some(u.clone()),
            Some(Value::Null) => note.url = None,
            _ => {}
        }
        if let Some(dropped) = obj.get("dropped").and_then(Value::as_bool) {
            note.dropped = dropped;
        }
        let after = summary(&note);
        if before.as_deref() != Some(after.as_str()) || known.is_some_and(|k| k != &note) {
            changes.push(Change { field: "note".into(), before, after: Some(after) });
        }
        out.push(note);
    }
    Ok((out, changes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn adds_and_then_edits_a_note() {
        let now = Utc::now();
        let (made, changes) = merge_notes(&[], &json!([{"kind":"link","title":"Docs","url":"https://x"}]), "dor", now).unwrap();
        assert_eq!((made[0].kind, made[0].by.as_str(), changes[0].after.as_deref()), (NoteKind::Link, "dor", Some("link: Docs")));
        let id = made[0].id.clone();
        let (edited, _) = merge_notes(&made, &json!([{"id": id, "body": "Read chapter 2", "url": null}]), "alina", now).unwrap();
        assert_eq!((edited[0].body.as_str(), edited[0].url.as_deref(), edited[0].by.as_str()), ("Read chapter 2", None, "dor"));
    }

    #[test]
    fn a_new_note_needs_a_title() {
        assert!(merge_notes(&[], &json!([{"kind":"idea"}]), "alina", Utc::now()).is_err());
    }
}
