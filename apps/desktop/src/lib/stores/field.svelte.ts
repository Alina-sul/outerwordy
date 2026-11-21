import * as api from "$lib/api";
import { i18n } from "$lib/i18n/index.svelte";
import type {
  Candidate,
  Config,
  GhUser,
  Patch,
  Presence,
  Project,
  ProjectView,
  ReviewItem,
  Stage,
  SyncReport,
  Update,
} from "$lib/types";

export type View = "field" | "open" | "review" | "paste" | "list" | "settings" | "discover";

/** Everything the window shows, and the actions that change it. One write path: `patch`. */
class FieldStore {
  projects = $state<ProjectView[]>([]);
  warnings = $state<string[]>([]);
  config = $state<Config | null>(null);
  hasRemote = $state(false);
  me = $state<GhUser | null>(null);
  people = $state<GhUser[]>([]);
  candidates = $state<Candidate[]>([]);
  presence = $state<Presence[]>([]);
  /** `all`, or one login: only projects that person owns or collaborates on. */
  who = $state<string>("all");
  loading = $state(true);
  stage = $state<Stage>("now");
  view = $state<View>("field");
  openId = $state<string | null>(null);
  review = $state<ReviewItem[]>([]);
  toast = $state<string | null>(null);
  /** A newer release than this build, when GitHub has one. */
  update = $state<Update | null>(null);
  updating = $state(false);
  private toastTimer: ReturnType<typeof setTimeout> | null = null;

  /** The people filter applied. */
  get visible(): ProjectView[] {
    if (this.who === "all") return this.projects;
    return this.projects.filter(
      (p) => p.project.owner === this.who || p.project.collaborators.includes(this.who),
    );
  }

  byStage(stage: Stage): ProjectView[] {
    return this.visible
      .filter((p) => p.stage === stage)
      .sort((a, b) => lastTouch(b).localeCompare(lastTouch(a)));
  }

  counts(): Record<Stage, number> {
    const c: Record<Stage, number> = { now: 0, blocked: 0, ideas: 0, shelf: 0 };
    for (const p of this.visible) c[p.stage]++;
    return c;
  }

  get open(): ProjectView | null {
    return this.projects.find((p) => p.project.id === this.openId) ?? null;
  }

  async load(): Promise<void> {
    try {
      const f = await api.loadField();
      this.projects = f.projects;
      this.warnings = f.warnings;
      this.config = f.config;
      this.hasRemote = f.hasRemote;
      this.me = f.me ?? null;
      this.people = f.people;
      this.candidates = f.candidates;
      this.presence = f.presence;
      this.applyConfig(f.config);
      this.review = await api.loadReview();
    } catch (e) {
      this.say(String(e));
    } finally {
      this.loading = false;
    }
  }

  applyConfig(c: Config): void {
    i18n.set(c.lang);
    const root = document.documentElement;
    if (c.theme === "auto") root.removeAttribute("data-theme");
    else root.setAttribute("data-theme", c.theme);
    this.applyLook(c.textScale, c.contrast);
  }

  /** Text size and quiet-text brightness are fixed presets, set as attributes the CSS keys on. */
  applyLook(textScale: number, contrast: number): void {
    const root = document.documentElement;
    root.setAttribute("data-text", textScale >= 1.3 ? "l" : textScale >= 1.15 ? "m" : "s");
    root.setAttribute("data-quiet", contrast >= 80 ? "bright" : contrast >= 50 ? "normal" : "dim");
  }

  async saveConfig(c: Config): Promise<void> {
    try {
      this.config = await api.saveConfig(c);
      this.applyConfig(this.config);
      this.say(i18n.t("saved"));
    } catch (e) {
      this.say(String(e));
    }
  }

  /** Applies a patch to one project and swaps the fresh view in place. */
  async patch(id: string, patch: Patch): Promise<boolean> {
    try {
      const r = await api.patchProject(id, patch);
      this.swap(r.view);
      this.reportSync(r.sync);
      this.review = await api.loadReview();
      return true;
    } catch (e) {
      this.say(String(e));
      return false;
    }
  }

