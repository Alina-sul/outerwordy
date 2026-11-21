<script lang="ts">
  import { DAY_COLOR } from "$lib/constants";
  import Cells from "../shared/Cells.svelte";
  import DayCreature from "../shared/DayCreature.svelte";

  interface Props {
    /** What the day's creature is grown from. */
    seed: string;
    progress: number;
    done: number;
    total: number;
    label: string;
    sub: string;
    /** A colour token name. */
    color?: string;
  }
  let { seed, progress, done, total, label, sub, color = DAY_COLOR }: Props = $props();
</script>

<div class="panel tint daycard" style="--c:var(--{color})">
  <DayCreature {seed} {progress} {color} />
  <div class="pixel lab flat">{label}</div>
  <div class="mono">{sub}</div>
  <Cells {done} {total} {color} />
</div>
