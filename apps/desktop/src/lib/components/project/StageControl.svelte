<script lang="ts">
  import { focus } from "$lib/focus";
  import { STAGES, type ProjectView, type Stage } from "$lib/types";
  import { STAGE_COLOR } from "$lib/constants";
  import { ago } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  const lang = $derived(field.config?.lang ?? "en");

  let askingWait = $state(false);
  let waitDraft = $state("");

  // Stage is derived by the core; choosing one sends the fact that puts the project there.
  // Blocked needs to know what it is waiting on first.
  async function setStage(s: Stage) {
    if (s === view.stage) return;
    if (s === "blocked") {
      waitDraft = p.waitingOn ?? "";
      askingWait = true;
      return;
    }
    await field.patch(p.id, { stage: s });
  }
  async function saveWait() {
    askingWait = false;
    const on = waitDraft.trim();
    if (on) await field.patch(p.id, { waitingOn: on, stage: "blocked" });
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "Enter") saveWait();
    if (e.key === "Escape") askingWait = false;
  }
</script>

<div class="stack tight">
  <div class="row">
    <div class="seg" role="group" aria-label={t("list.stage")}>
      {#each STAGES as s (s)}
        <button
          class:on={view.stage === s}
          aria-pressed={view.stage === s}
          style="--c:var(--{STAGE_COLOR[s]})"
          onclick={() => setStage(s)}>{t(`stage.${s}` as Key)}</button
        >
      {/each}
    </div>
    <span class="grow"></span>
    <button
      class="btn ghost sm"
      aria-pressed={p.pinned}
      onclick={() => field.patch(p.id, { pinned: !p.pinned })}
      >{p.pinned ? t("unpin") : t("pin")}</button
    >
  </div>
  {#if askingWait}
    <input
      id="waiting-on"
      dir="auto"
      placeholder={t("waiting.edit")}
      aria-label={t("waiting.edit")}
      bind:value={waitDraft}
      onkeydown={keys}
      use:focus
    />
  {:else if p.waitingOn}
    <div class="row">
      <span class="pill" style="--c:var(--amber)">{t("on")}</span>
      <span class="grow" dir="auto">{p.waitingOn}</span>
      <span class="mono">{ago(p.waitingSince, lang)}</span>
      <button class="btn quiet sm" onclick={() => field.patch(p.id, { waitingOn: null })}
        >{t("waiting.clear")}</button
      >
    </div>
  {/if}
</div>

<style>
  .seg button.on {
    color: var(--c);
  }
</style>
