//! A notebook entry: an idea to come back to, a link, or a doc. Stored as Markdown with a small
//! front matter at `projects/<id>/notes/<noteId>.md`, so it reads well on GitHub and Claude can
//! open it as a plain file.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteKind {
    #[default]
    Idea,
    Link,
    Doc,
}

impl NoteKind {
    pub fn as_str(self) -> &'static str {
        match self {
            NoteKind::Idea => "idea",
            NoteKind::Link => "link",
            NoteKind::Doc => "doc",
        }
    }

    fn parse(s: &str) -> Option<NoteKind> {
        match s {
            "idea" => Some(NoteKind::Idea),
            "link" => Some(NoteKind::Link),
            "doc" => Some(NoteKind::Doc),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub id: String,
    #[serde(default)]
    pub kind: NoteKind,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default)]
    pub body: String,
    pub by: String,
    pub at: DateTime<Utc>,
    #[serde(default)]
    pub dropped: bool,
}

const FENCE: &str = "---";

/// Front matter values are single lines.
fn one_line(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Note {
    pub fn to_markdown(&self) -> String {
        let mut out = format!("{FENCE}\nkind: {}\ntitle: {}\nby: {}\nat: {}\n", self.kind.as_str(), one_line(&self.title), one_line(&self.by), self.at.to_rfc3339());
        if let Some(url) = &self.url {
            out.push_str(&format!("url: {}\n", one_line(url)));
        }
        if self.dropped {
            out.push_str("dropped: true\n");
        }
        out.push_str(FENCE);
        out.push('\n');
        if !self.body.is_empty() {
            out.push('\n');
            out.push_str(self.body.trim_end());
            out.push('\n');
        }
        out
    }

    /// Reads a note file. The id is the file name, never a field inside it.
    pub fn parse(id: &str, text: &str) -> Result<Note> {
        let bad = |why: &str| Error::Invalid(format!("note {id}: {why}"));
        let rest = text.strip_prefix(FENCE).ok_or_else(|| bad("no front matter"))?;
        let (head, body) = rest.split_once(&format!("\n{FENCE}")).ok_or_else(|| bad("front matter is not closed"))?;
        let field = |key: &str| head.lines().find_map(|l| l.strip_prefix(key).and_then(|v| v.strip_prefix(':')).map(|v| v.trim().to_owned()));
        let at = field("at").and_then(|a| DateTime::parse_from_rfc3339(&a).ok()).ok_or_else(|| bad("missing or bad `at`"))?;
        Ok(Note {
            id: id.to_owned(),
            kind: field("kind").and_then(|k| NoteKind::parse(&k)).unwrap_or_default(),
            title: field("title").ok_or_else(|| bad("missing `title`"))?,
            url: field("url").filter(|u| !u.is_empty()),
            body: body.trim().to_owned(),
            by: field("by").unwrap_or_default(),
            at: at.with_timezone(&Utc),
            dropped: field("dropped").as_deref() == Some("true"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown_roundtrip_keeps_everything() {
        let note = Note {
            id: "n1".into(),
            kind: NoteKind::Link,
            title: "Drag soldering\nfor fine pitch".into(),
            url: Some("https://example.com/v".into()),
            body: "Watch before the mod.\n\n--- a rule inside the body is fine".into(),
            by: "alina".into(),
            at: DateTime::parse_from_rfc3339("2026-11-21T10:00:00Z").unwrap().with_timezone(&Utc),
            dropped: false,
        };
        let back = Note::parse("n1", &note.to_markdown()).unwrap();
        assert_eq!(back.title, "Drag soldering for fine pitch", "title is folded to one line");
        assert_eq!((back.kind, back.url, back.body, back.at), (note.kind, note.url, note.body, note.at));
    }

    #[test]
    fn a_file_without_front_matter_is_rejected() {
        assert!(Note::parse("n", "just text").is_err());
        assert!(Note::parse("n", "---\ntitle: x\n").is_err());
    }
}
