<script lang="ts">
  import { STAGES, type Stage } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";

  const counts = $derived(field.counts());
  const on = (s: Stage) => field.view === "field" && field.stage === s;
</script>

<nav class="rail">
  {#each STAGES as s, i (s)}
    <button class="pixel" class:on={on(s)} onclick={() => field.showField(s)}>
      <span>{t(`stage.${s}` as Key)}</span>
      <span class="mono">{counts[s]}<kbd>⌘{i + 1}</kbd></span>
    </button>
  {/each}
  <span class="sp"></span>
  <button class="pixel" class:on={field.view === "review"} onclick={() => field.show("review")}>
    <span>{t("review")}</span>
    {#if field.review.length}<i class="dot"></i>{/if}
  </button>
  {#if field.candidates.length}
    <button
      class="pixel"
      class:on={field.view === "discover"}
      onclick={() => field.show("discover")}
    >
      <span>{t("discover")}</span><span class="mono">{field.candidates.length}</span>
    </button>
  {/if}
  <button class="pixel" class:on={field.view === "list"} onclick={() => field.show("list")}>
    <span>{t("list")}</span><kbd>⌘L</kbd>
  </button>
  <button class="pixel" class:on={field.view === "settings"} onclick={() => field.show("settings")}>
    <span>{t("settings")}</span><kbd>⌘,</kbd>
  </button>
</nav>

<style>
  .rail {
    border-inline-end: 1px solid var(--line);
    padding: 14px 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 148px;
    flex: none;
  }
  .rail button {
    font-size: 10.5px;
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding: 9px 16px 9px 18px;
    color: var(--fg3);
    border-inline-start: 2px solid transparent;
  }
  .rail button:hover {
    color: var(--fg2);
  }
  .rail button.on {
    color: var(--fg);
    border-inline-start-color: var(--pink);
  }
  .rail kbd {
    margin-inline-start: 8px;
    opacity: 0;
  }
  .rail button:hover kbd {
    opacity: 1;
  }
  .sp {
    flex: 1;
  }
  .dot {
    width: 6px;
    height: 6px;
    background: var(--pink);
    box-shadow: 0 0 8px var(--pink);
    border-radius: 50%;
  }
</style>
