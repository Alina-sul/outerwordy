<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { CONTEXT_CELLS, CONTEXT_FULL, CONTEXT_WARN } from "$lib/terminal/constants";
  import { contextColor } from "$lib/terminal/describe";
  import type { Term } from "$lib/terminal/types";
  import Cells from "../shared/Cells.svelte";

  interface Props {
    term: Term;
    /** Show the Compact button only once the context is worth compacting. */
    compactWhenHeavy?: boolean;
  }
  let { term, compactWhenHeavy = false }: Props = $props();
  const tokens = $derived(term.state?.contextTokens ?? null);
  const heavy = $derived((tokens ?? 0) > CONTEXT_WARN);
</script>

{#if tokens !== null}
  <span class="ctx">
    <span class="mono">{t("term.context")} <bdi dir="ltr">{Math.round(tokens / 1000)}k</bdi></span>
    <Cells
      done={Math.max(
        1,
        Math.min(CONTEXT_CELLS, Math.round((tokens / CONTEXT_FULL) * CONTEXT_CELLS)),
      )}
      total={CONTEXT_CELLS}
      color={contextColor(tokens)}
    />
    {#if heavy || !compactWhenHeavy}
      <button
        class="btn sm"
        class:amber={heavy}
        class:t={!heavy}
        style="--c:var(--amber)"
        onclick={() => terms.compact(term.id)}>{t("term.compact")}</button
      >
    {/if}
  </span>
{/if}

<style>
  .ctx {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    flex-wrap: wrap;
  }
</style>
