<script lang="ts">
  import { isolate } from "$lib/format";
  import { runNow } from "$lib/moves";
  import { day } from "$lib/stores/day.svelte";
  import type { Flash } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import MoveButtons from "../shared/MoveButtons.svelte";

  interface Props {
    flash: Flash;
  }
  let { flash }: Props = $props();
  // What the run offers next, so finishing here leads straight on without a detour through Today.
  const next = $derived(runNow(day.stops));
</script>

<div class="banner flash" style="--c:var(--green)">
  <div class="m">
    <b>{t("flash.done")}</b>
    <span dir="auto">{flash.text}</span>
    {#if next}
      {t("flash.next", { t: isolate(next.move.text), p: isolate(next.view.project.title) })}
    {/if}
  </div>
  {#if next}
    <MoveButtons projectId={next.view.project.id} move={next.move} small />
  {:else}
    <button class="btn sm" onclick={() => nav.go("today")}>{t("flash.back")}</button>
  {/if}
</div>
