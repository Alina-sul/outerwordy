<script lang="ts">
  import { ago } from "$lib/format";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { matchesQuery } from "$lib/search";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { OUTSIDE_MAX, OUTSIDE_WINDOW_MS } from "$lib/terminal/constants";
  import type { Agent, Mood } from "$lib/terminal/types";
  import type { ProjectView, Session } from "$lib/types";
  import OutsideGroup from "./OutsideGroup.svelte";
  import type { OutsideRow } from "./outsideRow";

  interface Props {
    /** The rail's search text; while set, older conversations are searched too. */
    query?: string;
  }
  let { query = "" }: Props = $props();
  const searching = $derived(query.trim() !== "");

  type LiveState = Exclude<Agent["state"], "ended">;
  const LINE: Record<LiveState, Key> = {
    blocked: "sessions.outside.needs",
    working: "sessions.outside.working",
    resting: "sessions.outside.resting",
  };
  const MOOD: Record<LiveState, Mood> = {
    blocked: "needs",
    working: "running",
    resting: "resting",
  };
  /** Rows that want the person come first, then working ones, then the rest. */
  const RANK: Partial<Record<Mood, number>> = { needs: 0, running: 1 };
  const rank = (row: OutsideRow) => RANK[row.mood] ?? 2;

  const deleted = (id: string | null) => id !== null && field.isDismissed(`session:${id}`);
  const openHere = (id: string | null) => !!terms.byId(id) || !!terms.showing(id);

  /** Opens a session this window now holds, or says why it could not. */
  async function show(starting: Promise<{ id: string } | null>) {
    const term = await starting;
    if (!term) return field.say(terms.error ?? t("error"));
    terms.focus(term.id);
  }

  const allSessions = $derived(
    field.projects.flatMap((app) => app.sessions.map((session) => ({ app, session }))),
  );

  /**
   * When an agent's conversation last moved; one not seen in any app counts from when Claude
   * started it, so agents outside every app keep Claude's order instead of tying.
   */
  function agentRecent(agent: Agent): number {
    const found = allSessions.find(({ session }) => session.id === agent.sessionId);
    return found ? Date.parse(found.session.lastAt) : (agent.startedAt ?? 0);
  }

  function liveRow(agent: Agent, state: LiveState): OutsideRow {
    // One in someone's terminal stays there: two Claudes on one conversation clash.
    const locked = agent.kind === "interactive" || !agent.id;
    const sessionId = agent.sessionId ?? agent.id ?? "";
    return {
      key: agent.id ?? agent.sessionId ?? agent.cwd,
      app: agent.project ? field.find(agent.project) : undefined,
      title: agent.name,
      line: t(locked ? "sessions.outside.running" : LINE[state]),
      mood: MOOD[state],
      recent: agentRecent(agent),
      locked,
      sessionId,
      endedAgent: null,
      open: () => show(terms.openAgent(agent.id ?? "")),
      remove: () => terms.remove(sessionId, agent.id),
    };
  }

  /** A finished agent: opening it resumes its conversation in the folder it worked in. */
  function endedRow(agent: Agent): OutsideRow {
    const app = agent.project ? field.find(agent.project) : undefined;
    const sessionId = agent.sessionId ?? agent.id ?? "";
    const recent = agentRecent(agent);
    return {
      key: agent.id ?? sessionId,
      app,
      title: agent.name,
      line: t("sessions.done.agent", { ago: ago(new Date(recent).toISOString(), "en") }),
      mood: "resting",
      recent,
      locked: !agent.id || !agent.sessionId,
      sessionId,
      endedAgent: agent.id,
      open: () => show(terms.openAgent(agent.id ?? "")),
      remove: () => terms.removeEnded([sessionId], agent.id ? [agent.id] : []),
    };
  }

  function pastRow(app: ProjectView, session: Session): OutsideRow {
    return {
      key: session.id,
      app,
      title: session.title ?? null,
      line: t("sessions.outside.open", { ago: ago(session.lastAt, "en") }),
      mood: "resting",
      recent: Date.parse(session.lastAt),
      locked: false,
      sessionId: session.id,
      endedAgent: null,
      open: () => show(terms.start(app.project.id, "claude", { resume: session.id })),
      remove: () => terms.remove(session.id),
    };
  }

  const found = (row: OutsideRow) =>
    matchesQuery(query, [row.title, row.app?.project.title, row.app?.project.id]);
  const byRecent = (a: OutsideRow, b: OutsideRow) => b.recent - a.recent;

  // Whatever is open in this window or deleted is left out of both sections.
  const known = $derived(
    terms.agents.filter(
      (a) => !openHere(a.id) && !openHere(a.sessionId) && !deleted(a.sessionId ?? a.id),
    ),
  );
  const ended = $derived(known.filter((a) => a.state === "ended"));
  const pastRows = $derived(
    allSessions
      .filter(
        ({ session }) =>
          !session.running &&
          !openHere(session.id) &&
          !deleted(session.id) &&
          !terms.agents.some((a) => a.sessionId === session.id),
      )
      .map(({ app, session }) => pastRow(app, session))
      .filter(found)
      .sort(byRecent),
  );
  /** Ended conversations recent enough to sit with the live agents; the rest are completed. */
  const isRecent = (row: OutsideRow, i: number) =>
    searching || (i < OUTSIDE_MAX && Date.now() - row.recent < OUTSIDE_WINDOW_MS);

  // Every agent Claude runs is listed, as in Claude's own agents view.
  const liveRows = $derived<OutsideRow[]>([
    ...known
      .flatMap((a) => (a.state === "ended" ? [] : [liveRow(a, a.state)]))
      .filter(found)
      .sort((a, b) => rank(a) - rank(b) || byRecent(a, b)),
    ...pastRows.filter(isRecent),
  ]);
  // Everything that finished and is not among the recent ones, to go over and clear out.
  const doneRows = $derived<OutsideRow[]>(
    [...ended.map(endedRow).filter(found), ...pastRows.filter((row, i) => !isRecent(row, i))].sort(
      byRecent,
    ),
  );

  /** Deletes the chosen live rows one by one: a running agent is stopped first. */
  async function removeLive(keys: string[]) {
    for (const row of liveRows.filter((r) => keys.includes(r.key))) await row.remove();
  }

  /** Deletes the chosen completed rows together: one call to Claude and one config write. */
  async function removeDone(keys: string[]) {
    const chosen = doneRows.filter((r) => keys.includes(r.key));
    await terms.removeEnded(
      chosen.map((r) => r.sessionId),
      chosen.flatMap((r) => (r.endedAgent ? [r.endedAgent] : [])),
    );
  }
</script>

{#if liveRows.length}
  <OutsideGroup
    group="outside"
    label={t("sessions.outside")}
    color="green"
    rows={liveRows}
    ondelete={removeLive}
  />
{/if}
{#if doneRows.length}
  <OutsideGroup
    group="done"
    label={t("sessions.done")}
    color="fg3"
    rows={doneRows}
    ondelete={removeDone}
  />
{/if}
