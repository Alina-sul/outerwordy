//! The Coach: looks at how the person uses Claude on this Mac and finds what is worth setting up.
//!
//! Cheap, local signals and no model call: which project folders have no `CLAUDE.md`, which
//! instructions keep being retyped in Claude Code's own prompt history, and which apps have so
//! many sessions open at once that one session should coordinate them. The window turns
//! each finding into a suggestion with one button; a Claude session then writes the file.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// An instruction counts as a habit once this many different sessions carry it.
pub const MIN_SESSIONS: usize = 3;
/// An app with this many Claude sessions open at once is worth a supervisor session.
pub const SUPERVISE_AT: usize = 3;
/// A rule that already exists carries this marker plus the habit's id, so it is not offered twice.
pub const MARKER: &str = "outerwordy:";
/// How many of the person's own prompts a finding carries as evidence, and how long each may be.
const EXAMPLES: usize = 3;
const EXAMPLE_CHARS: usize = 160;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FindingKind {
    /// A project folder with no `CLAUDE.md`.
    ClaudeMd,
    /// A retyped instruction that should be a shared rule.
    Rule,
    /// A retyped procedure that should be a skill.
    Skill,
    /// A retyped role ("act as a reviewer") that should be a subagent.
    Agent,
    /// Several sessions open on one app, worth one session that coordinates them.
    Supervisor,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    /// Stable across scans: the habit's id, or `claude-md:<project>`.
    pub id: String,
    pub kind: FindingKind,
    /// The project it is about; `None` for a habit that spans projects.
    pub project: Option<String>,
    /// Sessions that carried the instruction; 0 for a missing file.
    pub sessions: usize,
    /// A few of the prompts that carried it, newest last, shortened, so the person sees why.
    pub examples: Vec<String>,
}

/// One project as the Coach needs it: its id and where its folder is on this Mac.
pub struct App {
    pub id: String,
    pub dir: PathBuf,
}

struct Habit {
    id: &'static str,
    kind: FindingKind,
    /// Lower-case phrases; a prompt carrying any of them counts.
    phrases: &'static [&'static str],
}

/// The habits worth catching, from the study of how inventors prompt: each is something typed
/// into many specs that belongs in a rule or a skill instead.
const HABITS: [Habit; 7] = [
    Habit { id: "keep-what-works", kind: FindingKind::Rule, phrases: &["preserve", "don't break", "do not break", "dont break", "without breaking", "keep everything", "existing functionality"] },
    Habit { id: "inspect-first", kind: FindingKind::Rule, phrases: &["inspect the", "investigate the existing", "look at the existing", "read the existing", "inspect first"] },
    Habit { id: "extend-not-rebuild", kind: FindingKind::Rule, phrases: &["don't create a new", "do not create a new", "dont create a new", "extend the existing", "not a new app"] },
    Habit { id: "explain-simply", kind: FindingKind::Rule, phrases: &["explain simply", "explain it simply", "simple words", "in simple terms", "explain like"] },
    Habit { id: "hardware-steps", kind: FindingKind::Skill, phrases: &["card is in", "put the card", "i ejected", "ejected", "i flashed", "flashed it", "plugged it", "i plugged"] },
    Habit { id: "role-agent", kind: FindingKind::Agent, phrases: &["act as a", "act as an", "you are a senior", "you are an expert", "as a senior", "as an expert", "pretend you are", "take the role", "play the role"] },
    Habit { id: "check-before-done", kind: FindingKind::Rule, phrases: &["reopen", "re-open the app", "install it", "install the app", "make sure it works", "i don't see it", "i dont see it"] },
];

/// One line of Claude Code's `history.jsonl`: what was typed, and in which session.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Prompt {
    #[serde(default)]
    display: String,
    #[serde(default)]
    session_id: Option<String>,
    #[serde(default)]
    project: Option<String>,
}

/// What the history says about one habit: the sessions that carried it and a few of the prompts.
#[derive(Default)]
struct Seen {
    sessions: BTreeSet<String>,
    examples: Vec<String>,
}

/// A prompt as evidence: one line, cut at a character boundary when it runs long.
fn example(text: &str) -> String {
    let line = text.split_whitespace().collect::<Vec<_>>().join(" ");
    match line.char_indices().nth(EXAMPLE_CHARS) {
        Some((cut, _)) => format!("{}…", &line[..cut]),
        None => line,
    }
}

/// Collects, for each habit, the sessions whose prompts carry it and the latest of those prompts.
fn habit_sessions(history: &str) -> BTreeMap<&'static str, Seen> {
    let mut seen: BTreeMap<&'static str, Seen> = BTreeMap::new();
    for prompt in history.lines().filter_map(|line| serde_json::from_str::<Prompt>(line).ok()) {
        let text = prompt.display.to_lowercase();
        // Older history lines have no session id; the folder is the nearest thing to one.
        let Some(session) = prompt.session_id.or(prompt.project) else { continue };
        for habit in &HABITS {
            if habit.phrases.iter().any(|p| text.contains(p)) {
                let entry = seen.entry(habit.id).or_default();
                entry.sessions.insert(session.clone());
                let shown = example(&prompt.display);
                if !entry.examples.contains(&shown) {
                    entry.examples.push(shown);
                    if entry.examples.len() > EXAMPLES {
                        entry.examples.remove(0);
                    }
                }
            }
        }
    }
    seen
}

