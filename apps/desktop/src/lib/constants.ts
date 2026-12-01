// Every tunable number and list the window uses. The core owns the real rules (XP, levels, the
// run); what is here only shapes how they are shown.

import type { Key } from "./i18n/en";
import type { Budget, Domain, MoveKind, NoteKind, Reason, Size, Stage } from "./types";

/** How many moves a run holds for each time preset, as the core caps it. */
export const BUDGET_CAPS: Record<Budget, number> = { quick: 3, half: 5, full: 7 };
export const BUDGETS: Budget[] = ["quick", "half", "full"];
export const DEFAULT_BUDGET: Budget = "half";

/** The reward shown on a move. The core derives the real totals; this is display only. */
export const XP_PER_SIZE: Record<Size, number> = { S: 10, M: 25, L: 50 };
export const XP_PER_LEVEL = 100;
/** Cells in the level bar: one per tenth of a level. */
export const LEVEL_CELLS = 10;

/** A move added from the window starts small and goes to Claude unless told otherwise. */
export const NEW_MOVE_SIZE: Size = "S";
export const NEW_MOVE_KIND: MoveKind = "claude";
export const SIZES: Size[] = ["S", "M", "L"];
export const MOVE_KINDS: MoveKind[] = ["claude", "own"];
/** The size a bonus move may have once the run is cleared. */
export const BONUS_SIZE: Size = "S";

export const NOTE_KINDS: NoteKind[] = ["idea", "link", "doc"];
/** Notes shown before "all in the notebook": in the popup overview and beside the moves. */
export const OVERVIEW_NOTES = 3;
export const SIDE_NOTES = 4;

/** One colour per meaning; the same token names the CSS uses. */
export const STAGE_COLOR: Record<Stage, string> = {
  now: "cyan",
  blocked: "amber",
  ideas: "pink",
  shelf: "green",
};
export const NOTE_COLOR: Record<NoteKind, string> = { idea: "pink", link: "sky", doc: "violet" };
/** The colour of the reason a project is offered for today. */
export const REASON_COLOR: Record<Reason, string> = {
  "session-waiting": "amber",
  "close-to-done": "green",
  "in-motion": "cyan",
  "pr-waiting": "violet",
  "went-quiet": "fg2",
  "has-moves": "fg2",
  "nothing-planned": "fg3",
};
/** The i18n key of the rough time a move of each size takes. */
export const SIZE_ESTIMATE: Record<Size, Key> = { S: "est.S", M: "est.M", L: "est.L" };

/** The species and colour a day's creature borrows; days have no domain of their own. */
export const DAY_SPECIES: Domain = "web";
export const DAY_COLOR = "violet";
export const OTHER_COLOR = "sky";

/** Finished moves that make a day's creature partly and fully visible in the week row. */
export const WEEK_PARTIAL_MOVES = 1;
export const WEEK_FULL_MOVES = 3;
export const WEEK_PARTIAL_PROGRESS = 0.5;
/** A move left to come back to counts this much toward today's creature. */
export const BACK_PROGRESS = 0.5;
/** Progress from which an unshelved project shows under "closest to hatching". */
export const HATCHING_FROM = 0.6;

/** Projects kept in the recent strip and cycled with ⌃Tab. */
export const RECENT_LIMIT = 5;
/** Places remembered for ⌘[ and ⌘]. */
export const HISTORY_LIMIT = 40;
export const JUMP_LIMIT = 8;

export const TOAST_MS = 3200;
/** Sessions change outside the app; a slow refresh keeps the live dots honest. */
export const FIELD_REFRESH_MS = 60_000;
export const GITHUB_REFRESH_MS = 10 * 60_000;
/** A release check is one small GitHub call, so the window asks often. */
export const UPDATE_CHECK_MS = 10 * 60_000;
/** Bringing the window to the front checks again, at most this often. */
export const UPDATE_FOCUS_GAP_MS = 60_000;
/** How often Homebrew is asked about a newer Claude Code: `brew update` is too slow to run often. */
export const CLAUDE_UPDATE_CHECK_MS = 60 * 60_000;
/** The Coach reads the prompt history again a few times a day; habits change slowly. */
/** ⌘+ and ⌘− move the window's zoom by this much, between these two ends. */
export const TEXT_STEP = 0.1;
export const TEXT_MIN = 0.7;
export const TEXT_MAX = 2.4;
export const COACH_REFRESH_MS = 6 * 60 * 60_000;
/** How many projects Claude assesses at the same time on a first run. */
export const ASSESS_AT_ONCE = 3;
