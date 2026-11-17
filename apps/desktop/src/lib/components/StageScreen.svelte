<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import Creature from "./Creature.svelte";

  const items = $derived(field.byStage(field.stage));
</script>

<section class="stage">
  <header>
    <b class="pixel">▶ {t(`stage.${field.stage}` as Key)}</b>
    <span class="mono">{t(`stage.${field.stage}.sub` as Key)}</span>
  </header>
  {#if items.length === 0}
    <p class="mono empty">{t("stage.empty")}</p>
  {:else}
    <div class="items">
      {#each items as v (v.project.id)}
        <Creature view={v} />
      {/each}
    </div>
  {/if}
</section>

<style>
  .stage {
    padding: 26px 36px 30px;
    display: grid;
    gap: 22px;
    align-content: start;
    overflow: auto;
    height: 100%;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    flex-wrap: wrap;
  }
  header b {
    color: var(--fg);
  }
  header b::first-letter {
    color: var(--pink);
  }
  .items {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
    gap: 22px 18px;
    align-items: start;
  }
  .empty {
    padding-top: 40px;
    text-align: center;
  }
</style>
