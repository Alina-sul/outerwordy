import * as api from "$lib/terminal/api";
import { COMPACT_COMMAND, KEY_ENTER } from "$lib/terminal/constants";
import type { StartOptions, Term, TermKind } from "$lib/terminal/types";
import type { Move } from "$lib/types";

/** Activity ranks for picking the session that most deserves the screen. */
const URGENCY = { needs: 0, running: 1, idle: 2, ended: 3 } as const;

/** The terminals this Mac has open and what each Claude session is doing. */
class TermStore {
  list = $state<Term[]>([]);
  /** The last failure, for the caller to show; cleared by the next success. */
  error = $state<string | null>(null);
  /** The session each project's Session tab was last pointed at. */
  private chosen = $state<Record<string, string>>({});
  private stop: (() => void) | null = null;

  /** Loads the list and keeps it current. Safe to call again; it listens only once. */
  async watch(): Promise<void> {
    await this.load();
    this.stop ??= await api.onSessions((terms) => (this.list = terms));
  }

  async load(): Promise<void> {
    await this.attempt(async () => {
      this.list = await api.termList();
    });
  }

  forProject(project: string): Term[] {
    return this.list.filter((t) => t.project === project);
  }

  byId(id: string | null): Term | null {
    return this.list.find((t) => t.id === id) ?? null;
  }

  /** Claude sessions stopped on something only the person can give. */
  get needing(): Term[] {
    return this.list.filter((t) => t.state?.activity === "needs");
  }

  /** The session of a project to show first: one that needs an answer, then a running one. */
  best(project: string): Term | null {
    const rank = (t: Term) => URGENCY[t.state?.activity ?? "idle"];
    return [...this.forProject(project)].sort((a, b) => rank(a) - rank(b))[0] ?? null;
  }

  /** Puts one of a project's sessions on its Session tab. */
  select(project: string, id: string): void {
    this.chosen[project] = id;
  }

  /** The session a project's Session tab shows: the one chosen, else the most urgent one. */
  shown(project: string): Term | null {
    const chosen = this.byId(this.chosen[project] ?? null);
    return chosen?.project === project ? chosen : this.best(project);
  }

  /**
   * Hands a move to Claude: an idle session of the project gets it typed in, otherwise a new
   * session starts with it as its first message. Returns the session, selected, or `null`.
   */
  async begin(project: string, move: Move): Promise<Term | null> {
    const idle = this.forProject(project).find(
      (t) => t.kind === "claude" && t.alive && t.state?.activity === "idle",
    );
    if (idle) await this.say(idle.id, move.text);
    const term =
      idle ?? (await this.start(project, "claude", { prompt: move.text, moveId: move.id }));
    if (term) this.select(project, term.id);
    return term;
  }

  /** Starts a session, shows it, and returns it; `null` when it could not start (see `error`). */
  async open(project: string, kind: TermKind, options: StartOptions = {}): Promise<Term | null> {
    const term = await this.start(project, kind, options);
    if (term) this.select(project, term.id);
    return term;
  }

  /** Starts a session and returns it, or `null` when it could not start (see `error`). */
  async start(project: string, kind: TermKind, options: StartOptions = {}): Promise<Term | null> {
    return this.attempt(async () => {
      const term = await api.termStart(project, kind, options);
      if (!this.byId(term.id)) this.list = [...this.list, term];
      return term;
    });
  }

  /** Ends a session's program and forgets it. */
  async end(id: string): Promise<void> {
    await this.attempt(async () => {
      await api.termEnd(id);
      this.list = this.list.filter((t) => t.id !== id);
    });
  }

  /** Types text into a session and presses Enter, whether or not it is on screen. */
  async say(id: string, text: string): Promise<void> {
    await this.attempt(() => api.termWrite(id, text + KEY_ENTER));
  }

  /** Sends keys as they are: Enter to accept, Escape to interrupt. */
  async press(id: string, keys: string): Promise<void> {
    await this.attempt(() => api.termWrite(id, keys));
  }

  async compact(id: string): Promise<void> {
    await this.attempt(() => api.termWrite(id, COMPACT_COMMAND));
  }

  private async attempt<T>(work: () => Promise<T>): Promise<T | null> {
    try {
      const result = await work();
      this.error = null;
      return result;
    } catch (e) {
      this.error = String(e);
      return null;
    }
  }
}

export const terms = new TermStore();
