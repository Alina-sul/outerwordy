<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { tabName } from "$lib/terminal/describe";
  import type { TermKind } from "$lib/terminal/types";
  import ContextMeter from "./ContextMeter.svelte";
  import StatePill from "./StatePill.svelte";
  import TermPane from "./TermPane.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  const list = $derived(terms.forProject(p.id));
  const shown = $derived(terms.shown(p.id));

  async function open(kind: TermKind) {
    if (!(await terms.open(p.id, kind)) && terms.error) field.say(terms.error);
  }
</script>

{#if !p.localPath}
  <div class="start"><p>{t("continue.noPath")}</p></div>
{:else if !shown}
  <div class="start">
    <span class="pixel">{t("term.none")}</span>
    <p>{t("term.none.sub")}</p>
    <div class="row">
      <button class="btn vio" onclick={() => open("claude")}>{t("session.start")}</button>
      <button class="btn ghost" onclick={() => open("shell")}>{t("term.start.shell")}</button>
    </div>
  </div>
{:else}
  <div>
    <div class="tabs" role="tablist">
      {#each list as term (term.id)}
        <button
          class="tab"
          class:on={term.id === shown.id}
          role="tab"
          aria-selected={term.id === shown.id}
          onclick={() => terms.select(p.id, term.id)}
        >
          <StatePill {term} dotOnly /><bdi dir="ltr">{tabName(term, list)}</bdi>
        </button>
      {/each}
      <button class="tab add" aria-label={t("term.new.claude")} onclick={() => open("claude")}
        >+ claude</button
      >
      <button class="tab add" aria-label={t("term.new.shell")} onclick={() => open("shell")}
        >+ shell</button
      >
      <span class="meter">
        <StatePill term={shown} />
        <ContextMeter term={shown} />
        <button class="btn quiet sm" onclick={() => terms.end(shown.id)}>{t("term.end")}</button>
      </span>
    </div>
    {#key shown.id}<TermPane term={shown} />{/key}
  </div>
{/if}

<style>
  .tabs {
    display: flex;
    align-items: flex-end;
    gap: 4px;
    flex-wrap: wrap;
  }
  .tab {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 7px 12px;
    border-radius: 9px 9px 0 0;
    color: var(--fg2);
    font-size: 12.5px;
    background: var(--dim);
  }
  .tab.on {
    background: var(--term);
    color: var(--tfg);
  }
  .tab.add {
    background: none;
    color: var(--fg3);
    font-family: var(--mono);
    font-size: 11.5px;
  }
  .tab.add:hover {
    color: var(--fg);
  }
  .meter {
    margin-inline-start: auto;
    display: inline-flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    padding-block-end: 5px;
  }
  .start {
    min-block-size: 240px;
    border-radius: 12px;
    background: var(--term);
    color: var(--tfg);
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    justify-content: center;
    gap: 12px;
    padding: 26px 20px;
  }
  .start p {
    color: var(--tdim);
  }
  .start .ghost {
    color: var(--tfg);
  }
</style>
