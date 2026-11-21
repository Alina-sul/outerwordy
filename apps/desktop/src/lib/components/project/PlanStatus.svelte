<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import type { ProjectView } from "$lib/types";
  import { t, type Key } from "$lib/i18n/index.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const slug = $derived(view.project.repo ?? view.repo?.slug);
</script>

{#if view.plan}
  <div class="bar" aria-hidden="true">
    {#each Array(Math.max(view.plan.total, 1)) as _, i (i)}<i class:on={i < view.plan.done}
      ></i>{/each}
  </div>
  <span class="mono">
    {t(`plan.source.${view.planSource ?? "record"}` as Key)}
    {#if view.plan.openPrs}· {t("plan.openPrs", { n: view.plan.openPrs })}{/if}
    {#if view.plan.mergedPrs}· {t("plan.mergedPrs", { n: view.plan.mergedPrs })}{/if}
  </span>
{:else}
  <span>{t("plan.none")}</span>
{/if}
{#if slug}
  <button class="link" onclick={() => openUrl(`https://github.com/${slug}/issues`)}
    >{t("plan.issues")}</button
  >
{/if}

<style>
  .bar {
    display: flex;
    gap: 3px;
  }
  .bar i {
    flex: 1;
    height: 5px;
    border-radius: 1px;
    background: var(--dim);
  }
  .bar i.on {
    background: var(--ink);
  }
</style>
