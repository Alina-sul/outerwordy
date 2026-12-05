<script lang="ts">
  import { ago } from "$lib/format";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { matchesQuery } from "$lib/search";
  import { bulk } from "$lib/stores/bulk.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { rail } from "$lib/stores/rail.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { OUTSIDE_MAX, OUTSIDE_WINDOW_MS } from "$lib/terminal/constants";
  import type { Agent, Mood } from "$lib/terminal/types";
  import type { ProjectView, Session } from "$lib/types";
  import Monster from "../shared/Monster.svelte";
  import ChooseMark from "./ChooseMark.svelte";
  import DeleteSession from "./DeleteSession.svelte";
  import GroupHead from "./GroupHead.svelte";
  import MoreRows from "./MoreRows.svelte";

  interface Props {
    /** The rail's search text; while set, older conversations are searched too. */
    query?: string;
  }
  let { query = "" }: Props = $props();
  const searching = $derived(query.trim() !== "");

  /** One row: an agent Claude is running now, or a recent conversation that has ended. */
  interface Row {
    key: string;
    app: ProjectView | undefined;
    title: string | null;
    line: string;
    mood: Mood;
    /** When it last did something, for the most recent first. */
    recent: number;
    /** Why it cannot be opened here, when it cannot. */
    locked: boolean;
    open: () => Promise<unknown>;
    /** Deletes it for good: stopped if Claude runs it, and never listed again. */
    remove: () => Promise<void>;
  }

  const LINE: Record<Agent["state"], Key> = {
    blocked: "sessions.outside.needs",
    working: "sessions.outside.working",
    resting: "sessions.outside.resting",
  };
  const MOOD: Record<Agent["state"], Mood> = {
    blocked: "needs",
    working: "running",
    resting: "resting",
  };
  /** Rows that want the person come first, then working ones, then the rest. */
  const RANK: Partial<Record<Mood, number>> = { needs: 0, running: 1 };
  const rank = (row: Row) => RANK[row.mood] ?? 2;

  const GROUP = "outside";
  const deleted = (id: string | null) => id !== null && field.isDismissed(`session:${id}`);

  /** Opens a session this window now holds, or says why it could not. */
  async function show(starting: Promise<{ id: string } | null>) {
    const term = await starting;
    if (!term) return field.say(terms.error ?? t("error"));
    terms.focus(term.id);
  }

  /**
   * When a running agent's conversation last moved; one not seen in any app counts from when
   * Claude started it, so agents outside every app keep Claude's order instead of tying.
   */
  function agentRecent(agent: Agent): number {
    const session = field.projects
      .flatMap((app) => app.sessions)
      .find((s) => s.id === agent.sessionId);
    return session ? Date.parse(session.lastAt) : (agent.startedAt ?? 0);
  }

  function agentRow(agent: Agent): Row {
    // One in someone's terminal stays there: two Claudes on one conversation clash.
    const locked = agent.kind === "interactive" || !agent.id;
    return {
      key: agent.id ?? agent.sessionId ?? agent.cwd,
      app: agent.project ? field.find(agent.project) : undefined,
      title: agent.name,
      line: t(locked ? "sessions.outside.running" : LINE[agent.state]),
      mood: MOOD[agent.state],
      recent: agentRecent(agent),
      locked,
      open: () => show(terms.openAgent(agent.id ?? "")),
      remove: () => terms.remove(agent.sessionId ?? agent.id ?? "", agent.id),
    };
  }

  function pastRow(app: ProjectView, session: Session): Row {
    return {
      key: session.id,
      app,
      title: session.title ?? null,
      line: t("sessions.outside.open", { ago: ago(session.lastAt, "en") }),
      mood: "resting",
      recent: Date.parse(session.lastAt),
      locked: false,
      open: () => show(terms.start(app.project.id, "claude", { resume: session.id })),
      remove: () => terms.remove(session.id),
    };
  }

  // Agents Claude runs now and recent conversations that ended, most recent first. Whatever is
  // already open in this window is left out.
  const live = $derived(
    terms.agents.filter(
      (a) =>
        !terms.byId(a.id) &&
        !terms.byId(a.sessionId) &&
        !terms.showing(a.sessionId) &&
        !deleted(a.sessionId ?? a.id),
    ),
  );
  const past = $derived(
    field.projects
      .flatMap((app) => app.sessions.map((session) => ({ app, session })))
      .filter(
        ({ session }) =>
          !session.running &&
          !terms.byId(session.id) &&
          !terms.showing(session.id) &&
          !deleted(session.id) &&
          !terms.agents.some((a) => a.sessionId === session.id) &&
          (searching || Date.now() - Date.parse(session.lastAt) < OUTSIDE_WINDOW_MS),
      ),
  );
  /** Deletes the chosen rows one by one: each delete rewrites the same config. */
  async function removeAll(keys: string[]) {
    for (const row of rows.filter((r) => keys.includes(r.key))) await row.remove();
  }

  const found = (row: Row) =>
    matchesQuery(query, [row.title, row.app?.project.title, row.app?.project.id]);
  const byRecent = (a: Row, b: Row) => b.recent - a.recent;

  // Every agent Claude runs is listed, as in Claude's own agents view; only ended
  // conversations are capped.
  const rows = $derived<Row[]>([
    ...live
      .map(agentRow)
      .filter(found)
      .sort((a, b) => rank(a) - rank(b) || byRecent(a, b)),
    ...past
      .map(({ app, session }) => pastRow(app, session))
      .filter(found)
      .sort(byRecent)
      .slice(0, OUTSIDE_MAX),
  ]);
  const drawn = $derived(rail.page(GROUP, rows));
  let opening = $state<string | null>(null);
  const choosing = $derived(bulk.choosing(GROUP));

  async function open(row: Row) {
    if (choosing) return bulk.toggle(row.key);
    opening = row.key;
    await row.open();
    opening = null;
  }
