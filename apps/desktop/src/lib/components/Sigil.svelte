<script lang="ts">
  import type { Cell } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    cells: Cell[];
    progress: number;
    color: string;
    px?: number;
    live?: boolean;
    frame?: boolean;
  }
  let { cells, progress, color, px = 6, live = false, frame = true }: Props = $props();

  const shown = $derived(Math.round(cells.length * progress));
  // Eyes contrast with the body: pink by default, cyan on pink bodies, plain text colour on warm ones.
  const eye = $derived(
    color.includes("music")
      ? "var(--cyan)"
      : /design|learning/.test(color)
        ? "var(--fg)"
        : "var(--pink)",
  );
  const shadow = (list: Cell[], paint: (c: Cell) => string) =>
    list.map((c) => `calc(var(--px) * ${c.x}) calc(var(--px) * ${c.y}) 0 0 ${paint(c)}`).join(",");
  const on = $derived(shadow(cells.slice(0, shown), (c) => (c.eye ? eye : color)));
  const off = $derived(shadow(cells.slice(shown), () => "var(--dim)"));
</script>

<span
  class="sigil"
  class:frame
  style="--px:{px}px; --ink:{color}; --prog:{progress}"
  data-tip={frame ? t("frame.tip") : undefined}
>
  {#if off}<i style="box-shadow:{off}"></i>{/if}
  {#if on}<i style="box-shadow:{on}"></i>{/if}
  {#if live}<b class="live" data-tip={t("live.tip")}></b>{/if}
</span>

<style>
  .sigil {
    display: inline-block;
    position: relative;
    width: calc(var(--px) * 8);
    height: calc(var(--px) * 8);
    flex: none;
  }
  .sigil i {
    position: absolute;
    inset-inline-start: 0;
    top: 0;
    width: var(--px);
    height: var(--px);
  }
  /* box-shadow offsets are physical; pin the paint origin to the left even in RTL */
  :global([dir="rtl"]) .sigil i {
    inset-inline-start: auto;
    left: 0;
  }
  .frame::before {
    content: "";
    position: absolute;
    inset: calc(var(--px) * -1);
    border: 1px solid var(--line2);
    border-radius: 2px;
  }
  .frame::after {
    content: "";
    position: absolute;
    left: calc(var(--px) * -1);
    bottom: calc(var(--px) * -1);
    height: 2px;
    width: calc(var(--prog) * (100% + var(--px) * 2));
    background: var(--ink);
    border-radius: 1px;
  }
  .live {
    position: absolute;
    top: calc(var(--px) * -1 - 3px);
    inset-inline-end: calc(var(--px) * -1 - 3px);
    width: 7px;
    height: 7px;
    background: var(--green);
    box-shadow: 0 0 8px var(--green);
    animation: blink 1.2s steps(1) infinite;
  }
  @keyframes blink {
    50% {
      opacity: 0.2;
    }
  }
</style>
