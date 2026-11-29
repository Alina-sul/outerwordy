# First run

There is no first-run card any more (removed in 0.7.0). Each step has a permanent home: new repos
on this Mac are under ≡ → Discover; **Analyze apps** and **Add idea from chat** are buttons at the
top of Apps (`components/field/`, analysis state in `stores/assess.svelte.ts`, so a long analysis
keeps running while you look elsewhere). An analysis you apply or dismiss is saved in the config's
`dismissed` list and that app is not offered for analysis again.

## Whose projects you see

The data repo is shared, and it holds everyone's projects. Your screens show the ones you own or
collaborate on; a project that is only someone else's stays off them. A project you add is yours
until you name a collaborator in its details.

## 1. Your projects on this Mac

The app looks for git repos in the scan folders (Settings; the home folder when none is set or
none exists here) and lists the ones that are not projects yet. **Choose my projects** opens that
list; adding one makes it a project you own. A project that already exists and has a clone on
this Mac finds its folder by itself, by GitHub repo or folder name.

## 2. A new project from a chat

**Add idea from chat** takes a pasted ChatGPT conversation or prompt and opens a Claude session,
outside every app, whose first message (`apps/desktop/src/lib/ideaPrompt.ts`) asks it to plan the
new project before any code, follow the team's new-project rules, and register the folder with
`ow add`. An older ChatGPT export (`outerwordy-import.json`, a JSON list of `outerwordy/v1`
envelopes) still imports through the Paste sheet or `ow paste <file> --dry-run`.

## 3. Where each project really stands

**Assess N projects** makes Claude read each project's folder and git history and propose its
real status: a description, the next step, the milestones already reached as finished moves, and
what is left. Nothing is written until a proposal is applied. Milestones written down this way
are history: they show as done, earn no XP and do not move the project into Now. One project at
a time: **Assess where it stands** under Tell Claude, or `ow ask <id> --assess`.

## Working on anything, any day

The day's run is a suggestion. Any project opens from the Field or with ⌘K; **Work on it now** in
its popup lands on the Session tab with a Claude session ready, whatever today's plan says.