  async applyText(text: string): Promise<boolean> {
    try {
      const r = await api.applyText(text, "paste");
      this.swap(r.view);
      this.reportSync(r.sync);
      return true;
    } catch (e) {
      this.say(String(e));
      return false;
    }
  }

  /** Pulls plan numbers from GitHub (slow), then reloads so progress and creatures update. */
  async refreshGithub(): Promise<void> {
    try {
      const plans = await api.refreshGithub();
      if (Object.keys(plans).length) await this.load();
    } catch (e) {
      this.say(String(e));
    }
  }

  async replace(p: Project): Promise<boolean> {
    try {
      const r = await api.replaceProject(p);
      this.swap(r.view);
      this.reportSync(r.sync);
      return true;
    } catch (e) {
      this.say(String(e));
      return false;
    }
  }

  async addCandidate(path: string): Promise<void> {
    try {
      const r = await api.addCandidate(path);
      this.swap(r.view);
      this.candidates = this.candidates.filter((c) => c.path !== path);
      this.reportSync(r.sync);
      this.openProject(r.view.project.id);
    } catch (e) {
      this.say(String(e));
    }
  }

  async excludePath(path: string): Promise<void> {
    try {
      this.config = await api.excludePath(path);
      this.candidates = this.candidates.filter((c) => c.path !== path);
    } catch (e) {
      this.say(String(e));
    }
  }

  async archive(id: string): Promise<void> {
    try {
      const r = await api.archiveProject(id);
      this.projects = this.projects.filter((p) => p.project.id !== id);
      this.reportSync(r.sync);
      this.showField(this.stage);
    } catch (e) {
      this.say(String(e));
    }
  }

  async continueInTerminal(id: string, session?: string): Promise<void> {
    try {
      await api.continueInTerminal(id, session);
    } catch (e) {
      this.say(String(e));
    }
  }

  async sync(): Promise<void> {
    try {
      this.reportSync(await api.syncNow(), true);
      await this.load();
    } catch (e) {
      this.say(String(e));
    }
  }

  /** Quiet on failure: no release access is not worth interrupting anyone for. */
  async checkUpdate(): Promise<void> {
    try {
      this.update = await api.checkUpdate();
    } catch {
      this.update = null;
    }
  }

  /** Installs the release found by `checkUpdate`; the app restarts itself when it is in place. */
  async installUpdate(): Promise<void> {
    if (!this.update || this.updating) return;
    this.updating = true;
    try {
      await api.applyUpdate(this.update);
    } catch (e) {
      this.say(i18n.t("update.failed", { e: String(e) }));
    } finally {
      this.updating = false;
    }
  }

  private swap(v: ProjectView): void {
    const i = this.projects.findIndex((p) => p.project.id === v.project.id);
    if (i >= 0) this.projects[i] = v;
    else this.projects = [...this.projects, v];
  }

  private reportSync(s: SyncReport, loud = false): void {
    if (s.warnings.length) this.say(s.warnings[0]!);
    else if (loud) this.say(i18n.t("synced"));
  }

  showField(stage: Stage): void {
    this.stage = stage;
    this.view = "field";
    this.openId = null;
  }

  openProject(id: string): void {
    this.openId = id;
    this.view = "open";
  }

  show(view: View): void {
    this.view = view;
  }

  say(msg: string): void {
    this.toast = msg;
    if (this.toastTimer) clearTimeout(this.toastTimer);
    this.toastTimer = setTimeout(() => (this.toast = null), 3200);
  }
}

function lastTouch(p: ProjectView): string {
  return (
    [p.lastSessionAt, p.project.workedAt, p.project.touched?.at].filter(Boolean).sort().at(-1) ?? ""
  );
}

export const field = new FieldStore();
