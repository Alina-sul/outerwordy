<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { OTHER_COLOR, STAGE_COLOR } from "$lib/constants";
  import { isolate } from "$lib/format";
  import { nav } from "$lib/stores/nav.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { SCREEN_LABEL } from "$lib/i18n/screens";
  import Avatars from "../shared/Avatars.svelte";
  import Cells from "../shared/Cells.svelte";
  import Sigil from "../shared/Sigil.svelte";
  import RecentStrip from "./RecentStrip.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
</script>

<RecentStrip current={p.id} />
<div class="wstop">
  <button class="btn quiet sm" onclick={() => nav.leaveProject()}
    >{t("back.to", { where: t(SCREEN_LABEL[nav.origin]) })}</button
  >
  <Sigil
    cells={view.cells}
    progress={view.progress}
    color="var(--c-{p.domain})"
    px={4}
    live={view.live}
    frame={false}
  />
  <h2><bdi>{p.title}</bdi></h2>
  <span class="pill" style="--c:var(--{STAGE_COLOR[view.stage]})"
    >{t(`stage.${view.stage}` as Key)}</span
  >
  <Avatars {view} />
  {#each view.liveOthers as who (who)}
    <span class="pill" style="--c:var(--{OTHER_COLOR})">{t("here.now", { who: isolate(who) })}</span
    >
  {/each}
  <span class="grow"></span>
  {#if view.plan}
    <span class="mono">{t("plan.count", { a: view.plan.done, b: view.plan.total })}</span>
    <Cells done={view.plan.done} total={view.plan.total} color="c-{p.domain}" />
  {/if}
</div>
{#if p.oneLiner}<p class="one" dir="auto">{p.oneLiner}</p>{/if}

<style>
  .one {
    color: var(--fg2);
    margin-top: -8px;
  }
</style>
