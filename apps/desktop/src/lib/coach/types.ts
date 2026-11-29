// Hand-mirrored from crates/core/src/coach.rs. Keep in step when the Rust side changes.

/**
 * What a finding would create: a project's CLAUDE.md, a shared rule, a shared skill, subagents,
 * or a supervisor session over an app's open sessions.
 */
export type FindingKind = "claudeMd" | "rule" | "skill" | "agent" | "supervisor";

/** The habits the core looks for in the prompt history, by id. */
export type HabitId =
  | "keep-what-works"
  | "inspect-first"
  | "extend-not-rebuild"
  | "explain-simply"
  | "hardware-steps"
  | "role-agent"
  | "check-before-done";

/** One thing the Coach found that is worth setting up. */
export interface Finding {
  /** A habit's id, `claude-md:<project>` or `supervisor:<project>`. */
  id: string;
  kind: FindingKind;
  /** The project it is about; `null` for a habit that spans projects. */
  project: string | null;
  /** Sessions that carried the instruction, or the sessions open on the app; 0 for a missing file. */
  sessions: number;
  /** A few of the person's own prompts that carried it, or the open sessions' goals, shortened. */
  examples: string[];
}
