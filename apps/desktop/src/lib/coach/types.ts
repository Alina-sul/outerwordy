// Hand-mirrored from crates/core/src/coach.rs. Keep in step when the Rust side changes.

/** What a finding would create: a project's CLAUDE.md, a shared rule, or a shared skill. */
export type FindingKind = "claudeMd" | "rule" | "skill";

/** The habits the core looks for in the prompt history, by id. */
export type HabitId =
  | "keep-what-works"
  | "inspect-first"
  | "extend-not-rebuild"
  | "explain-simply"
  | "hardware-steps"
  | "check-before-done";

/** One thing the Coach found that is worth setting up. */
export interface Finding {
  /** A habit's id, or `claude-md:<project>`. */
  id: string;
  kind: FindingKind;
  /** The project it is about; `null` for a habit that spans projects. */
  project: string | null;
  /** Sessions that carried the instruction; 0 for a missing file. */
  sessions: number;
  /** A few of the person's own prompts that carried it, shortened. */
  examples: string[];
}
