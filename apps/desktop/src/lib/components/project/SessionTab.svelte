<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import ClaudeTodos from "../terminal/ClaudeTodos.svelte";
  import ProjectTerminals from "../terminal/ProjectTerminals.svelte";
  import SessionList from "./SessionList.svelte";
  import SessionMoves from "./SessionMoves.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const shown = $derived(terms.shown(view.project.id));
  let showMoves = $state(true);
</script>

<div class="row">
  <span class="grow"></span>
  <button class="btn ghost sm" aria-expanded={showMoves} onclick={() => (showMoves = !showMoves)}
    >{t(showMoves ? "side.hide" : "side.show")}</button
  >
</div>

<div class="ws" class:wide={!showMoves}>
  <div class="stack">
    <ProjectTerminals {view} />
    {#if view.sessions.length}
      <div class="panel tint" style="--c:var(--violet)">
        <div class="pixel lab">{t("term.earlier", { n: view.sessions.length })}</div>
        <SessionList {view} />
      </div>
    {/if}
  </div>
  {#if showMoves}
    <div class="stack">
      <SessionMoves {view} />
      {#if shown}<ClaudeTodos term={shown} />{/if}
    </div>
  {/if}
</div>
