<script lang="ts">
  import { DAY_COLOR, DAY_SPECIES } from "$lib/constants";
  import { sigilPreview } from "$lib/species";
  import Sigil from "./Sigil.svelte";

  interface Props {
    /** What the creature is grown from: a date, or a login and a date. */
    seed: string;
    progress: number;
    px?: number;
    /** A colour token name. */
    color?: string;
  }
  let { seed, progress, px = 13, color = DAY_COLOR }: Props = $props();
  const cells = $derived(sigilPreview(DAY_SPECIES, seed));
</script>

<Sigil {cells} {progress} color="var(--{color})" {px} frame={false} />
