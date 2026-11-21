# Decisions

## 2026-11-17 — Four stages, two of them derived

Waiting, Parked and Ideas overlapped: three kinds of "not moving". Now there are four states and
the user only ever sets two. **Now** is automatic (pinned, or work in the last 7 days: `workedAt`
or a Claude session for the folder). **Blocked** is set with `waitingOn` and clears itself when
you work. **Ideas** is everything else that is not shipped, fresh and paused alike; the creature's
frame edge shows which. **Shelf** is set on ship. Dropped projects are archived, not a stage.

## 2026-11-17 — Data is a git repo, login is GitHub only

One JSON file per project means two people rarely collide; history is free; it works offline;
ChatGPT output can be committed from a phone. No server to run. Owner and collaborators are
GitHub logins. The app pulls on focus and commits and pushes after every change through the
`git` CLI, so any failure is a warning and the local write always survives.

## 2026-11-17 — The creature is a contract, and it reveals with progress

Each project's 8×8 sprite is generated from its id, with the species decided by the domain.
Cells come in reveal order: body from the centre out, eyes last, so a project only looks back
at you once it ships. Progress comes from `plan` (closed / total issues) when known. The same
algorithm exists in Rust, in the design page and in `species.ts`; a test pins one output.

## 2026-11-17 — Hebrew like Partgeist

One setting drives UI strings, direction and the language the assistants write in. Dictionaries
with identical keys enforced by TypeScript. Logical CSS only. Hebrew glyphs from Miriam Libre;
the pixel face is used only for Latin labels. Fonts are bundled as woff2 because the Tauri CSP
allows no external hosts.

## 2026-11-21 — Shared data stays on GitHub; one small file per thing

Alina decided that for the two of us sync at the GitHub level is enough: no server, no live
channel. The next version adds moves, notes and daily runs, which change far more often than a
project record, so each gets its own file (`projects/<id>/moves/`, `projects/<id>/notes/`,
`days/<login>/`). Files owned by one person cannot conflict; for the rest the local change is
re-applied over the pulled one and the newer `updatedAt` wins. Accepted latency is about a minute.
Terminal sessions and their state never leave the Mac. Full plan in `docs/PLAN.md`.
