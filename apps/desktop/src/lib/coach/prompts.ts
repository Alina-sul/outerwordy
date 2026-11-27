// What a Claude session is told when the person accepts a Coach suggestion. This is text Claude
// reads, so it stays as written here and is not translated or shortened in the window.

import type { Finding, HabitId } from "./types";

/** How a session finds the shared config repo and what it must not do there. */
const SHARED_CONFIG = `Find the shared Claude config repo: read ~/.claude/plugins/known_marketplaces.json, take the "alina-infra" marketplace and use that clone. Its global/CLAUDE.md is what ~/.claude/CLAUDE.md links to. Work on a new branch in that clone, commit, push the branch and open a pull request. Do not merge it, and do not edit ~/.claude/CLAUDE.md directly. If you cannot find the clone, say so in one sentence and stop.`;

/** The rule each habit becomes, as it should read in the shared CLAUDE.md. */
const RULES: Record<HabitId, string> = {
  "keep-what-works":
    "Preserve existing behaviour. A change must not break or remove what already works unless the request says so.",
  "inspect-first":
    "Inspect before changing. Read the existing code for the area first and build on what is there.",
  "extend-not-rebuild":
    "Extend the existing app. Never start a parallel app, copy or rewrite when the project already exists.",
  "explain-simply":
    "Explain results in short plain sentences for a person who is not a developer: what was done, whether it is installed and running, and what to try.",
  "hardware-steps":
    "When work needs a physical step (a card, a cable, a flash, a button on a device), use the hardware-step skill.",
  "check-before-done":
    'Before saying an app change is done: build it, install it, reopen the app and confirm the running version is the new one. List what you could not test under "Untested".',
};

const HARDWARE_SKILL = `Also create a skill named "hardware-step" in the shared config's plugin folder, in the same layout as the skills already there. It tells Claude to: give device steps as a short numbered list, one action per line; detect what it can by itself before asking (mounted cards with diskutil, USB and MIDI devices with system_profiler or ioreg) instead of asking whether something is plugged in; accept one-word replies such as "done"; and, when the result is wrong, form a hypothesis from what the person observed before blaming the setup.`;

/** The exact line a habit adds to the shared rules, shown before the person accepts it. */
export const ruleOf = (id: HabitId): string => RULES[id];

const habitPrompt = (id: HabitId, sessions: number): string =>
  `The owner keeps typing the same instruction into their requests (${sessions} sessions so far). Make it a standing rule so they never have to type it again.

${SHARED_CONFIG}

Add this rule to global/CLAUDE.md, in the section it belongs to and in the file's own style. End the line with the comment <!-- outerwordy:${id} --> so the app knows it exists:

${RULES[id]}
${id === "hardware-steps" ? `\n${HARDWARE_SKILL}\n` : ""}
Finish with two short plain sentences: what you added and the pull request link.`;

const CLAUDE_MD_PROMPT = `This project has no CLAUDE.md, so every Claude session starts cold here. Write one.

Read the code, the README and any docs first. Then write a CLAUDE.md of at most 60 lines: what the project is in two sentences; a commands table (build, run, test, install) with only commands you checked exist; the structure; and the conventions you can see in the code. Leave out anything you cannot verify, and do not invent commands.

Work on a new branch, commit it, and push the branch if the repo has a remote. Do not merge. Finish with two short plain sentences: what you wrote and where it is.`;

/** The first message of the session that carries out a finding. */
export function promptFor(finding: Finding): string {
  return finding.kind === "claudeMd"
    ? CLAUDE_MD_PROMPT
    : habitPrompt(finding.id as HabitId, finding.sessions);
}
