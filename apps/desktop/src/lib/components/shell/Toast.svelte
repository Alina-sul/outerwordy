<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
</script>

<div class="toast" aria-live="polite">
  {#if field.toast}<span dir="auto">{field.toast}</span>{/if}
</div>

<style>
  .toast {
    position: fixed;
    inset-inline: 0;
    bottom: 18px;
    display: flex;
    justify-content: center;
    pointer-events: none;
    z-index: 50;
    padding-inline: 16px;
  }
  span {
    background: var(--fg);
    color: var(--bg);
    padding: 9px 16px;
    border-radius: 999px;
    font-weight: 500;
    font-size: 13px;
    max-width: 70%;
    animation: pop 0.18s;
  }
</style>
