<script lang="ts">
  import { ago } from "$lib/format";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { OUTSIDE_MAX, OUTSIDE_WINDOW_MS } from "$lib/terminal/constants";
  import type { ProjectView, Session } from "$lib/types";
  import Monster from "../shared/Monster.svelte";

  interface Row {
    app: ProjectView;
    session: Session;
  }

  // Claude's own recent sessions for the apps here (started in a terminal, Warp or the Claude
  // app) that are not open in this window yet, newest first.
  const rows = $derived<Row[]>(
    field.projects
      .flatMap((app) => app.sessions.map((session) => ({ app, session })))
      .filter(
        ({ session }) =>
          !terms.byId(session.id) && Date.now() - Date.parse(session.lastAt) < OUTSIDE_WINDOW_MS,
      )
      .sort((a, b) => b.session.lastAt.localeCompare(a.session.lastAt))
      .slice(0, OUTSIDE_MAX),
  );
  let opening = $state<string | null>(null);

  /** Continues one of Claude's sessions in this window, with its whole conversation. */
  async function open({ app, session }: Row) {
    opening = session.id;
    const term = await terms.start(app.project.id, "claude", { resume: session.id });
    opening = null;
    if (!term) return field.say(terms.error ?? t("error"));
    terms.focus(term.id);
  }
</script>

{#if rows.length}
  <div class="out tint" style="--c:var(--green)">
    <div class="pixel lab"><span class="grow">{t("sessions.outside")}</span>{rows.length}</div>
    {#each rows as row (row.session.id)}
      <!-- One still running somewhere else stays there: two Claudes on one conversation clash. -->
      <button
        class="orow"
        disabled={row.session.running || opening === row.session.id}
        onclick={() => open(row)}
      >
        <Monster view={row.app} mood={row.session.running ? "running" : "resting"} px={3} />
        <span class="tx">
          <span class="mono app"><bdi>{row.app.project.title}</bdi></span>
          <b dir="auto">{row.session.title ?? t("sessions.noGoal")}</b>
          <span class="line">
            {row.session.running
              ? t("sessions.outside.running")
              : t("sessions.outside.open", { ago: ago(row.session.lastAt, "en") })}
          </span>
        </span>
      </button>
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
