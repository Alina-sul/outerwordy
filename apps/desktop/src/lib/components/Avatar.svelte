<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { initial } from "$lib/format";

  interface Props {
    login: string;
    size?: number;
    dim?: boolean;
  }
  let { login, size = 16, dim = false }: Props = $props();
  const url = $derived(field.people.find((p) => p.login === login)?.avatarUrl);
  // The first two logins get the two accent colours, so letters stay telling when GitHub is offline.
  const idx = $derived(
    Math.max(
      0,
      field.people.findIndex((p) => p.login === login),
    ),
  );
</script>

{#if url}
  <img
    class="av"
    class:dim
    src={url}
    alt={login}
    title={login}
    width={size}
    height={size}
    style="width:{size}px;height:{size}px"
  />
{:else}
  <span
    class="av letter"
    class:dim
    title={login}
    style="width:{size}px;height:{size}px;font-size:{Math.round(
      size * 0.45,
    )}px;background:var(--c-{idx === 0 ? 'software' : idx === 1 ? 'electronics' : 'web'})"
    >{initial(login)}</span
  >
{/if}

<style>
  .av {
    display: inline-grid;
    place-items: center;
    border-radius: 2px;
    object-fit: cover;
    flex: none;
    image-rendering: pixelated;
  }
  .letter {
    font-family: var(--pixel);
    font-weight: 700;
    color: var(--on-accent);
  }
  .dim {
    opacity: 0.3;
  }
</style>
