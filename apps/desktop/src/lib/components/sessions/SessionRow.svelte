<script lang="ts">
  import { terms } from "$lib/stores/terms.svelte";
  import type { Term } from "$lib/terminal/types";
  import ContextMeter from "../terminal/ContextMeter.svelte";
  import StatePill from "../terminal/StatePill.svelte";

  interface Props {
    term: Term;
    /** The project's title. */
    title: string;
    /** Whether this row's terminal is the one on screen. */
    on: boolean;
    onpick: () => void;
  }
  let { term, title, on, onpick }: Props = $props();
  const siblings = $derived(terms.forProject(term.project));
</script>

<div class="srow" class:on>
  <button class="main" aria-pressed={on} onclick={onpick}>
    <StatePill {term} dotOnly />
    <span class="tx">
      <b><bdi>{title}</bdi></b>
      <span class="mono" dir="ltr"
        >{term.kind}{siblings.length > 1
          ? ` · ${siblings.indexOf(term) + 1}/${siblings.length}`
          : ""}{term.state?.tool ? ` · ${term.state.tool}` : ""}</span
      >
    </span>
  </button>
  <!-- Compact shows on a row only once it matters, so a heavy session can be trimmed unopened. -->
  <ContextMeter {term} compactWhenHeavy />
</div>

<style>
  .srow {
    display: flex;
    gap: 8px;
    align-items: center;
    flex-wrap: wrap;
    border-radius: 10px;
    padding: 4px 6px;
  }
  .srow.on {
    background: color-mix(in srgb, var(--violet) 18%, transparent);
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--violet) 45%, transparent);
  }
  .main {
    flex: 1;
    min-inline-size: 0;
    display: flex;
    gap: 9px;
    align-items: center;
    padding: 5px 4px;
  }
  .tx {
    min-inline-size: 0;
    display: grid;
  }
  .tx b {
    font-weight: 500;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
</style>
