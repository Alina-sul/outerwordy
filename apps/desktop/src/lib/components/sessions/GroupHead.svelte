<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { bulk } from "$lib/stores/bulk.svelte";

  interface Props {
    /** Which rail section this heads; one section chooses rows at a time. */
    group: string;
    label: string;
    /** The keys of the section's rows, in order. */
    keys: string[];
    /** Deletes the chosen rows. */
    ondelete: (keys: string[]) => Promise<void>;
  }
  let { group, label, keys, ondelete }: Props = $props();

  const choosing = $derived(bulk.choosing(group));
  // A row that left the section (deleted elsewhere, or moved) no longer counts.
  const chosen = $derived(bulk.chosen.filter((key) => keys.includes(key)));
  const allChosen = $derived(keys.length > 0 && chosen.length === keys.length);
  let asking = $state(false);
  let busy = $state(false);

  function stop() {
    asking = false;
    bulk.stop();
  }

  async function confirm() {
    busy = true;
    await ondelete(chosen);
    busy = false;
    stop();
  }
</script>

<div class="head">
  <span class="pixel lab"><span class="grow">{label}</span>{keys.length}</span>
  {#if !choosing}
    <button
      class="btn quiet sm"
      title={t("sessions.bulk.select.title")}
      onclick={() => bulk.start(group)}>{t("sessions.bulk.select")}</button
    >
  {:else if asking}
    <!-- An in-window question rather than a system dialog, which would freeze the webview. -->
    <span class="ask" role="alertdialog" aria-label={t("sessions.bulk.ask", { n: chosen.length })}>
      <span class="grow">{t("sessions.bulk.ask", { n: chosen.length })}</span>
      <button class="btn pinkb sm" disabled={busy} onclick={confirm}>{t("sessions.delete")}</button>
      <button class="btn ghost sm" disabled={busy} onclick={() => (asking = false)}
        >{t("sessions.delete.keep")}</button
      >
    </span>
  {:else}
    <span class="tools">
      <button class="btn quiet sm" onclick={() => bulk.toggleAll(keys)}
        >{t(allChosen ? "sessions.bulk.none" : "sessions.bulk.all")}</button
      >
      <button class="btn pinkb sm" disabled={!chosen.length} onclick={() => (asking = true)}
        >{t("sessions.bulk.delete", { n: chosen.length })}</button
      >
      <button class="btn ghost sm" onclick={stop}>{t("sessions.bulk.done")}</button>
    </span>
  {/if}
</div>

<style>
  .head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    min-block-size: 24px;
  }
  .lab {
    flex: 1;
    display: flex;
    margin: 0;
    color: var(--c);
  }
  .tools,
  .ask {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .ask {
    inline-size: 100%;
    font-size: 12.5px;
  }
</style>
