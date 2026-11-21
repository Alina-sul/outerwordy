<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { nextMove, takenByOther } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import MoveMark from "../shared/MoveMark.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  // The sidebar is my checklist beside the terminal, so someone else's moves stay out of it.
  const moves = $derived(view.moves.filter((m) => !takenByOther(m, field.login)));
  const done = $derived(moves.filter((m) => m.state === "done").length);
  const current = $derived(nextMove(view, field.login));
</script>

<aside class="panel tint" style="--c:var(--cyan)">
  <div class="pixel lab">{t("session.moves", { a: done, b: moves.length })}</div>
  {#each moves as move (move.id)}
    <button
      class="mv"
      class:done={move.state === "done"}
      class:cur={move.id === current?.id}
      disabled={move.state === "done"}
      onclick={() => field.finishMove(view.project.id, move)}
    >
      <MoveMark {move} /><span dir="auto">{move.text}</span>
    </button>
  {:else}
    <p class="mono">{t("strip.none")}</p>
  {/each}
</aside>
