<script lang="ts">
  import { onDestroy } from "svelte";
  import type { ProjectView } from "$lib/types";
  import { openMoves } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { nav, PROJECT_TABS, type ProjectTab } from "$lib/stores/nav.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import DetailsTab from "./DetailsTab.svelte";
  import MoveFlash from "./MoveFlash.svelte";
  import MovesTab from "./MovesTab.svelte";
  import NextStrip from "./NextStrip.svelte";
  import ProjectHeader from "./ProjectHeader.svelte";
  import SessionTab from "./SessionTab.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();

  const tabs: Record<ProjectTab, { color: string; label: Key }> = {
    moves: { color: "cyan", label: "tab.moves" },
    session: { color: "violet", label: "tab.session" },
    details: { color: "amber", label: "details" },
  };
  const open = $derived(openMoves(view, field.login).length);
  const flash = $derived(field.flash?.projectId === view.project.id ? field.flash : null);

  // "Move done" belongs to the visit it happened on, not to the next one.
  onDestroy(() => (field.flash = null));
</script>

<section class="screen">
  <ProjectHeader {view} />
  {#if flash}<MoveFlash {flash} />{/if}
  <NextStrip {view} />

  <div class="row">
    <div class="seg big" role="tablist">
      {#each PROJECT_TABS as which (which)}
        <button
          role="tab"
          class:on={nav.tab === which}
          aria-selected={nav.tab === which}
          style="--c:var(--{tabs[which].color})"
          onclick={() => nav.setTab(which)}
        >
          {t(tabs[which].label, { n: open })}
          {#if which === "session" && view.live}<i class="dot spin" style="--c:var(--violet)"
            ></i>{/if}
        </button>
      {/each}
    </div>
    <button class="btn t sm" style="--c:var(--pink)" onclick={() => nav.openSheet(view.project.id)}
      >{t("status.open")}</button
    >
  </div>

  {#if nav.tab === "session"}
    <SessionTab {view} />
  {:else if nav.tab === "details"}
    <DetailsTab {view} />
  {:else}
    <MovesTab {view} />
  {/if}
</section>
