import * as api from "$lib/api";
import { ASSESS_AT_ONCE, BONUS_SIZE, BUDGET_CAPS, DEFAULT_BUDGET } from "$lib/constants";
import { i18n } from "$lib/i18n/index.svelte";
import { openMoves, resolveRun, type RunStop } from "$lib/moves";
import { field } from "$lib/stores/field.svelte";
import * as terminal from "$lib/terminal/api";
import type { Budget, DayRun, MoveRef, ProjectView, Suggestion } from "$lib/types";

/** A project offered for today, with the reason the core gave. */
export interface Offer {
  view: ProjectView;
  suggestion: Suggestion;
}

/** Planning today and changing today's run. The run itself is built and stored by the core. */
class DayStore {
  /** The time preset chosen while planning; until then the last run's, else the default. */
  private chosenBudget = $state<Budget | null>(null);
  /** Project ids ticked by hand; `null` means "what the core pre-picked". */
  private chosen = $state<string[] | null>(null);
  /** Claude drafting the picked projects' moves: how many of how many are done. */
  drafted = $state(0);
  drafting = $state(0);

  /** My run for today as the core stored it. */
  get run(): DayRun | null {
    return field.today?.me.run ?? null;
  }

  /** The run's moves, looked up in the field. */
  get stops(): RunStop[] {
    return resolveRun(this.run, field.projects);
  }

  /** True until today has a run with something in it. */
  get planning(): boolean {
    return this.stops.length === 0;
  }

  get budget(): Budget {
    return this.chosenBudget ?? this.run?.budget ?? DEFAULT_BUDGET;
  }

  /** The projects the core suggests, best first, that are still on the field. */
  get offered(): Offer[] {
    return (field.today?.suggestions ?? []).flatMap((suggestion) => {
      const view = field.find(suggestion.id);
      return view ? [{ view, suggestion }] : [];
    });
  }

  /** Picked project ids, in the order the core ranked them. */
  get picks(): string[] {
    const all = this.offered;
    const on = this.chosen;
    return all
      .filter((c) => (on ? on.includes(c.view.project.id) : c.suggestion.picked))
      .map((c) => c.view.project.id);
  }

  /** Whether a project can be picked at all today. */
  offers(id: string): boolean {
    return this.offered.some((c) => c.view.project.id === id);
  }

  setBudget(budget: Budget): void {
    this.chosenBudget = budget;
  }

  /** Ticks or unticks a project for today. */
  toggle(id: string): void {
    const now = this.picks;
    this.chosen = now.includes(id) ? now.filter((x) => x !== id) : [...now, id];
  }

  /** Builds today's run from the ticked projects. */
  async build(): Promise<void> {
    if (!this.picks.length) {
      field.say(i18n.t("today.pickOne"));
      return;
    }
    await this.plan();
  }

  /**
   * Claude plans the day: for each picked project it reads the project and adds the moves worth
   * doing today, which are applied, and then the run is built from them.
   */
  async planWithClaude(): Promise<void> {
    if (!this.picks.length) {
      field.say(i18n.t("today.pickOne"));
      return;
    }
    const queue = [...this.picks];
    const brief = i18n.t("today.claude.brief", { n: BUDGET_CAPS[this.budget] });
    this.drafted = 0;
    this.drafting = queue.length;
    const worker = async () => {
      for (let id = queue.shift(); id; id = queue.shift()) {
        const reply = await terminal.ask(id, "moves", brief).catch(() => null);
        if (reply?.envelope) await field.applyText(reply.envelope);
        this.drafted += 1;
      }
    };
    await Promise.all(Array.from({ length: ASSESS_AT_ONCE }, worker));
    this.drafting = 0;
    await this.plan();
  }

  /** "Skip, pick for me": builds the run from what the core pre-picked. */
  async pickForMe(): Promise<void> {
    this.chosen = null;
    if (await this.plan()) field.say(i18n.t("today.pickedForYou"));
  }

  /** "Change the plan": forgets today's run and keeps its projects ticked. */
  async replan(): Promise<void> {
    const projects = this.run?.projects ?? null;
    await this.write(async () => {
      await api.clearDay();
      field.setMyRun(null);
      this.chosen = projects;
    });
  }

  /** "Not today": takes one move out of the run; it keeps its place in the project. */
  async skip(stop: RunStop): Promise<void> {
    const rest = this.refs().filter(
      (r) => !(r.project === stop.view.project.id && r.id === stop.move.id),
    );
    if (await this.setRun(rest)) field.say(i18n.t("run.skipped"));
  }

  /** Appends one small open move to a cleared run, from the run's own projects first. */
  async bonus(): Promise<void> {
    const taken = this.refs();
    const inRun = (project: string, id: string) =>
      taken.some((r) => r.project === project && r.id === id);
    const mine = this.run?.projects ?? [];
    const ordered = [...field.projects].sort(
      (a, b) => Number(mine.includes(b.project.id)) - Number(mine.includes(a.project.id)),
    );
    for (const view of ordered) {
      if (view.stage === "shelf") continue;
      const move = openMoves(view, field.login).find(
        (m) => m.size === BONUS_SIZE && !inRun(view.project.id, m.id),
      );
      if (!move) continue;
      if (await this.setRun([...taken, { project: view.project.id, id: move.id }]))
        field.say(i18n.t("run.bonus.added"));
      return;
    }
    field.say(i18n.t("run.bonus.none"));
  }

  private refs(): MoveRef[] {
    return this.run?.moves ?? [];
  }

  /** Asks the core for a run. False when nothing was built, which it has already said why. */
  private async plan(): Promise<boolean> {
    let built = false;
    await this.write(async () => {
      const run = await api.planDay(this.budget, this.picks);
      field.setMyRun(run);
      built = run.moves.length > 0;
      if (!built) field.say(i18n.t("today.noMoves"));
    });
    return built;
  }

  private setRun(moves: MoveRef[]): Promise<boolean> {
    return this.write(async () => field.setMyRun(await api.setRun(moves)));
  }

  /** Runs one change to the day; a failure becomes a toast, as every other write does. */
  private async write(change: () => Promise<void>): Promise<boolean> {
    try {
      await change();
      return true;
    } catch (e) {
      field.say(String(e));
      return false;
    }
  }
}

export const day = new DayStore();