fn has_claude_md(dir: &Path) -> bool {
    dir.join("CLAUDE.md").is_file() || dir.join(".claude").join("CLAUDE.md").is_file()
}

/// Everything worth suggesting right now. `history` is the text of Claude Code's prompt history
/// and `rules` the text of the person's global `CLAUDE.md`, where an accepted habit leaves its
/// marker. Habits come first, most retyped first; then the projects with no `CLAUDE.md`.
pub fn scan(history: &str, rules: &str, apps: &[App]) -> Vec<Finding> {
    let seen = habit_sessions(history);
    let mut found: Vec<Finding> = HABITS
        .iter()
        .filter(|habit| !rules.contains(&format!("{MARKER}{}", habit.id)))
        .filter_map(|habit| {
            let found = seen.get(habit.id)?;
            let sessions = found.sessions.len();
            (sessions >= MIN_SESSIONS).then(|| Finding { id: habit.id.to_owned(), kind: habit.kind, project: None, sessions, examples: found.examples.clone() })
        })
        .collect();
    found.sort_by(|a, b| b.sessions.cmp(&a.sessions));
    found.extend(apps.iter().filter(|app| app.dir.is_dir() && !has_claude_md(&app.dir)).map(|app| Finding {
        id: format!("claude-md:{}", app.id),
        kind: FindingKind::ClaudeMd,
        project: Some(app.id.clone()),
        sessions: 0,
        examples: vec![],
    }));
    found
}

/// The apps with at least `SUPERVISE_AT` sessions open, given the app and goal of each open Claude
/// session. The goals are the evidence, so the person sees which sessions would be coordinated.
pub fn supervisors<'a>(open: impl IntoIterator<Item = (&'a str, Option<&'a str>)>) -> Vec<Finding> {
    let mut by_app: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (app, goal) in open.into_iter().filter(|(app, _)| !app.is_empty()) {
        by_app.entry(app).or_default().push(goal.map_or_else(String::new, example));
    }
    let mut found: Vec<Finding> = by_app
        .into_iter()
        .filter(|(_, goals)| goals.len() >= SUPERVISE_AT)
        .map(|(app, goals)| Finding {
            id: format!("supervisor:{app}"),
            kind: FindingKind::Supervisor,
            project: Some(app.to_owned()),
            sessions: goals.len(),
            examples: goals.into_iter().filter(|g| !g.is_empty()).collect(),
        })
        .collect();
    found.sort_by(|a, b| b.sessions.cmp(&a.sessions));
    found
}

/// Reads a file the Coach looks at; one that is missing simply has nothing to say.
pub fn text_of(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, session: &str) -> String {
        serde_json::json!({ "display": text, "sessionId": session, "project": "/p" }).to_string()
    }

    #[test]
    fn a_habit_needs_three_sessions_and_is_dropped_once_it_is_a_rule() {
        let history = [line("Preserve existing functionality", "a"), line("please don't break the mixer", "b"), line("keep everything else", "c"), line("keep everything else", "c"), line("explain simply", "a")].join("\n");
        let found = scan(&history, "", &[]);
        assert_eq!(found.iter().map(|f| (f.id.as_str(), f.sessions)).collect::<Vec<_>>(), [("keep-what-works", 3)]);
        assert_eq!(found[0].examples, ["Preserve existing functionality", "please don't break the mixer", "keep everything else"]);
        assert!(scan(&history, "<!-- outerwordy:keep-what-works -->", &[]).is_empty());
    }

    #[test]
    fn a_retyped_role_becomes_an_agent() {
        let history = [line("Act as a senior reviewer and check this", "a"), line("as an expert in audio, look", "b"), line("pretend you are the tester", "c")].join("\n");
        let found = scan(&history, "", &[]);
        assert_eq!(found.iter().map(|f| (f.id.as_str(), f.kind)).collect::<Vec<_>>(), [("role-agent", FindingKind::Agent)]);
    }

    #[test]
    fn three_open_sessions_on_one_app_want_a_supervisor() {
        let open = [("synth", Some("fix the mixer")), ("synth", None), ("synth", Some("add presets")), ("web", Some("x")), ("", Some("no app"))];
        let found = supervisors(open);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].id.as_str(), found[0].sessions), ("supervisor:synth", 3));
        assert_eq!(found[0].examples, ["fix the mixer", "add presets"]);
    }

    #[test]
    fn a_folder_without_a_claude_md_is_found_and_broken_lines_are_skipped() {
        let root = tempfile::tempdir().unwrap();
        let (bare, ready) = (root.path().join("bare"), root.path().join("ready"));
        fs::create_dir_all(&bare).unwrap();
        fs::create_dir_all(&ready).unwrap();
        fs::write(ready.join("CLAUDE.md"), "# x").unwrap();
        let apps = [App { id: "bare".into(), dir: bare }, App { id: "ready".into(), dir: ready }, App { id: "gone".into(), dir: root.path().join("gone") }];
        let found = scan("not json\n{}", "", &apps);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].id.as_str(), found[0].kind, found[0].project.as_deref()), ("claude-md:bare", FindingKind::ClaudeMd, Some("bare")));
    }
}
