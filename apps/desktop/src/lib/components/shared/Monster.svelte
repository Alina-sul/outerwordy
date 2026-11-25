<script lang="ts">
  import type { Mood } from "$lib/terminal/types";
  import type { ProjectView } from "$lib/types";
  import Sigil from "./Sigil.svelte";

  interface Props {
    /** The app whose creature this is; a session of an unknown app shows a blank tile. */
    view: ProjectView | undefined;
    mood: Mood;
    px?: number;
  }
  let { view, mood, px = 4 }: Props = $props();

  // The mark says the mood in one glyph, so it reads without colour and without motion.
  const MARK: Record<Mood, string> = { needs: "!", running: "··", ready: "?", resting: "z" };
  const COLOR: Record<Mood, string> = {
    needs: "amber",
    running: "cyan",
    ready: "violet",
    resting: "fg3",
  };
</script>

<span class="monster {mood}" style="--px:{px}px; --c:var(--{COLOR[mood]})">
  <span class="body">
    {#if view}
      <Sigil
        cells={view.cells}
        progress={Math.max(view.progress, 0.35)}
        color="var(--c-{view.project.domain})"
        {px}
        frame={false}
      />
    {:else}
      <span class="blank"></span>
    {/if}
  </span>
  <span class="mark pixel" aria-hidden="true">{MARK[mood]}</span>
</span>

<style>
  .monster {
    position: relative;
    display: inline-block;
    flex: none;
    inline-size: calc(var(--px) * 8);
    block-size: calc(var(--px) * 8);
  }
  .body {
    display: block;
  }
  .blank {
    display: block;
    inline-size: 100%;
    block-size: calc(var(--px) * 8);
    border-radius: 3px;
    background: var(--dim);
  }
  .mark {
    position: absolute;
    inset-block-start: -6px;
    inset-inline-end: -8px;
    padding: 1px 4px;
    border-radius: 4px;
    font-size: 8px;
    letter-spacing: 0;
    line-height: 1.4;
    color: var(--on-accent);
    background: var(--c);
  }
  /* A creature that needs you hops; one that is working bobs. Nothing else in the rail moves. */
  .needs .body {
    animation: hop 0.7s steps(2) infinite;
  }
  .running .body {
    animation: bob 1.2s steps(2) infinite;
  }
  .resting .body {
    opacity: 0.55;
  }
  @keyframes hop {
    50% {
      transform: translateY(-4px);
    }
  }
  @keyframes bob {
    50% {
      transform: translateY(2px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .body {
      animation: none !important;
    }
  }
</style>
