// What the window needs to know about moves and a day's run. Pure: the core decides the rules
// (who may take a move, what a run holds); these only read what it sent.

import { BACK_PROGRESS } from "./constants";
import type { DayRun, Move, MoveState, ProjectView } from "./types";

/** One line of a run: the move and the project it belongs to. */
export interface RunStop {
  view: ProjectView;
  move: Move;
}

/** A block of the grouped move list, with the colour that carries its meaning. */
export interface MoveGroup {
  state: MoveState;
  color: string;
  moves: Move[];
}

const GROUP_ORDER: { state: MoveState; color: string }[] = [
  { state: "doing", color: "cyan" },
  { state: "todo", color: "violet" },
  { state: "back", color: "amber" },
  { state: "done", color: "green" },
];

/** True while someone other than `me` has the move in hand. */
export const takenByOther = (move: Move, me: string): boolean =>
  move.state !== "done" && !!move.by && move.by !== me;

/** The moves `me` could still do in a project, in list order. */
export const openMoves = (view: ProjectView, me: string): Move[] =>
  view.moves.filter((m) => m.state !== "done" && !takenByOther(m, me));

/** The move a project offers next: the one in hand, else the first open one. */
export function nextMove(view: ProjectView, me: string): Move | undefined {
  const open = openMoves(view, me);
  return open.find((m) => m.state === "doing") ?? open[0];
}

/** Splits moves into Doing, Up next, Come back to and Done, leaving out the empty groups. */
export const groupMoves = (moves: Move[]): MoveGroup[] =>
  GROUP_ORDER.map((g) => ({ ...g, moves: moves.filter((m) => m.state === g.state) })).filter(
    (g) => g.moves.length > 0,
  );

/** Looks up each move of a run; a move or a project that no longer exists is left out. */
export function resolveRun(run: DayRun | null, projects: ProjectView[]): RunStop[] {
  if (!run) return [];
  return run.moves.flatMap((ref) => {
    const view = projects.find((p) => p.project.id === ref.project);
    const move = view?.moves.find((m) => m.id === ref.id);
    return view && move ? [{ view, move }] : [];
  });
}

/** The stop to work on: the first one not set aside to come back to, else the first unfinished. */
export const runNow = (stops: RunStop[]): RunStop | undefined =>
  stops.find((s) => s.move.state !== "done" && s.move.state !== "back") ??
  stops.find((s) => s.move.state !== "done");

/** How many stops of a run are finished. */
export const doneCount = (stops: RunStop[]): number =>
  stops.filter((s) => s.move.state === "done").length;

/** How much of a day's creature shows: finished moves count whole, started-and-left ones part. */
export function dayProgress(stops: RunStop[]): number {
  if (!stops.length) return 0;
  const sum = stops.reduce(
    (acc, s) => acc + (s.move.state === "done" ? 1 : s.move.state === "back" ? BACK_PROGRESS : 0),
    0,
  );
  return sum / stops.length;
}
