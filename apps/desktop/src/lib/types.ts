// Hand-mirrored from crates/core. Keep in step when the Rust model changes.

export type Domain =
  "software" | "music" | "electronics" | "web" | "hardware" | "design" | "learning";
export const DOMAINS: Domain[] = [
  "software",
  "music",
  "electronics",
  "web",
  "hardware",
  "design",
  "learning",
];

export type Stage = "now" | "blocked" | "ideas" | "shelf";
export const STAGES: Stage[] = ["now", "blocked", "ideas", "shelf"];

export type Terminal = "terminal" | "iterm" | "ghostty";
export type Lang = "en" | "he";
export type Theme = "auto" | "dark" | "light";

export interface Cell {
  x: number;
  y: number;
  eye: boolean;
}

export interface Decision {
  date: string;
  text: string;
  by: string;
}

export interface Link {
  label: string;
  url: string;
}

export interface Project {
  id: string;
  title: string;
  oneLiner?: string;
  domain: Domain;
  owner: string;
  collaborators: string[];
  next?: string;
  waitingOn?: string;
  waitingSince?: string;
  shelvedAt?: string;
  pinned: boolean;
  archived: boolean;
  questions: string[];
  decisions: Decision[];
  repo?: string;
  localPath?: string;
  links: Link[];
  tags: string[];
  effort?: string;
  workedAt?: string;
  plan?: { done: number; total: number };
  touched?: { at: string; by: string; via: string };
}

export interface Session {
  id: string;
  cwd: string;
  title?: string;
  lastAt: string;
  running: boolean;
}

export interface ProjectView {
  project: Project;
  stage: Stage;
  progress: number;
  cells: Cell[];
  sessions: Session[];
  live: boolean;
  lastSessionAt?: string;
}

export interface Config {
  dataDir: string;
  user: string;
  lang: Lang;
  terminal: Terminal;
  theme: Theme;
  textScale: number;
  contrast: number;
}

export interface Field {
  projects: ProjectView[];
  warnings: string[];
  config: Config;
  hasRemote: boolean;
}

export interface Change {
  field: string;
  before?: string;
  after?: string;
}

export interface Preview {
  id: string;
  creates: boolean;
  changes: Change[];
  project: Project;
}

export interface SyncReport {
  pulled: boolean;
  committed?: string;
  pushed: boolean;
  warnings: string[];
}

export interface ApplyResult {
  view: ProjectView;
  sync: SyncReport;
}

export type ReviewKind = "stale-block" | "no-next" | "slipped";

export interface ReviewItem {
  id: string;
  kind: ReviewKind;
  days: number;
}

/** Fields a patch may carry; `null` clears one. `stage` is a hint the core translates into facts. */
export type Patch = { [K in keyof Omit<Project, "id">]?: Project[K] | null } & { stage?: Stage };