</script>

{#if rows.length}
  <div class="out tint" style="--c:var(--green)">
    <GroupHead
      group={GROUP}
      label={t("sessions.outside")}
      keys={rows.map((row) => row.key)}
      ondelete={removeAll}
    />
    {#each drawn as row (row.key)}
      <div class="rel">
        <button
          class="orow"
          class:needs={row.mood === "needs"}
          class:chosen={choosing && bulk.has(row.key)}
          disabled={!choosing && (row.locked || opening === row.key)}
          onclick={() => open(row)}
        >
          <Monster view={row.app} mood={row.mood} px={3} />
          <span class="tx">
            {#if row.app}<span class="mono app"><bdi>{row.app.project.title}</bdi></span>{/if}
            <b dir="auto">{row.title ?? t("sessions.noGoal")}</b>
            <span class="line">{row.line}</span>
          </span>
        </button>
        {#if choosing}
          <ChooseMark chosen={bulk.has(row.key)} />
        {:else}
          <DeleteSession ondelete={row.remove} />
        {/if}
      </div>
    {/each}
    <MoreRows group={GROUP} total={rows.length} drawn={drawn.length} />
  </div>
{/if}

<style>
  .out {
    border-radius: 12px;
    padding: 9px;
    display: flex;
    flex-direction: column;
    gap: 7px;
    text-align: start;
  }
  .rel {
    position: relative;
  }
  .orow {
    display: flex;
    gap: 10px;
    align-items: center;
    inline-size: 100%;
    text-align: start;
    border-radius: 10px;
    padding: 7px 9px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--line);
    padding-inline-end: 26px;
  }
  .orow.needs {
    box-shadow: 0 0 0 1.5px var(--amber);
  }
  .orow.needs .line {
    color: var(--amber);
  }
  .orow.chosen {
    box-shadow: 0 0 0 1.5px var(--pink);
  }
  .orow:disabled {
    opacity: 0.6;
  }
  .tx {
    flex: 1;
    min-inline-size: 0;
    display: grid;
  }
  .app {
    font-size: 11px;
  }
  .tx b {
    font-weight: 600;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .line {
    font-size: 11.5px;
    color: var(--fg2);
  }
</style>
