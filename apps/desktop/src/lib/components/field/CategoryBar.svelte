<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { NO_CATEGORY, type CategoryPick } from "./category";

  interface Props {
    /** The projects the counts are taken from. */
    projects: ProjectView[];
    /** The category shown: `null` for all of them. */
    picked: CategoryPick;
    onpick: (next: CategoryPick) => void;
  }
  let { projects, picked, onpick }: Props = $props();

  const count = (c: string) =>
    projects.filter((p) => (p.project.category?.trim() || NO_CATEGORY) === c).length;
  const loose = $derived(count(NO_CATEGORY));
</script>

<div class="cats" role="group" aria-label={t("field.category.label")}>
  <button
    class="chip"
    class:on={picked === null}
    aria-pressed={picked === null}
    onclick={() => onpick(null)}
    >{t("field.category.all")} <span class="mono">{projects.length}</span></button
  >
  {#each field.categories as c (c)}
    <button
      class="chip"
      class:on={picked === c}
      aria-pressed={picked === c}
      onclick={() => onpick(c)}><bdi>{c}</bdi> <span class="mono">{count(c)}</span></button
    >
  {/each}
  {#if loose}
    <button
      class="chip"
      class:on={picked === NO_CATEGORY}
      aria-pressed={picked === NO_CATEGORY}
      onclick={() => onpick(NO_CATEGORY)}
      >{t("field.category.none")} <span class="mono">{loose}</span></button
    >
  {/if}
</div>

<style>
  .cats {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .mono {
    color: var(--fg3);
  }
</style>
