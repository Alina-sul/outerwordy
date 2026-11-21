<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import type { Term } from "$lib/terminal/types";

  interface Props {
    term: Term;
  }
  let { term }: Props = $props();
  const todos = $derived(term.state?.todos ?? []);
</script>

<!-- Claude's own list for the turn, kept apart from the project's moves so the two never mix. -->
{#if todos.length}
  <aside class="panel tint" style="--c:var(--violet)">
    <div class="pixel lab">{t("term.todos")}</div>
    {#each todos as todo, i (i)}
      <div class="mv" class:done={todo.done}>
        <span class="box" class:on={todo.done} aria-hidden="true">{todo.done ? "✓" : ""}</span>
        <span dir="auto">{todo.text}</span>
      </div>
    {/each}
  </aside>
{/if}
