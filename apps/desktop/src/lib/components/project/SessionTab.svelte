<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import SessionList from "./SessionList.svelte";
  import SessionMoves from "./SessionMoves.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  const latest = $derived(view.sessions[0]);
  let showMoves = $state(true);
</script>

<div class="row">
  {#if p.localPath}
    <button class="btn vio" onclick={() => field.continueInTerminal(p.id, latest?.id)}
      >{t(latest ? "continue" : "session.start")} <kbd>⌘↩</kbd></button
    >
    {#if latest}
      <button class="btn ghost" onclick={() => field.continueInTerminal(p.id)}>{t("fresh")}</button>
    {/if}
  {:else}
    <span class="mono">{t("continue.noPath")}</span>
  {/if}
  <span class="grow"></span>
  <button class="btn ghost sm" aria-expanded={showMoves} onclick={() => (showMoves = !showMoves)}
    >{t(showMoves ? "side.hide" : "side.show")}</button
  >
</div>

<div class="ws" class:wide={!showMoves}>
  <div class="stack">
    <!-- SEAM: the embedded terminal mounts in this region and replaces its contents. -->
    <div class="termslot" data-seam="terminal" dir="ltr">
      <span class="pixel">{t("session.slot")}</span>
      <p>{t("session.slot.sub")}</p>
    </div>
    <div class="panel tint" style="--c:var(--violet)">
      <div class="pixel lab">{t("sessions")} {view.sessions.length}</div>
      <SessionList {view} />
    </div>
  </div>
  {#if showMoves}<SessionMoves {view} />{/if}
</div>

<style>
  .termslot {
    min-height: 240px;
    border-radius: 12px;
    background: var(--term);
    color: var(--tfg);
    border: 1px dashed var(--tdim);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 8px;
    padding: 24px;
    text-align: center;
  }
  .termslot p {
    color: var(--tdim);
  }
</style>
