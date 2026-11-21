import { previewAll } from "$lib/api";
import { ASSESS_AT_ONCE } from "$lib/constants";
import { field } from "$lib/stores/field.svelte";
import * as terminal from "$lib/terminal/api";
import type { AskReply } from "$lib/terminal/types";
import type { PastePart, ProjectView } from "$lib/types";

export const FIRST_RUN_STEPS = ["projects", "assess", "chatgpt"] as const;
export type FirstRunStep = (typeof FIRST_RUN_STEPS)[number];

/** One project's assessment: Claude's proposal, or why there is none. */
export interface Assessment {
  view: ProjectView;
  reply: AskReply | null;
  error: string | null;
}

/**
 * The first run, step by step. It lives in a store and not in the card, so an assessment that
 * takes minutes keeps running, and keeps its results, while the person looks at another screen.
 */
class FirstRun {
  step = $state<FirstRunStep>("projects");

  /** Found repos the person unticked: everything found is taken unless said otherwise. */
  left = $state<string[]>([]);
  adding = $state(false);

  assessments = $state<Assessment[]>([]);
  total = $state(0);
  finished = $state(0);

  /** The import file's text as envelopes with previews, and why it could not be read. */
  parts = $state<PastePart[]>([]);
  problem = $state<string | null>(null);
  importing = $state(false);
  imported = $state(false);

  get picked(): string[] {
    return field.candidates.map((c) => c.path).filter((path) => !this.left.includes(path));
  }

  toggle(path: string): void {
    this.left = this.left.includes(path)
      ? this.left.filter((p) => p !== path)
      : [...this.left, path];
  }

  go(step: FirstRunStep): void {
    this.step = step;
  }

  /** Makes the ticked repos projects, then moves on to reading them. */
  async addPicked(): Promise<void> {
    this.adding = true;
    await field.addCandidates(this.picked);
    this.adding = false;
    this.step = "assess";
  }

  /** Claude reads a folder, so only projects that have one on this Mac can be assessed. */
  get assessable(): ProjectView[] {
    return field.projects.filter((v) => v.project.localPath);
  }

  get assessing(): boolean {
    return this.finished < this.total;
  }

  /** The assessments that would change something and can be applied. */
  get applicable(): Assessment[] {
    return this.assessments.filter((a) => a.reply?.envelope && changesOf(a) > 0);
  }

  /** Assesses every project, a few at a time: each run takes a minute or two. */
  async assessAll(): Promise<void> {
    const queue = [...this.assessable];
    this.assessments = [];
    this.finished = 0;
    this.total = queue.length;
    const worker = async () => {
      for (let view = queue.shift(); view; view = queue.shift()) await this.assess(view);
    };
    await Promise.all(Array.from({ length: ASSESS_AT_ONCE }, worker));
  }

  private async assess(view: ProjectView): Promise<void> {
    const result = await terminal.ask(view.project.id, "assess", "").then(
      (reply): Assessment => ({ view, reply, error: reply.previewError }),
      (e: unknown): Assessment => ({ view, reply: null, error: String(e) }),
    );
    this.assessments.push(result);
    this.finished += 1;
  }

  dismiss(assessment: Assessment): void {
    this.assessments = this.assessments.filter(
      (a) => a.view.project.id !== assessment.view.project.id,
    );
  }

  async apply(assessment: Assessment): Promise<void> {
    const envelope = assessment.reply?.envelope;
    if (envelope && (await field.applyText(envelope))) this.dismiss(assessment);
  }

  async applyAll(): Promise<void> {
    for (const assessment of [...this.applicable]) await this.apply(assessment);
  }

  /** Reads the file ChatGPT wrote and previews what importing it would do. */
  async read(file: File): Promise<void> {
    this.imported = false;
    try {
      this.parts = await previewAll(await file.text());
      this.problem = null;
    } catch (e) {
      this.parts = [];
      this.problem = String(e);
    }
  }

  async importParts(): Promise<void> {
    this.importing = true;
    this.imported = await field.applyAll(this.parts.map((part) => part.envelope));
    this.importing = false;
    if (this.imported) this.parts = [];
  }
}

/** How many things an assessment would change. */
export const changesOf = (a: Assessment) => a.reply?.preview?.changes.length ?? 0;

export const firstRun = new FirstRun();
