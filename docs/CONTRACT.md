# outerwordy/v1

One envelope for ChatGPT, Claude and the `ow` CLI. Paste it in the app (⌘V) or pipe it to
`ow paste`. Only `schema`, `op` and `project.id` are required; everything else is a patch.

```json
{
  "schema": "outerwordy/v1",
  "op": "upsert",
  "project": {
    "id": "cv-expander",
    "title": "CV expander",
    "oneLiner": "8-channel CV/gate expander for the Deluge",
    "domain": "electronics",
    "owner": "dorefraim-dev",
    "collaborators": ["Alina-sul"],
    "next": "Order the DAC and op-amps from Mouser",
    "waitingOn": "parts order",
    "questions": ["12-bit DAC enough for 1V/oct?"],
    "decisions": [{ "date": "2026-11-12", "text": "MCP4728 over SPI DAC", "by": "chatgpt" }],
    "repo": "dorefraim-dev/cv-expander",
    "localPath": "~/projects/cv-expander",
    "links": [{ "label": "Schematic", "url": "https://…" }],
    "tags": ["kicad", "deluge"],
    "effort": "weeks"
  }
}
```

- `op`: `upsert` or `archive` (drop from every screen, keep in history).
- `domain`: software | music | electronics | web | hardware | design | learning. Decides the creature's species and colour.
- `stage` may be sent as a hint: `now` sets `workedAt` to now and clears the block; `blocked` needs `waitingOn`; `ideas` clears block and pin; `shelf` sets `shelvedAt` to today. It is never stored.
- Merge rules: scalars replace, `null` clears; `questions`, `tags`, `links` union by value; `decisions` append, duplicates by date and text ignored; unknown fields are kept.
- An unknown `id` creates a project only when `title` and `domain` are present.
- `id` is a lowercase slug and seeds the creature, so renaming `title` never changes the picture.

## Instructions to give ChatGPT

```
When we finish discussing a project, end your reply with one fenced json block in the
"outerwordy/v1" format. Use op "upsert". Always include project.id (lowercase slug I gave you,
or ask if unsure). Include only fields that changed in this conversation, plus "next" (one
sentence, an action, max 90 chars). If the project is blocked on something outside the code,
set waitingOn; if it is being worked on, set stage "now"; if it shipped, set stage "shelf".
New decisions go in "decisions" with today's date and by:"chatgpt". Never invent repo or
localPath. No prose after the block.
```

Hebrew mode appends: write `next`, `questions` and `decisions` in Hebrew; keep ids and enums English.

## From Claude Code

Claude can edit the data repo directly or run the CLI, with the app closed:

```
ow touch <id> --next "..."     # work happening now
ow wait <id> parts order       # block on something outside the code
ow paste < block.json          # same envelope as above
```
