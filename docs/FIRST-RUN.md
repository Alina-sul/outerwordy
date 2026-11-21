# First run

Three steps bring a new Outerwordy up to what is really going on.

## 1. Ask ChatGPT for everything it remembers

Paste the prompt below into ChatGPT. It answers with one file, `outerwordy-import.json`. In the
app press ⌘V (or open Paste), choose the file, read the preview, apply. From the terminal:
`ow paste outerwordy-import.json --dry-run`, then without `--dry-run`.

```
I keep every project and idea in an app called Outerwordy. Go through everything you remember
from our conversations (your memory and our past chats) and collect every project and idea we
talked about building, making or learning: software, music, electronics, hardware, web, design,
learning. Include half-formed ideas. Do not invent anything we did not talk about.

First show me a plain list, one line per project or idea, so I can correct it. If you are not
sure whether two things are the same project, ask me. When I say "go", give me ONE downloadable
file named outerwordy-import.json holding a JSON array, one object per project, in exactly this
shape:

{
  "schema": "outerwordy/v1",
  "op": "upsert",
  "project": {
    "id": "lowercase-slug",
    "title": "Name",
    "domain": "software | music | electronics | web | hardware | design | learning",
    "oneLiner": "at most 90 characters",
    "description": "2 to 4 sentences: what it is, why we wanted it, how far we got",
    "next": "one concrete action, at most 90 characters",
    "tags": ["..."],
    "decisions": [{ "date": "YYYY-MM-DD", "text": "what we decided", "by": "chatgpt" }],
    "moves": [{ "text": "short action", "size": "S | M | L", "kind": "own | claude" }],
    "notes": [{ "kind": "idea", "title": "short title", "body": "the detail worth keeping" }]
  }
}

Rules:
- These projects already exist. When something belongs to one of them use exactly its id, leave
  out title and domain, and send only what you know that adds to it:
  claude-infra (shared Claude Code team config), cymatik (macOS Rust synth and visualizer),
  dorcula (drum synth firmware for the Deluge), erel-image-perf (image performance of the Erel
  Antiques store), kitsmith (drum machine kit editor, was rytmdash), octatrack-guide (learning
  the Octatrack), outerwordy (this app), partgeist (parts catalogue), synth-lab (Launch Control
  XL to Ableton Live).
- A new project needs id, title and domain. The id is a lowercase slug with dashes.
- Something that is only an idea is still a project: give it a description and notes, no moves.
  A small idea that belongs to an existing project goes into that project's notes instead.
- moves: at most 5 per project, the next concrete actions in the order to do them. size S is
  about 20 minutes, M about an hour, L two hours or more. kind "own" is something a person does
  by hand (watch, solder, buy, decide), "claude" is coding or writing work.
- Add "state": "done" to a move only when I told you it was finished.
- Never include repo, localPath, owner, stage or any field not shown above.
- Write description, next, moves and notes in Hebrew. Keep names, ids and technical terms in
  English.
- The file must be valid JSON: no comments, no trailing commas, no text outside the array.
```

## 2. Let Claude read the projects

`ow ask <id> --assess` (the **Assess where it stands** button under Tell Claude) makes Claude read
a project's folder and its git history and propose its real status: a description, the next
step, the milestones already reached as finished moves, and what is left. Nothing is written
until the proposal is applied. Milestones written down this way are history: they show as done,
earn no XP and do not move the project into Now.

Run it again whenever a project has drifted from its record.

## 3. Work on anything, any day

The day's run is a suggestion. Any project opens from the Field or with ⌘K; **Work on it now** in
its popup lands on the Session tab with a Claude session ready, whatever today's plan says.
