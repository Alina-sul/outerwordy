<script lang="ts">
  import type { Project } from "$lib/types";
  import { ago, shortDate } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    project: Project;
  }
  let { project: p }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");
</script>

{#each p.decisions as d (d.date + d.text)}
  <div class="logline">
    <span class="mono">{shortDate(d.date, lang)}</span>
    <span><span dir="auto">{d.text}</span> <bdi class="mono">{d.by}</bdi></span>
  </div>
{/each}
{#if p.touched}
  <span class="mono"
    >{t("touched")} · <bdi>{p.touched.by}</bdi> · <bdi>{p.touched.via}</bdi> · {ago(
      p.touched.at,
      lang,
    )}</span
  >
{/if}

<style>
  .logline {
    display: grid;
    grid-template-columns: 52px 1fr;
    gap: 8px;
  }
</style>
