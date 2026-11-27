<script lang="ts">
  import { ago } from "$lib/format";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { OUTSIDE_MAX, OUTSIDE_WINDOW_MS } from "$lib/terminal/constants";
  import type { Agent, Mood } from "$lib/terminal/types";
  import type { ProjectView, Session } from "$lib/types";
  import Monster from "../shared/Monster.svelte";
  import DeleteSession from "./DeleteSession.svelte";

  /** One row: an agent Claude is running now, or a recent conversation that has ended. */
  interface Row {
    key: string;
    app: ProjectView | undefined;
    title: string | null;
    line: string;
    mood: Mood;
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

  const deleted = (id: string | null) => id !== null && field.isDismissed(`session:${id}`);

  /** Opens a session this window now holds, or says why it could not. */
  async function show(starting: Promise<{ id: string } | null>) {
    const term = await starting;
    if (!term) return field.say(terms.error ?? t("error"));
    terms.focus(term.id);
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
      locked: false,
      open: () => show(terms.start(app.project.id, "claude", { resume: session.id })),
      remove: () => terms.remove(session.id),
    };
  }

  // Agents Claude runs now come first, the ones waiting for the person on top; then the recent
  // conversations that ended. Whatever is already open in this window is left out.
  const live = $derived(
    terms.agents
      .filter((a) => !terms.byId(a.id) && !terms.byId(a.sessionId) && !deleted(a.sessionId ?? a.id))
      .sort((a, b) => Number(b.state === "blocked") - Number(a.state === "blocked")),
  );
  const past = $derived(
    field.projects
      .flatMap((app) => app.sessions.map((session) => ({ app, session })))
      .filter(
        ({ session }) =>
          !session.running &&
          !terms.byId(session.id) &&
          !deleted(session.id) &&
          !terms.agents.some((a) => a.sessionId === session.id) &&
          Date.now() - Date.parse(session.lastAt) < OUTSIDE_WINDOW_MS,
      )
      .sort((a, b) => b.session.lastAt.localeCompare(a.session.lastAt)),
  );
  const rows = $derived<Row[]>(
    [...live.map(agentRow), ...past.map(({ app, session }) => pastRow(app, session))].slice(
      0,
      OUTSIDE_MAX,
    ),
  );
  let opening = $state<string | null>(null);

  async function open(row: Row) {
    opening = row.key;
    await row.open();
    opening = null;
  }
</script>

{#if rows.length}
  <div class="out tint" style="--c:var(--green)">
    <div class="pixel lab"><span class="grow">{t("sessions.outside")}</span>{rows.length}</div>
    {#each rows as row (row.key)}
      <div class="rel">
        <button
          class="orow"
          class:needs={row.mood === "needs"}
          disabled={row.locked || opening === row.key}
          onclick={() => open(row)}
        >
          <Monster view={row.app} mood={row.mood} px={3} />
          <span class="tx">
            {#if row.app}<span class="mono app"><bdi>{row.app.project.title}</bdi></span>{/if}
            <b dir="auto">{row.title ?? t("sessions.noGoal")}</b>
            <span class="line">{row.line}</span>
          </span>
        </button>
        <DeleteSession ondelete={row.remove} />
      </div>
    {/each}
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
  .out .lab {
    margin: 0;
    color: var(--c);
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
