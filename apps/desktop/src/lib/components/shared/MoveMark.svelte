<script lang="ts">
  import type { Move } from "$lib/types";
  import { OTHER_COLOR } from "$lib/constants";
  import { takenByOther } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";

  interface Props {
    move: Move;
    /** The colour of the "doing" spinner when the move is shown on someone else's day. */
    theirs?: boolean;
  }
  let { move, theirs = false }: Props = $props();
  const other = $derived(theirs || takenByOther(move, field.login));
</script>

{#if move.state === "done"}
  <span class="box on" aria-hidden="true">✓</span>
{:else if move.state === "doing"}
  <i class="dot spin" style="--c:var(--{other ? OTHER_COLOR : 'cyan'})" aria-hidden="true"></i>
{:else if move.state === "back"}
  <span class="box half" aria-hidden="true"></span>
{:else}
  <span class="box" aria-hidden="true"></span>
{/if}
