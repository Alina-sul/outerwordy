<script lang="ts">
  import type { Move } from "$lib/types";
  import { OTHER_COLOR } from "$lib/constants";
  import { isolate } from "$lib/format";
  import { takenByOther } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Avatar from "./Avatar.svelte";
  import KindPill from "./KindPill.svelte";
  import MoveButtons from "./MoveButtons.svelte";
  import MoveMark from "./MoveMark.svelte";

  interface Props {
    projectId: string;
    move: Move;
  }
  let { projectId, move }: Props = $props();
  const done = $derived(move.state === "done");
  const others = $derived(takenByOther(move, field.login));
  const who = $derived(done ? move.doneBy : move.by);
</script>

<div class="mrow" class:done>
  <MoveMark {move} />
  <span class="tt" dir="auto">{move.text}</span>
  {#if move.state === "doing"}
    <span class="pill" style="--c:var(--{others ? OTHER_COLOR : 'cyan'})"
      >{others ? t("move.takenBy", { who: isolate(move.by ?? "") }) : t("move.doing")}</span
    >
  {:else if move.state === "back"}
    <span class="pill" style="--c:var(--amber)">{t("move.back")}</span>
  {/if}
  {#if !done}<KindPill {move} />{/if}
  <span class="mono" dir="ltr">{move.size}</span>
  {#if who}<Avatar login={who} />{/if}
  <span class="row"><MoveButtons {projectId} {move} small /></span>
</div>
