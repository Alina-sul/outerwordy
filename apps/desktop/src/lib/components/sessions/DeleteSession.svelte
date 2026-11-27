<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** Deletes the session; the row disappears with it. */
    ondelete: () => Promise<void>;
  }
  let { ondelete }: Props = $props();

  /** Whether the row asks "Delete?" instead of showing the ×. */
  let asking = $state(false);
  let busy = $state(false);

  async function confirm() {
    busy = true;
    await ondelete();
    busy = false;
    asking = false;
  }
</script>

<!-- An in-window question rather than a system dialog, which would freeze the webview. -->
{#if asking}
  <div class="ask" role="alertdialog" aria-label={t("sessions.delete.ask")}>
    <span>{t("sessions.delete.ask")}</span>
    <span class="grow"></span>
    <button class="btn pinkb sm" disabled={busy} onclick={confirm}>{t("sessions.delete")}</button>
    <button class="btn ghost sm" onclick={() => (asking = false)}
      >{t("sessions.delete.keep")}</button
    >
  </div>
{:else}
  <button
    class="close"
    title={t("sessions.delete.title")}
    aria-label={t("sessions.delete.title")}
    onclick={() => (asking = true)}>×</button
  >
{/if}

<style>
  .close {
    position: absolute;
    inset-block-start: 4px;
    inset-inline-end: 4px;
    inline-size: 20px;
    block-size: 20px;
    border-radius: 6px;
    font-size: 15px;
    line-height: 1;
    color: var(--fg2);
    opacity: 0;
  }
  :global(:hover) > .close,
  .close:focus-visible {
    opacity: 1;
  }
  .close:hover {
    color: var(--fg);
    background: var(--line2);
  }
  .ask {
    position: absolute;
    inset: 0;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    padding-inline: 10px;
    border-radius: 10px;
    background: var(--panel2);
    box-shadow: 0 0 0 1.5px var(--coral);
    font-size: 12.5px;
  }
</style>
