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

export interface Resource {
  label: string;
  url?: string;
  path?: string;
}

export interface Plan {
  done: number;
  total: number;
  openPrs: number;
  mergedPrs: number;
}

export interface RepoInfo {
  path: string;
  branch?: string;
  lastCommitAt?: string;
  lastCommit?: string;
  slug?: string;
  readme?: string;
  hasClaudeMd: boolean;
  hasPlan: boolean;
  planMd?: Plan;
  commits: number;
  dirty: boolean;
  suggestedDomain: Domain;
}

export interface Candidate {
  path: string;
  name: string;
  info: RepoInfo;
}

export interface GhUser {
  login: string;
  avatarUrl: string;
}

export interface Presence {
  login: string;
  at: string;
  project?: string;
  machine: string;
}

export interface Project {
  id: string;
  title: string;
  oneLiner?: string;
  description?: string;
  domain: Domain;
  owner: string;
  collaborators: string[];
  next?: string;
  waitingOn?: string;
  waitingSince?: string;
  shelvedAt?: string;
  pinned: boolean;
  archived: boolean;
  decisions: Decision[];
  repo?: string;
  localPath?: string;
  resources: Resource[];
  tags: string[];
  effort?: string;
  workedAt?: string;
  plan?: Plan;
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
  repo?: RepoInfo;
  plan?: Plan;
  planSource?: "github" | "plan.md" | "record";
  liveOthers: string[];
}

export interface Config {
  dataDir: string;
  user: string;
  lang: Lang;
  terminal: Terminal;
  theme: Theme;
  textScale: number;
  contrast: number;
  scanRoots: string[];
  excludedPaths: string[];
  updateRepo: string;
}

/** A newer release on GitHub than the running build. */
export interface Update {
  tag: string;
  version: string;
  notes: string;
  url: string;
}

export interface Field {
  projects: ProjectView[];
  warnings: string[];
  config: Config;
  hasRemote: boolean;
  me?: GhUser;
  people: GhUser[];
  candidates: Candidate[];
  presence: Presence[];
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
export type Op = "upsert" | "archive" | "replace";
