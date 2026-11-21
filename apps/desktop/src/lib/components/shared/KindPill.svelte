<script lang="ts">
  import type { Move } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    move: Move;
  }
  let { move }: Props = $props();
  const own = $derived(move.kind === "own");
</script>

<span class="pill" style="--c:var(--{own ? 'coral' : 'violet'})"
  >{t(own ? "kind.own" : "kind.claude")}</span
>
