<script lang="ts">
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Jump from "./Jump.svelte";
  import NewSession from "./NewSession.svelte";
  import PasteSheet from "./PasteSheet.svelte";

  const close = () => (nav.overlay = null);
</script>

{#if nav.overlay}
  <button class="scrim" aria-label={t("close")} onclick={close}></button>
  <div class="over" class:wide={nav.overlay !== "jump"} role="dialog" aria-modal="true">
    {#if nav.overlay === "paste"}
      <PasteSheet onclose={close} />
    {:else if nav.overlay === "new"}
      <NewSession onclose={close} />
    {:else}
      <Jump onclose={close} />
    {/if}
  </div>
{/if}

<style>
  .over {
    position: fixed;
    top: 60px;
    inset-inline: 0;
    margin-inline: auto;
    width: min(560px, 92vw);
    background: var(--bg);
    border-radius: 14px;
    box-shadow:
      0 0 0 1px var(--line2),
      0 30px 80px rgba(0, 0, 0, 0.5);
    z-index: 40;
    max-height: calc(100% - 90px);
    overflow: auto;
  }
  .over.wide {
    width: min(760px, 94vw);
  }
  /* Above the project popup, which the jump can be opened over. */
  .scrim {
    z-index: 35;
  }
</style>
