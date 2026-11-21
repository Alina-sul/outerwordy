<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    label: string;
    count?: string | number;
    open?: boolean;
    children: Snippet;
  }
  let { label, count, open = $bindable(false), children }: Props = $props();
</script>

<div class="drawer" class:open>
  <button class="toggle" onclick={() => (open = !open)}>
    <span>{label}</span>
    <span class="mono">{count ?? ""} <i>{open ? "–" : "+"}</i></span>
  </button>
  {#if open}
    <div class="body">{@render children()}</div>
  {/if}
</div>

<style>
  .drawer {
    border-top: 1px solid var(--line);
    padding: 12px 0;
  }
  .drawer:last-child {
    border-bottom: 1px solid var(--line);
  }
  .toggle {
    display: flex;
    justify-content: space-between;
    align-items: center;
    width: 100%;
    font-size: 13px;
    font-weight: 500;
  }
  .toggle i {
    font-style: normal;
    display: inline-block;
    width: 12px;
    text-align: end;
  }
  .body {
    display: grid;
    gap: 8px;
    padding-top: 12px;
    font-size: 12.5px;
    color: var(--fg2);
  }
</style>
