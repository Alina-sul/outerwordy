<script lang="ts">
  import { SIZE_ESTIMATE, XP_PER_SIZE } from "$lib/constants";
  import { isolate } from "$lib/format";
  import type { RunStop } from "$lib/moves";
  import { day } from "$lib/stores/day.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Avatars from "../shared/Avatars.svelte";
  import KindPill from "../shared/KindPill.svelte";
  import MoveButtons from "../shared/MoveButtons.svelte";
  import Sigil from "../shared/Sigil.svelte";

  interface Props {
    stop: RunStop;
    /** The move's place in the run, counted from one. */
    index: number;
    total: number;
  }
  let { stop, index, total }: Props = $props();
  const p = $derived(stop.view.project);
  const move = $derived(stop.move);
  const doing = $derived(move.state === "doing");
</script>

<div class="now" class:doing>
  <div class="row">
    <span class="pixel count">{t(doing ? "run.doing" : "run.now", { a: index, b: total })}</span>
    <KindPill {move} />
  </div>
  <div class="row">
    <button aria-label={t("look", { p: isolate(p.title) })} onclick={() => nav.openSheet(p.id)}>
      <Sigil
        cells={stop.view.cells}
        progress={stop.view.progress}
        color="var(--c-{p.domain})"
        px={5}
        frame={false}
      />
    </button>
    <div class="grow">
      <div class="mono"><bdi>{p.title}</bdi> <Avatars view={stop.view} /></div>
      <h3 dir="auto">{move.text}</h3>
    </div>
  </div>
  {#if doing}
    <p class="why">{t(move.kind === "own" ? "run.doing.own" : "run.doing.claude")}</p>
  {/if}
  <div class="row">
    <MoveButtons projectId={p.id} {move} />
    {#if !doing}
      <button class="btn t" style="--c:var(--green)" onclick={() => field.finishMove(p.id, move)}
        >{t("run.already")}</button
      >
      <button class="btn quiet" onclick={() => day.skip(stop)}>{t("run.notToday")}</button>
    {/if}
    <span class="pill" style="--c:var(--pink)"
      ><bdi dir="ltr">{move.size}</bdi> · {t(SIZE_ESTIMATE[move.size])} ·
      <bdi dir="ltr">+{XP_PER_SIZE[move.size]} XP</bdi></span
    >
  </div>
</div>

<style>
  .count {
    color: var(--cyan);
  }
  .why {
    color: var(--fg2);
  }
</style>
