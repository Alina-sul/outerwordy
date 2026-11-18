// Browser mode: when the page runs outside Tauri (plain `pnpm dev`), the API serves this sample
// field so the UI can be worked on and screenshotted without the native shell. Nothing persists.

import { sigilPreview } from "./species";
import type {
  ApplyResult,
  Config,
  Field,
  Patch,
  Preview,
  Project,
  ProjectView,
  ReviewItem,
  SyncReport,
} from "./types";

const day = 86_400_000;
const iso = (daysAgo: number) => new Date(Date.now() - daysAgo * day).toISOString();

const config: Config = {
  dataDir: "~/outerwordy-data",
  user: "Alina-sul",
  lang: "en",
  terminal: "terminal",
  theme: "auto",
  textScale: 1,
  contrast: 60,
};

function project(p: Partial<Project> & Pick<Project, "id" | "title" | "domain">): Project {
  return {
    owner: "Alina-sul",
    collaborators: [],
    pinned: false,
    archived: false,
    questions: [],
    decisions: [],
    links: [],
    tags: [],
    ...p,
  };
}

const projects: Project[] = [
  project({
    id: "outerwordy",
    title: "Outerwordy",
    domain: "software",
    collaborators: ["dorefraim-dev"],
    oneLiner: "The map screen for everything we build",
    next: "Run the desktop app on real data and fix what looks wrong",
    workedAt: iso(0),
    localPath: "~/private-projects/outerwordy",
    repo: "Alina-sul/outerwordy",
    plan: { done: 2, total: 12 },
    decisions: [{ date: "2026-11-17", text: "Four stages, two derived", by: "claude" }],
  }),
  project({
    id: "partgeist",
    title: "Partgeist",
    domain: "software",
    collaborators: ["dorefraim-dev"],
    oneLiner: "Claude-powered catalogue of the parts bin",
    next: "Pick the next task from the plan",
    workedAt: iso(1),
    localPath: "~/private-projects/partgeist",
    repo: "Alina-sul/partgeist",
    plan: { done: 7, total: 12 },
    questions: ["Sketch pane: native canvas or web?"],
  }),
  project({
    id: "dorcula",
    title: "Dorcula",
    domain: "music",
    owner: "dorefraim-dev",
    collaborators: ["Alina-sul"],
    oneLiner: "LXR drum synth engine for the Deluge",
    next: "Flash the .bin and record a first kit",
    workedAt: iso(3),
    plan: { done: 11, total: 12 },
  }),
  project({
    id: "cv-expander",
    title: "CV expander",
    domain: "electronics",
    owner: "dorefraim-dev",
    oneLiner: "8-channel CV/gate expander",
    next: "Order the DAC and op-amps",
    waitingOn: "parts order",
    waitingSince: iso(5),
    plan: { done: 2, total: 10 },
  }),
  project({
    id: "synth-lab",
    title: "SYNTH LAB",
    domain: "music",
    oneLiner: "LCXL3 remote script for Live 12",
    next: "Run inside Live and confirm LED feedback",
    waitingOn: "a free evening with the hardware",
    waitingSince: iso(23),
    plan: { done: 6, total: 12 },
  }),
  project({
    id: "erel-image-perf",
    title: "Erel image perf",
    domain: "web",
    oneLiner: "Faster images on the Erel Antiques site",
    next: "Upload-time WebP variants served from GCS",
    workedAt: iso(19),
    plan: { done: 3, total: 10 },
  }),
  project({
    id: "cymatik",
    title: "cymatik",
    domain: "software",
    oneLiner: "Native Rust synth and visualizer",
  }),
  project({
    id: "eurorack-case",
    title: "Eurorack case",
    domain: "electronics",
    oneLiner: "Powered 104hp case, wood sides",
  }),
  project({
    id: "deluge-skins",
    title: "Deluge skins",
    domain: "design",
    oneLiner: "Pixel-art OLED themes for the Deluge",
  }),
  project({
    id: "kicad-deep-dive",
    title: "KiCad deep dive",
    domain: "learning",
    oneLiner: "Four-layer boards and impedance control",
  }),
  project({
    id: "cable-tray",
    title: "Cable tray",
    domain: "hardware",
    oneLiner: "Under-desk tray, 3D printed clips",
  }),
  project({
    id: "kitsmith",
    title: "kitsmith",
    domain: "music",
    oneLiner: "Smart dashboard for the Analog Rytm",
    shelvedAt: "2026-09-13",
  }),
  project({
    id: "shift-cipher",
    title: "Shift cipher tool",
    domain: "learning",
    shelvedAt: "2025-10-28",
  }),
];

