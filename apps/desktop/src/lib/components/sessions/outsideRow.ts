import type { Mood } from "$lib/terminal/types";
import type { ProjectView } from "$lib/types";

/** One rail row for a conversation not open here: an agent Claude knows, or one that ended. */
export interface OutsideRow {
  key: string;
  app: ProjectView | undefined;
  title: string | null;
  line: string;
  mood: Mood;
  /** When it last did something, for the most recent first. */
  recent: number;
  /** Whether it cannot be opened here. */
  locked: boolean;
  /** The conversation it shows, hidden for good when it is deleted. */
  sessionId: string;
  /** Claude's id for an ended agent, which deleting also takes off Claude's list. */
  endedAgent: string | null;
  open: () => Promise<unknown>;
  /** Deletes it for good: stopped if Claude runs it, and never listed again. */
  remove: () => Promise<void>;
}
