import { ASSESS_AT_ONCE } from "$lib/constants";
import { field } from "$lib/stores/field.svelte";
import * as terminal from "$lib/terminal/api";
import type { AskReply } from "$lib/terminal/types";
import type { ProjectView } from "$lib/types";

/** One project's analysis: Claude's proposal, or why there is none. */
export interface Assessment {
  view: ProjectView;
  reply: AskReply | null;
  error: string | null;
}

/** The key an analysis is dismissed under in the config. */
const keyOf = (view: ProjectView) => `assess:${view.project.id}`;

/**
 * Claude reading every app at once. It lives in a store and not in the panel, so an analysis that
 * takes minutes keeps running, and keeps its results, while the person looks at another screen.
 */
class Assess {
  assessments = $state<Assessment[]>([]);
  total = $state(0);
  finished = $state(0);

  /**
   * The apps worth analyzing: Claude reads a folder, so only apps with one on this Mac, and never
   * one whose analysis the person already applied or dismissed.
   */
  get assessable(): ProjectView[] {
    return field.projects.filter((v) => v.project.localPath && !field.isDismissed(keyOf(v)));
  }

  get running(): boolean {
    return this.finished < this.total;
  }

  /** The analyses that would change something and can be applied. */
  get applicable(): Assessment[] {
    return this.assessments.filter((a) => a.reply?.envelope && changesOf(a) > 0);
  }

  /** Analyzes every app on offer, a few at a time: each run takes a minute or two. */
  async all(): Promise<void> {
    const queue = [...this.assessable];
    this.assessments = [];
    this.finished = 0;
    this.total = queue.length;
    const worker = async () => {
      for (let view = queue.shift(); view; view = queue.shift()) await this.one(view);
    };
    await Promise.all(Array.from({ length: ASSESS_AT_ONCE }, worker));
  }

  private async one(view: ProjectView): Promise<void> {
    const result = await terminal.ask(view.project.id, "assess", "").then(
      (reply): Assessment => ({ view, reply, error: reply.previewError }),
      (e: unknown): Assessment => ({ view, reply: null, error: String(e) }),
    );
    this.assessments.push(result);
    this.finished += 1;
  }

  /** Takes an analysis off the list for good: the app is not offered for analysis again. */
  async dismiss(assessment: Assessment): Promise<void> {
    this.assessments = this.assessments.filter(
      (a) => a.view.project.id !== assessment.view.project.id,
    );
    await field.dismiss(keyOf(assessment.view));
  }

  async apply(assessment: Assessment): Promise<void> {
    const envelope = assessment.reply?.envelope;
    if (envelope && (await field.applyText(envelope))) await this.dismiss(assessment);
  }

  async applyAll(): Promise<void> {
    for (const assessment of [...this.applicable]) await this.apply(assessment);
  }
}

/** How many things an analysis would change. */
export const changesOf = (a: Assessment) => a.reply?.preview?.changes.length ?? 0;

export const assess = new Assess();
