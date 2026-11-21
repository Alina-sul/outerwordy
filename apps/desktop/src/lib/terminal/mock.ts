// Browser mode: an imitation of the terminal layer, so `pnpm dev` in a plain browser can show
// session tabs, states and the Tell Claude card. It echoes typing; nothing runs.

import type { TermHandlers } from "./api";
import type { AskMode, AskReply, DigestKind, StartOptions, Term, TermKind } from "./types";

const encoder = new TextEncoder();
const attached = new Map<string, TermHandlers>();
let listener: ((terms: Term[]) => void) | null = null;
let counter = 0;

const terms: Term[] = [
  {
    id: "mock-claude-1",
    project: "partgeist",
    kind: "claude",
    cwd: "~/private-projects/with-dor/partgeist",
    createdAt: new Date().toISOString(),
    alive: true,
    state: {
      term: "mock-claude-1",
      activity: "needs",
      need: { kind: "plan", text: "" },
      tool: null,
      contextTokens: 86_000,
      todos: [
        { text: "Make used_for optional in the model", done: true },
        { text: "Migrate existing rows", done: false },
      ],
      at: new Date().toISOString(),
    },
  },
  {
    id: "mock-claude-2",
    project: "outerwordy",
    kind: "claude",
    cwd: "~/private-projects/with-dor/outerwordy",
    createdAt: new Date().toISOString(),
    alive: true,
    state: {
      term: "mock-claude-2",
      activity: "running",
      need: null,
      tool: "Edit",
      contextTokens: 148_000,
      todos: [],
      at: new Date().toISOString(),
    },
  },
];

function changed(): void {
  listener?.(terms.map((t) => ({ ...t })));
}

export const termList = async (): Promise<Term[]> => terms.map((t) => ({ ...t }));

export async function termStart(
  project: string,
  kind: TermKind,
  options: StartOptions,
): Promise<Term> {
  const id = options.resume ?? `mock-${kind}-${++counter + 2}`;
  const existing = terms.find((t) => t.id === id);
  if (existing) return { ...existing };
  const term: Term = {
    id,
    project,
    kind,
    cwd: `~/${project}`,
    createdAt: new Date().toISOString(),
    moveId: options.moveId,
    alive: true,
    state:
      kind === "claude"
        ? {
            term: id,
            activity: options.prompt ? "running" : "idle",
            need: null,
            tool: null,
            contextTokens: 12_000,
            todos: [],
            at: new Date().toISOString(),
          }
        : null,
  };
  terms.push(term);
  changed();
  return { ...term };
}

export async function termAttach(id: string, handlers: TermHandlers): Promise<void> {
  attached.set(id, handlers);
  const term = terms.find((t) => t.id === id);
  const banner =
    term?.kind === "shell"
      ? "browser preview: a shell would run here\r\n$ "
      : "browser preview: Claude Code would run here\r\n> ";
  handlers.onOutput(encoder.encode(banner));
}

export async function termWrite(id: string, data: string): Promise<void> {
  attached.get(id)?.onOutput(encoder.encode(data.replace(/\r/g, "\r\n")));
}

export async function termDetach(id: string): Promise<void> {
  attached.delete(id);
}

export async function termEnd(id: string): Promise<void> {
  attached.delete(id);
  const index = terms.findIndex((t) => t.id === id);
  if (index >= 0) terms.splice(index, 1);
  changed();
}

export async function ask(project: string, mode: AskMode, text: string): Promise<AskReply> {
  await new Promise((resolve) => setTimeout(resolve, 900));
  if (mode === "ask") {
    return {
      text: "Browser preview: Claude's short answer would appear here.",
      sessionId: "mock-ask-session",
      envelope: null,
      preview: null,
      previewError: null,
    };
  }
  const envelope = JSON.stringify({
    schema: "outerwordy/v1",
    op: "upsert",
    project: { id: project, moves: [{ text, size: "S", kind: "claude" }] },
  });
  return {
    text: "Browser preview: added it as one small move.",
    sessionId: "mock-ask-session",
    envelope,
    preview: null,
    previewError: null,
  };
}

export async function digest(kind: DigestKind): Promise<string> {
  await new Promise((resolve) => setTimeout(resolve, 700));
  return kind === "summarize"
    ? "• used_for הפך לשדה אופציונלי במודל\n• המיגרציה לשורות קיימות עוד לא רצה\n• הבדיקות עוברות\n→ לאשר את התוכנית כדי שהמיגרציה תרוץ"
    : "Claude מציע לשנות את מבנה הנתונים כך שפריטים פשוטים לא יחייבו למלא למה הם משמשים. זה חוסך הקלדה, אבל צריך לעדכן את השורות שכבר קיימות.\n• לאשר: המיגרציה רצה עכשיו (מומלץ)\n• לדחות: נשארים עם השדה כחובה\n→ לאשר או לדחות את התוכנית";
}

export async function onSessions(handler: (terms: Term[]) => void): Promise<() => void> {
  listener = handler;
  return () => {
    listener = null;
  };
}
