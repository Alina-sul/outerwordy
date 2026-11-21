import type { Lang, ProjectView } from "$lib/types";

/** The language ChatGPT writes the texts in, as the prompt names it. */
const LANGUAGE: Record<Lang, string> = { he: "Hebrew", en: "English" };

const describe = (view: ProjectView) =>
  `${view.project.id} (${view.project.oneLiner ?? view.project.title})`;

/**
 * The first-run prompt for ChatGPT: collect every project and idea it remembers into one file
 * the Paste sheet imports. It names the projects that already exist, so what ChatGPT knows about
 * them lands on them instead of making doubles.
 */
export function chatgptPrompt(existing: ProjectView[], lang: Lang): string {
  const known = existing.length
    ? `- These projects already exist. When something belongs to one of them use exactly its id, leave
  out title and domain, and send only what you know that adds to it:
  ${existing.map(describe).join("; ")}.`
    : "- No projects exist yet, so everything you send is new.";
  return `I keep every project and idea in an app called Outerwordy. Go through everything you remember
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
${known}
- A new project needs id, title and domain. The id is a lowercase slug with dashes.
- Something that is only an idea is still a project: give it a description and notes, no moves.
  A small idea that belongs to an existing project goes into that project's notes instead.
- moves: at most 5 per project, the next concrete actions in the order to do them. size S is
  about 20 minutes, M about an hour, L two hours or more. kind "own" is something a person does
  by hand (watch, solder, buy, decide), "claude" is coding or writing work.
- Add "state": "done" to a move only when I told you it was finished.
- Never include repo, localPath, owner, stage or any field not shown above.
- Write description, next, moves and notes in ${LANGUAGE[lang]}. Keep names, ids and technical
  terms in English.
- The file must be valid JSON: no comments, no trailing commas, no text outside the array.`;
}
