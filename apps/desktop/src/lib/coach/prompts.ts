// What a Claude session is told when the person accepts a Coach suggestion. This is text Claude
// reads, so it stays as written here and is not translated or shortened in the window.

import type { Term } from "$lib/terminal/types";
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
  "role-agent":
    "When a task needs a specialist role (a reviewer, a tester, a researcher), hand it to a subagent for that role instead of describing the role in the prompt.",
  "check-before-done":
    'Before saying an app change is done: build it, install it, reopen the app and confirm the running version is the new one. List what you could not test under "Untested".',
};

const HARDWARE_SKILL = `Also create a skill named "hardware-step" in the shared config's plugin folder, in the same layout as the skills already there. It tells Claude to: give device steps as a short numbered list, one action per line; detect what it can by itself before asking (mounted cards with diskutil, USB and MIDI devices with system_profiler or ioreg) instead of asking whether something is plugged in; accept one-word replies such as "done"; and, when the result is wrong, form a hypothesis from what the person observed before blaming the setup.`;

/** Subagents: general ones go to the shared config, app-specific ones stay in their app. */
const agentTask = (
  examples: string[],
): string => `Also create the subagents these roles call for. The owner typed, for example:
${examples.map((e) => `- "${e}"`).join("\n")}

Look at the agents that already exist first (the shared config's plugin agents folders and ~/.claude/agents) and extend one rather than add a near copy. A role that fits any project is general: add it to the shared config's plugin agents folder, in the layout the agents already there use, in the same pull request. A role tied to one app belongs in that app's .claude/agents/ on a new branch of that app instead; say which you chose for each and why.`;

/** Where Outerwordy keeps a session's notes; the shape lives in crates/core/src/notes.rs. */
const notesFile = (id: string) => `~/.outerwordy/notes/${id}/NOTES.md`;

const supervisorPrompt = (open: Term[]): string =>
  `You supervise ${open.length} Claude sessions that are working on this app at the same time. Each keeps a notes file with its goal, plan and handover:
${open.map((term) => `- ${notesFile(term.id)}${term.goal ? ` (${term.goal})` : ""}`).join("\n")}

Read every notes file, then git status, the branches and git log --oneline -15. Report in short plain lines:
1. What each session is doing and how far it is.
2. Where two sessions touch the same files or contradict each other.
3. The order they should finish in, and which one should pause or be ended.

Do not change code yourself and do not type into the other sessions. Keep your own notes file as the overview, and update it whenever I ask again.`;

/** The exact line a habit adds to the shared rules, shown before the person accepts it. */
export const ruleOf = (id: HabitId): string => RULES[id];

/**
 * One session for one or more habits: every rule line, skill and subagent lands in the same
 * shared-config pull request, so accepting several does not open a pull request each.
 */
export function habitsPrompt(habits: Finding[]): string {
  const one = habits.length === 1;
  const sessions = Math.max(...habits.map((h) => h.sessions));
  const rules = habits
    .map(({ id }) => `${one ? "" : "- "}${RULES[id as HabitId]} <!-- outerwordy:${id} -->`)
    .join("\n");
  const extras = habits.map(({ id, examples }) => extraTask(id as HabitId, examples)).join("");
  return `The owner keeps typing the same ${one ? "instruction" : "instructions"} into their requests (${one ? "" : "up to "}${sessions} sessions so far). Make ${one ? "it a standing rule" : "them standing rules"} so they never have to type ${one ? "it" : "them"} again.

${SHARED_CONFIG}

Add ${one ? "this rule" : "these rules"} to global/CLAUDE.md, ${one ? "in the section it belongs to" : "each in the section it belongs to"} and in the file's own style. Keep the <!-- outerwordy:… --> comment at the end of each line exactly as given, so the app knows the rule exists:

${rules}
${extras}
Use one branch and one pull request for all of it. Finish with two short plain sentences: what you added and the pull request link.`;
}

/** How one CLAUDE.md is written, whoever writes it. */
const CLAUDE_MD_TASK = `Read the code, the README and any docs first. Then write a CLAUDE.md of at most 60 lines: what the project is in two sentences; a commands table (build, run, test, install) with only commands you checked exist; the structure; and the conventions you can see in the code. Leave out anything you cannot verify, and do not invent commands.

Work on a new branch, commit it, and push the branch if the repo has a remote. Do not merge.`;

const CLAUDE_MD_PROMPT = `This project has no CLAUDE.md, so every Claude session starts cold here. Write one.

${CLAUDE_MD_TASK} Finish with two short plain sentences: what you wrote and where it is.`;

/** How many CLAUDE.md writers run at once, so a long list does not swamp the plan's limits. */
const CLAUDE_MD_AT_ONCE = 4;

/**
 * One supervising session for many apps without a CLAUDE.md: it hands each app to a subagent,
 * so the owner watches one session instead of answering one per app. `folders` are the apps'
 * local folders, which the session was given access to when it started.
 */
export const claudeMdAllPrompt = (folders: string[]): string =>
  `These ${folders.length} projects have no CLAUDE.md, so every Claude session starts cold in them:
${folders.map((folder) => `- ${folder}`).join("\n")}

You supervise the work and do not write the files yourself. Give each project to its own subagent, at most ${CLAUDE_MD_AT_ONCE} at a time, and start the next one as soon as one finishes. Tell each subagent its folder and this task:

${CLAUDE_MD_TASK}

Do not stop to ask me about each project; decide routine questions yourself. When a project cannot be done (no code, a broken repo), note why and go on. Finish with one short line per project: done or not, and the branch.`;

/** What a habit asks for beyond its rule line. */
function extraTask(id: HabitId, examples: string[]): string {
  if (id === "hardware-steps") return `\n${HARDWARE_SKILL}\n`;
  if (id === "role-agent") return `\n${agentTask(examples)}\n`;
  return "";
}

/**
 * The first message of the session that carries out a finding. `open` is the Claude sessions
 * open in this window, which a supervisor coordinates.
 */
export function promptFor(finding: Finding, open: Term[]): string {
  if (finding.kind === "claudeMd") return CLAUDE_MD_PROMPT;
  if (finding.kind === "supervisor")
    return supervisorPrompt(
      open.filter((term) => term.kind === "claude" && term.project === finding.project),
    );
  return habitsPrompt([finding]);
}
