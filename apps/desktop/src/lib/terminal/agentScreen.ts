// Which background agent an attached pane shows. `claude attach` lets the person go back to
// Claude's agents view (←) and open another agent in the same terminal, and tells no one: no
// status line, no title. Its screen does say it: the prompt box's top border carries the agent's
// name, and the footer points back to the agents view.

import type { Agent } from "./types";

/** The prompt box's top border with the agent's name: `──── octatrack sidecar ─`. */
const NAMED_BORDER = /^─{3,} (.+?) ─+$/;
/** The footer line of an attached agent: `← 5 agents`. */
const BACK_TO_AGENTS = /← \d+ agents?\b/;

/** The agent name an attached screen shows, or `null` when the screen is not an agent's. */
export function attachedName(lines: string[]): string | null {
  if (!lines.some((line) => BACK_TO_AGENTS.test(line))) return null;
  for (const line of [...lines].reverse()) {
    const name = NAMED_BORDER.exec(line.trim())?.[1];
    if (name) return name;
  }
  return null;
}

/**
 * The agent a pane shows, by the name on its screen. `current` wins a tie, so two agents with
 * one name never move the pane's row by mistake. `null` when no agent has that name.
 */
export function shownAgent(lines: string[], agents: Agent[], current: string): string | null {
  const name = attachedName(lines);
  if (!name) return null;
  const named = agents.filter((a) => a.id && a.name === name);
  if (named.some((a) => a.id === current)) return current;
  return named.length === 1 ? (named[0]?.id ?? null) : null;
}
