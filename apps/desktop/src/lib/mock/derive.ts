// What the core derives, re-done loosely for browser mode: standing, today's suggestions and the
// run. The real rules live in crates/core (progress.rs, suggest.rs); this only has to feel right.

import { BUDGET_CAPS, XP_PER_LEVEL, XP_PER_SIZE } from "../constants";
import type { Budget, Move, MoveRef, ProjectView, Reason, Standing, Suggestion } from "../types";
import { daysSince, localDay } from "./data";

const PRE_PICKED = 3;
const QUIET_AFTER_DAYS = 7;
const CLOSE_FROM = 0.8;
const WEEK = 7;

const dayBack = (back: number) => {
  const d = new Date();
  d.setDate(d.getDate() - back);
  return localDay(d);
};

/** XP, level and streak for one person, from every move on the field. */
export function standing(all: Move[], login: string): Standing {
  const doneDays: string[] = [];
  let xp = 0;
  for (const m of all) {
    if (m.state === "done" && m.doneBy === login) {
      xp += XP_PER_SIZE[m.size];
      if (m.doneAt) doneDays.push(localDay(new Date(m.doneAt)));
    } else if (m.state === "back" && m.by === login) {
      xp += Math.floor(XP_PER_SIZE[m.size] / 2);
    }
  }
  const on = (day: string) => doneDays.filter((d) => d === day).length;
  // Today counts once it has a move; until then the streak is whatever ended yesterday.
  let back = on(dayBack(0)) > 0 ? 0 : 1;
  let streak = 0;
  while (on(dayBack(back)) > 0) {
    streak++;
    back++;
  }
  return {
    login,
    xp,
    level: Math.floor(xp / XP_PER_LEVEL),
    intoLevel: xp % XP_PER_LEVEL,
    streak,
    doneToday: on(dayBack(0)),
    week: Array.from({ length: WEEK }, (_, i) => on(dayBack(WEEK - 1 - i))),
  };
}

/** A move `login` could do next: open, and not in someone else's hands. */
const available = (m: Move, login: string) => m.state !== "done" && (!m.by || m.by === login);

function rate(view: ProjectView, login: string): { score: number; reason: Reason; n: number } {
  const open = view.moves.filter((m) => available(m, login));
  const quiet = view.project.workedAt ? daysSince(view.project.workedAt) : 0;
  if (open.some((m) => m.kind === "answer")) return { score: 100, reason: "session-waiting", n: 0 };
  if (open.length && view.progress >= CLOSE_FROM)
    return { score: 80, reason: "close-to-done", n: open.length };
  if (view.live) return { score: 70, reason: "in-motion", n: 0 };
  if (view.plan?.openPrs) return { score: 50, reason: "pr-waiting", n: view.plan.openPrs };
  if (open.length && quiet > QUIET_AFTER_DAYS) return { score: 30, reason: "went-quiet", n: quiet };
  if (open.length) return { score: 20, reason: "has-moves", n: open.length };
  return { score: 5, reason: "nothing-planned", n: 0 };
}

/** The projects worth a day, best first, the top few pre-picked. */
export function suggest(views: ProjectView[], login: string): Suggestion[] {
  return views
    .filter((v) => v.stage === "now" || v.stage === "ideas")
    .map((v) => ({ id: v.project.id, ...rate(v, login) }))
    .sort((a, b) => b.score - a.score)
    .map(({ score, ...s }, i) => ({ ...s, picked: i < PRE_PICKED && score > 5 }));
}

const RANK: Record<Move["state"], number> = { doing: 0, back: 1, todo: 2, done: 3 };

/** A run that takes one move per picked project in turn until the budget's cap is reached. */
export function buildRun(picked: ProjectView[], login: string, budget: Budget): MoveRef[] {
  const queues = picked.map((v) => ({
    project: v.project.id,
    open: v.moves
      .filter((m) => available(m, login))
      .sort((a, b) => RANK[a.state] - RANK[b.state] || a.order - b.order),
  }));
  const deepest = Math.max(0, ...queues.map((q) => q.open.length));
  const run: MoveRef[] = [];
  for (let round = 0; round < deepest; round++) {
    for (const q of queues) {
      const m = q.open[round];
      if (m && run.length < BUDGET_CAPS[budget]) run.push({ project: q.project, id: m.id });
    }
  }
  return run;
}
