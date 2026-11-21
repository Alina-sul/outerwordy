<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Sigil from "../shared/Sigil.svelte";
  import StatePill from "../terminal/StatePill.svelte";

  interface Props {
    /** The project on screen, marked in the strip. */
    current: string;
  }
  let { current }: Props = $props();
  const recent = $derived(nav.recent.flatMap((id) => field.find(id) ?? []));
</script>

{#if recent.length > 1}
  <nav class="recent" aria-label={t("recent.label")}>
    {#each recent as view (view.project.id)}
      {@const on = view.project.id === current}
      {@const session = terms.busy(view.project.id)}
      <button
        class="chip"
        class:on
        aria-current={on ? "page" : undefined}
        style="--c:var(--c-{view.project.domain})"
        onclick={() => nav.openProject(view.project.id)}
      >
        <Sigil
          cells={view.cells}
          progress={view.progress}
          color="var(--c-{view.project.domain})"
          px={2}
          frame={false}
        />
        <bdi>{view.project.title}</bdi>
        {#if session}<StatePill term={session} dotOnly />{/if}
      </button>
    {/each}
    <kbd>⌃⇥</kbd>
  </nav>
{/if}

<style>
  .recent {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    align-items: center;
  }
</style>