function stageOf(p: Project): ProjectView["stage"] {
  if (p.shelvedAt) return "shelf";
  if (p.waitingOn) return "blocked";
  if (p.pinned || (p.workedAt && Date.now() - new Date(p.workedAt).getTime() < 7 * day))
    return "now";
  return "ideas";
}

function view(p: Project): ProjectView {
  const progress = p.shelvedAt ? 1 : p.plan && p.plan.total ? p.plan.done / p.plan.total : 0;
  const live = p.id === "outerwordy";
  return {
    project: p,
    stage: stageOf(p),
    progress,
    cells: sigilPreview(p.domain, p.id),
    live,
    lastSessionAt: p.workedAt,
    sessions: p.localPath
      ? [
          {
            id: "a81f2c9d-0000-4000-8000-00000000002c",
            cwd: p.localPath,
            title: "Implementing the next step",
            lastAt: p.workedAt ?? iso(2),
            running: live,
          },
        ]
      : [],
  };
}

const ok: SyncReport = { pulled: false, pushed: false, warnings: [] };

export const loadField = async (): Promise<Field> => ({
  projects: projects.map(view),
  warnings: [],
  config,
  hasRemote: false,
});
export const loadReview = async (): Promise<ReviewItem[]> => [
  { id: "synth-lab", kind: "stale-block", days: 23 },
];
export const saveConfig = async (c: Config): Promise<Config> => Object.assign(config, c);
export const syncNow = async (): Promise<SyncReport> => ok;
export const continueInTerminal = async (): Promise<void> => {};

function merge(id: string, patch: Patch): Project {
  const i = projects.findIndex((p) => p.id === id);
  const base = i >= 0 ? projects[i]! : project({ id, title: id, domain: "software" });
  const { stage, ...rest } = patch;
  const next: Project = { ...base };
  for (const [k, v] of Object.entries(rest)) {
    if (v === null) delete (next as unknown as Record<string, unknown>)[k];
    else (next as unknown as Record<string, unknown>)[k] = v;
  }
  if (stage === "now") {
    next.workedAt = iso(0);
    delete next.waitingOn;
  }
  if (stage === "ideas") {
    delete next.waitingOn;
    next.pinned = false;
  }
  if (stage === "shelf") {
    next.shelvedAt = iso(0).slice(0, 10);
    delete next.waitingOn;
  }
  if (i >= 0) projects[i] = next;
  else projects.push(next);
  return next;
}

export const previewText = async (text: string): Promise<Preview> => {
  const env = JSON.parse(text) as { project: { id: string } & Patch };
  const { id, ...patch } = env.project;
  const before = projects.find((p) => p.id === id);
  const changes = Object.keys(patch).map((k) => ({
    field: k,
    before: before
      ? String((before as unknown as Record<string, unknown>)[k] ?? "") || undefined
      : undefined,
    after: String((patch as Record<string, unknown>)[k]),
  }));
  return {
    id,
    creates: !before,
    changes,
    project: before ?? project({ id, title: id, domain: "software" }),
  };
};

export const applyText = async (text: string): Promise<ApplyResult> => {
  const env = JSON.parse(text) as { op: string; project: { id: string } & Patch };
  const { id, ...patch } = env.project;
  if (env.op === "archive") patch.archived = true;
  return { view: view(merge(id, patch)), sync: ok };
};
