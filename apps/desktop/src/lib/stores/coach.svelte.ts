import { invoke } from "@tauri-apps/api/core";
import { promptFor } from "$lib/coach/prompts";
import type { Finding } from "$lib/coach/types";
import { field } from "./field.svelte";
import { nav } from "./nav.svelte";
import { terms } from "./terms.svelte";

const native = "__TAURI_INTERNALS__" in window;
/** "Not now" hides a suggestion for a week; accepting one hides it while its session works. */
const SNOOZE_MS = 7 * 24 * 60 * 60 * 1000;
const STORAGE_KEY = "ow.coach.snoozed";
/** The shared config repo, where a rule or a skill for every project is written. */
const SHARED_CONFIG_ID = /claude-infra/;

/** What a plain browser shows, so the screen can be looked at without the shell. */
const PREVIEW: Finding[] = [
  {
    id: "keep-what-works",
    kind: "rule",
    project: null,
    sessions: 136,
    examples: ["add a mute button, preserve existing functionality", "don't break the mixer"],
  },
  {
    id: "hardware-steps",
    kind: "skill",
    project: null,
    sessions: 22,
    examples: ["the card is in", "i flashed it, still no sound"],
  },
  {
    id: "claude-md:partgeist",
    kind: "claudeMd",
    project: "partgeist",
    sessions: 0,
    examples: [],
  },
];

function loadSnoozed(): Record<string, number> {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) ?? "{}") as Record<string, number>;
  } catch {
    return {};
  }
}

/** The Coach: what on this Mac is worth setting up in Claude, and the button that does it. */
class CoachStore {
  findings = $state<Finding[]>([]);
  error = $state<string | null>(null);
  /** When each hidden suggestion may come back, by finding id. */
  private snoozed = $state<Record<string, number>>(loadSnoozed());

  /** Scans again. Cheap: it reads the prompt history and looks for a file per project. */
  async load(): Promise<void> {
    try {
      this.findings = native ? await invoke<Finding[]>("coach_scan") : PREVIEW;
      this.error = null;
    } catch (e) {
      this.error = String(e);
    }
  }

  /** The suggestions on offer right now. */
  get open(): Finding[] {
    const now = Date.now();
    return this.findings.filter((f) => (this.snoozed[f.id] ?? 0) < now && !field.isDismissed(f.id));
  }

  /** "Not now": the suggestion comes back in a week if it still applies. */
  snooze(id: string): void {
    this.snoozed = { ...this.snoozed, [id]: Date.now() + SNOOZE_MS };
    try {
      localStorage.setItem(STORAGE_KEY, JSON.stringify(this.snoozed));
    } catch {
      // Without storage the suggestion returns with the next window.
    }
  }

  /** "Never": the suggestion is not offered again, on this Mac, after any restart. */
  dismiss(id: string): Promise<void> {
    return field.dismiss(id);
  }

  /** The project a finding's session runs in: its own, or the shared config for a habit. */
  private hostOf(finding: Finding): string | null {
    if (finding.project) return finding.project;
    const withFolder = field.projects.filter((p) => p.project.localPath);
    const shared = withFolder.find((p) => SHARED_CONFIG_ID.test(p.project.id));
    return (shared ?? withFolder[0])?.project.id ?? null;
  }

  /**
   * Carries a suggestion out: a Claude session starts with the instruction and comes to the
   * screen. Returns false when it could not start (`terms.error` says why).
   */
  async create(finding: Finding): Promise<boolean> {
    const host = this.hostOf(finding);
    if (!host) return false;
    const term = await terms.start(host, "claude", { prompt: promptFor(finding, terms.list) });
    if (!term) return false;
    this.snooze(finding.id);
    terms.focus(term.id);
    nav.go("sessions");
    return true;
  }
}

export const coach = new CoachStore();
