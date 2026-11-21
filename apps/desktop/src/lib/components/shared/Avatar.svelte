<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { initial } from "$lib/format";

  interface Props {
    login: string;
    size?: number;
    dim?: boolean;
    /** Marks the person as in the app right now. */
    live?: boolean;
  }
  let { login, size = 20, dim = false, live = false }: Props = $props();
  const url = $derived(field.people.find((p) => p.login === login)?.avatarUrl);
  // Cyan is me and sky is the other person everywhere, so letters stay telling when GitHub is offline.
  const color = $derived(login === field.login ? "cyan" : "sky");
</script>

<span class="av" class:dim class:live style="width:{size}px;height:{size}px;--c:var(--{color})">
  {#if url}
    <img src={url} alt={login} width={size} height={size} />
  {:else}
    <span class="letter" role="img" aria-label={login} style="font-size:{Math.round(size * 0.55)}px"
      >{initial(login)}</span
    >
  {/if}
</span>

<style>
  .av {
    display: inline-grid;
    place-items: center;
    border-radius: 5px;
    flex: none;
    position: relative;
    background: var(--c);
  }
  img {
    width: 100%;
    height: 100%;
    border-radius: inherit;
    object-fit: cover;
    image-rendering: pixelated;
  }
  .letter {
    font: 700 11px/1 var(--mono);
    color: var(--on-accent);
  }
  .dim {
    opacity: 0.3;
  }
  .live::after {
    content: "";
    position: absolute;
    inset-block-start: -3px;
    inset-inline-end: -3px;
    width: 7px;
    height: 7px;
    border-radius: 2px;
    background: var(--green);
    box-shadow: 0 0 0 2px var(--surface);
  }
</style>
