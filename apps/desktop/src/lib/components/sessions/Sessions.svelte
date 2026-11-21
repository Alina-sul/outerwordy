<script lang="ts">
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { ACTIVITY_COLOR, activityOf } from "$lib/terminal/describe";
  import type { Activity, Term } from "$lib/terminal/types";
  import ContextMeter from "../terminal/ContextMeter.svelte";
  import StatePill from "../terminal/StatePill.svelte";
  import TermPane from "../terminal/TermPane.svelte";
  import SessionRow from "./SessionRow.svelte";

  // Grouped by what each session needs from the person, most urgent first.
  const groups: { activity: Activity; label: Key }[] = [
    { activity: "needs", label: "sessions.needs" },
    { activity: "running", label: "sessions.running" },
    { activity: "idle", label: "sessions.idle" },
    { activity: "ended", label: "sessions.ended" },
  ];
  let picked = $state<string | null>(null);
  const shown = $derived(terms.byId(picked) ?? terms.needing[0] ?? terms.list[0] ?? null);
  const title = (term: Term) => field.find(term.project)?.project.title ?? term.project;

  function openProject(term: Term) {
    terms.select(term.project, term.id);
    nav.openProject(term.project, "session");
  }
</script>

<div class="page">
  <div class="head">
    <h2><b>▶</b> {t("nav.sessions")}</h2>
    <p>{t("sessions.sub")}</p>
  </div>
  {#if !shown}
    <p class="mono">{t("sessions.empty")}</p>
  {:else}
    <div class="sx">
      <div class="stack">
        {#each groups as group (group.activity)}
          {@const list = terms.list.filter((term) => activityOf(term) === group.activity)}
          {#if list.length}
            <div class="panel tint" style="--c:var(--{ACTIVITY_COLOR[group.activity]})">
              <div class="pixel lab">{t(group.label)} {list.length}</div>
              {#each list as term (term.id)}
                <SessionRow
                  {term}
                  title={title(term)}
                  on={term.id === shown.id}
                  onpick={() => (picked = term.id)}
                />
              {/each}
            </div>
          {/if}
        {/each}
        <p class="mono">{t("sessions.local")}</p>
      </div>
      <div class="main">
        <div class="row bar">
          <b><bdi>{title(shown)}</bdi></b>
          <StatePill term={shown} />
          <button class="btn t sm" style="--c:var(--violet)" onclick={() => openProject(shown)}
            >{t("sessions.open")}</button
          >
          <span class="grow"></span>
          <ContextMeter term={shown} />
        </div>
        {#key shown.id}<TermPane term={shown} />{/key}
      </div>
    </div>
  {/if}
</div>

<style>
  .page {
    padding: 20px 22px 26px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    block-size: 100%;
    overflow: auto;
  }
  .sx {
    display: grid;
    grid-template-columns: minmax(240px, 320px) minmax(0, 1fr);
    gap: 14px;
    align-items: start;
  }
  .main {
    min-inline-size: 0;
  }
  .bar {
    padding-block-end: 8px;
  }
  @media (max-width: 900px) {
    .sx {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
