import type { DigestKind } from "./types";

/** Context sizes, in tokens, at which the number changes colour and Compact becomes prominent. */
export const CONTEXT_WARN = 110_000;
export const CONTEXT_HOT = 180_000;
/** The size the ten-cell context bar treats as full. */
export const CONTEXT_FULL = 200_000;
export const CONTEXT_CELLS = 10;

/** Keys a button sends to a terminal. */
export const KEY_ENTER = "\r";
export const KEY_ESCAPE = "\x1b";

/** What the Compact button types. */
export const COMPACT_COMMAND = `/compact${KEY_ENTER}`;

/**
 * The buttons under a Claude terminal. Each types its text into the session; the label comes
 * from the i18n key, the text stays as written because it is what Claude reads.
 */
export const QUICK_ACTIONS = [
  { key: "term.action.stand", text: "Where do we stand?" },
  { key: "term.action.next", text: "/next-task" },
  { key: "term.action.checks", text: "Run the project's checks and tell me what failed." },
  { key: "term.action.commit", text: "Commit this work with a message that says why, and push." },
] as const;

/** The colour token of each retelling, on its button and on its card. */
export const DIGEST_COLOR: Record<DigestKind, string> = { summarize: "cyan", explain: "pink" };
/** A retelling's last line starts with this: what the person has to do now. */
export const DIGEST_ACTION_MARK = "→";

export const TERMINAL_FONT = '"IBM Plex Mono", ui-monospace, Menlo, monospace';
export const TERMINAL_FONT_SIZE = 12.5;
export const TERMINAL_BACKGROUND = "#04061a";
export const TERMINAL_FOREGROUND = "#dfe4ff";
export const TERMINAL_SCROLLBACK = 5000;
