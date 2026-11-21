// Browser mode: when the page runs outside Tauri (plain `pnpm dev`), the API serves this sample
// field so the UI can be worked on and screenshotted without the native shell. Nothing persists.

import { sigilPreview } from "./species";
import type {
  ApplyResult,
  Candidate,
  Config,
  Field,
  GhUser,
  Patch,
  Plan,
  Preview,
  Project,
  ProjectView,
  ReviewItem,
  SyncReport,
  Update,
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
  scanRoots: ["~/private-projects"],
  excludedPaths: [],
  updateRepo: "Alina-sul/outerwordy",
};

const people: GhUser[] = [
  { login: "Alina-sul", avatarUrl: "" },
  { login: "dorefraim-dev", avatarUrl: "" },
];

function project(p: Partial<Project> & Pick<Project, "id" | "title" | "domain">): Project {
  return {
    owner: "Alina-sul",
    collaborators: [],
    pinned: false,
    archived: false,
    decisions: [],
    resources: [],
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
    description:
      "A Mac app and CLI that holds every project we work on with ChatGPT and Claude. The data is a git repo; the app reads Claude sessions and local repos to know what is moving.",
    next: "Run the desktop app on real data and fix what looks wrong",
    workedAt: iso(0),
    localPath: "~/private-projects/outerwordy",
    repo: "Alina-sul/outerwordy",
    resources: [
      { label: "Design page", url: "https://claude.ai/artifact/4XLkTUANgk7zV2dqvE5G7X" },
      { label: "Data repo", path: "~/outerwordy-data" },
    ],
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
  }),
  project({
    id: "synth-lab",
    title: "SYNTH LAB",
    domain: "music",
    oneLiner: "LCXL3 remote script for Live 12",
    next: "Run inside Live and confirm LED feedback",
    waitingOn: "a free evening with the hardware",
    waitingSince: iso(23),
  }),
  project({
    id: "erel-image-perf",
    title: "Erel image perf",
    domain: "web",
    oneLiner: "Faster images on the Erel Antiques site",
    next: "Upload-time WebP variants served from GCS",
    workedAt: iso(19),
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

const plans: Record<string, Plan> = {
  outerwordy: { done: 2, total: 12, openPrs: 0, mergedPrs: 0 },
  partgeist: { done: 7, total: 12, openPrs: 2, mergedPrs: 18 },
  dorcula: { done: 11, total: 12, openPrs: 1, mergedPrs: 2 },
  "cv-expander": { done: 2, total: 10, openPrs: 0, mergedPrs: 0 },
  "synth-lab": { done: 6, total: 12, openPrs: 0, mergedPrs: 0 },
  "erel-image-perf": { done: 3, total: 10, openPrs: 0, mergedPrs: 4 },
};

let candidates: Candidate[] = [
  {
    path: "~/private-projects/agent-deck",
    name: "agent-deck",
    info: {
      path: "~/private-projects/agent-deck",
      branch: "main",
      lastCommitAt: iso(12),
      lastCommit: "Dark theme",
      slug: "Alina-sul/agent-deck",
      readme: "Desktop app for launching Claude agents and watching them work.",
      hasClaudeMd: true,
      hasPlan: true,
      commits: 43,
      dirty: false,
      suggestedDomain: "software",
    },
  },
  {
    path: "~/private-projects/music-production/petkeeper",
    name: "petkeeper",
    info: {
      path: "~/private-projects/music-production/petkeeper",
      branch: "main",
      lastCommitAt: iso(40),
      lastCommit: "Initial import",
      readme: "Desktop librarian for hardware synth presets and samples.",
      hasClaudeMd: false,
      hasPlan: false,
      commits: 8,
      dirty: true,
      suggestedDomain: "music",
    },
  },
];

function stageOf(p: Project): ProjectView["stage"] {
  if (p.shelvedAt) return "shelf";
  if (p.waitingOn) return "blocked";
  if (p.pinned || (p.workedAt && Date.now() - new Date(p.workedAt).getTime() < 7 * day))
    return "now";
  return "ideas";
}

function view(p: Project): ProjectView {
  const plan = plans[p.id];
  const progress = p.shelvedAt ? 1 : plan && plan.total ? plan.done / plan.total : 0;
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
    repo: p.localPath
      ? {
          path: p.localPath,
          branch: "main",
          lastCommitAt: p.workedAt,
          lastCommit: "Merge pull request #18 from feat/sidebar-resize",
          slug: p.repo,
          readme: p.oneLiner,
          hasClaudeMd: true,
          hasPlan: true,
          commits: 40,
          dirty: false,
          suggestedDomain: p.domain,
        }
      : undefined,
    plan,
    planSource: plan ? "github" : undefined,
    liveOthers: p.id === "partgeist" ? ["dorefraim-dev"] : [],
  };
}

const ok: SyncReport = { pulled: false, pushed: false, warnings: [] };

export const loadField = async (): Promise<Field> => ({
  projects: projects.filter((p) => !p.archived).map(view),
  warnings: [],
  config,
  hasRemote: true,
  me: people[0],
  people,
  candidates,
  presence: [{ login: "dorefraim-dev", at: iso(0), project: "partgeist", machine: "dor-mbp" }],
});
export const loadReview = async (): Promise<ReviewItem[]> => [
  { id: "synth-lab", kind: "stale-block", days: 23 },
];
export const saveConfig = async (c: Config): Promise<Config> => Object.assign(config, c);
export const syncNow = async (): Promise<SyncReport> => ok;
export const continueInTerminal = async (): Promise<void> => {};
export const refreshGithub = async (): Promise<Record<string, Plan>> => plans;
export const reveal = async (): Promise<void> => {};
export const excludePath = async (path: string): Promise<Config> => {
  candidates = candidates.filter((c) => c.path !== path);
  config.excludedPaths = [...config.excludedPaths, path];
  return config;
};
export const addCandidate = async (path: string): Promise<ApplyResult> => {
  const c = candidates.find((x) => x.path === path)!;
  candidates = candidates.filter((x) => x.path !== path);
  return {
    view: view(
      merge(c.name.toLowerCase(), {
        title: c.name,
        domain: c.info.suggestedDomain,
        description: c.info.readme,
        repo: c.info.slug,
        localPath: c.path,
      }),
    ),
    sync: ok,
  };
};

function merge(id: string, patch: Patch, replace = false): Project {
  const i = projects.findIndex((p) => p.id === id);
  const base = i >= 0 && !replace ? projects[i]! : project({ id, title: id, domain: "software" });
  const { stage, ...rest } = patch;
  const next: Project = { ...base };
  const bag = next as unknown as Record<string, unknown>;
  for (const [k, v] of Object.entries(rest)) {
    if (v === null) delete bag[k];
    else bag[k] = v;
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
  const bag = before as unknown as Record<string, unknown> | undefined;
  const changes = Object.keys(patch).map((k) => ({
    field: k,
    before: bag ? String(bag[k] ?? "") || undefined : undefined,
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
  return { view: view(merge(id, patch, env.op === "replace")), sync: ok };
};

export const appVersion = async (): Promise<string> => "0.0.0-browser";
/** `#update=1` in browser mode shows the update button, for looking at it. */
export const checkUpdate = async (): Promise<Update | null> =>
  location.hash.includes("update=1")
    ? { tag: "v9.9.9", version: "9.9.9", notes: "Sample release notes.", url: "" }
    : null;
export const applyUpdate = async (): Promise<void> => {};
