// What the session sidebar shows: read from the session notes (their shape is the contract in
// `crates/core/src/notes.rs`), Claude's hooks and the git state of the session's folder.

import type { Key } from "$lib/i18n/en";
import { COMMIT_PROMPT, PUSH_PROMPT } from "$lib/terminal/constants";
import { needLine } from "$lib/terminal/describe";
import type { NeedKind, Term, Unsaved } from "$lib/terminal/types";

/** The notes cut into the parts the sidebar uses. */
export interface NotesParts {
  goal: string | null;
  steps: { text: string; done: boolean }[];
  handover: string[];
  untested: string[];
  next: string | null;
}

const HEADING = /^##\s+(.*)$/;
const STEP = /^\s*[-*]\s+\[( |x|X)\]\s+(.*)$/;
const BULLET = /^\s*[-*]\s+(.*)$/;
const UNSET = "(not set yet)";

/** Splits the notes into their sections, keyed by heading. */
function sections(text: string): Map<string, string[]> {
  const out = new Map<string, string[]>();
  let current: string[] | null = null;
  for (const raw of text.split("\n")) {
    const heading = HEADING.exec(raw);
    if (heading) {
      current = [];
      out.set((heading[1] ?? "").trim().toLowerCase(), current);
    } else if (current && raw.trim()) current.push(raw);
  }
  return out;
}

const plain = (line: string) => (BULLET.exec(line)?.[1] ?? line).trim();

export function parseNotes(text: string): NotesParts {
  const s = sections(text);
  const goal = (s.get("goal") ?? []).map(plain)[0] ?? null;
  // Claude may tick a step anywhere in the file, so every checkbox counts, not only the Plan's.
  const steps = text.split("\n").flatMap((line) => {
    const m = STEP.exec(line);
    return m ? [{ text: (m[2] ?? "").trim(), done: m[1] !== " " }] : [];
  });
  return {
    goal: goal && goal !== UNSET ? goal : null,
    steps,
    handover: (s.get("handover") ?? []).map(plain),
    untested: (s.get("only a person can test") ?? []).map(plain).filter((l) => !STEP.test(l)),
    next: (s.get("next for you") ?? []).map(plain)[0] ?? null,
  };
}

/** What pressing the next-step button does. */
export type NextAction = { kind: "terminal" } | { kind: "say"; prompt: string } | { kind: "moves" };

export interface NextStep {
  /** Where the step was picked from, shown above the button. */
  source: Key;
  /** The button's words: a key, or a line Claude wrote. */
  label: { key: Key; n?: number } | { text: string };
  why: { key: Key } | { text: string };
  action: NextAction;
  /** Nothing waits on the person: the button is drawn quietly. */
  calm?: boolean;
}

const NEED_LABEL: Record<NeedKind, Key> = {
  plan: "side.need.plan",
  question: "side.need.question",
  permission: "side.need.permission",
  notice: "side.need.notice",
};

/**
 * The one thing this session needs from the person now. First match wins: Claude is waiting,
 * Claude wrote a next step, unsaved work, something only a person can test, then nothing.
 * Untested items come after the repo because they stay in the notes after they were tried.
 */
export function nextStep(term: Term, notes: NotesParts, unsaved: Unsaved | null): NextStep {
  const need = term.state?.need;
  if (need) {
    return {
      source: "side.from.claude",
      label: { key: NEED_LABEL[need.kind] },
      why: { text: needLine(term) || need.text },
      action: { kind: "terminal" },
    };
  }
  if (notes.next) {
    return {
      source: "side.from.notes",
      label: { text: notes.next },
      why: { key: "side.why.next" },
      action: { kind: "terminal" },
    };
  }
  if (unsaved && unsaved.changed > 0) {
    return {
      source: "side.from.repo",
      label: { key: "side.commit", n: unsaved.changed },
      why: { key: "side.why.commit" },
      action: { kind: "say", prompt: COMMIT_PROMPT },
    };
  }
  if (unsaved && unsaved.ahead > 0) {
    return {
      source: "side.from.repo",
      label: { key: "side.push", n: unsaved.ahead },
      why: { key: "side.why.push" },
      action: { kind: "say", prompt: PUSH_PROMPT },
    };
  }
  const untested = notes.untested[0];
  if (untested) {
    return {
      source: "side.from.untested",
      label: { text: untested },
      why: { key: "side.why.untested" },
      action: { kind: "terminal" },
    };
  }
  return {
    source: "side.from.nothing",
    label: { key: "side.pickMove" },
    why: { key: "side.why.nothing" },
    action: { kind: "moves" },
    calm: true,
  };
}

/** The steps worth listing: the latest two finished ones, then the open ones, at most `max`. */
export function standing(steps: NotesParts["steps"], max: number): NotesParts["steps"] {
  const done = steps.filter((s) => s.done).slice(-2);
  return [...done, ...steps.filter((s) => !s.done)].slice(0, max);
}
