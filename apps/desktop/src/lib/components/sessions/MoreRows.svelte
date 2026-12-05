<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { rail } from "$lib/stores/rail.svelte";

  interface Props {
    group: string;
    /** How many rows the section holds and how many it draws now. */
    total: number;
    drawn: number;
  }
  let { group, total, drawn }: Props = $props();
</script>

{#if !rail.isFolded(group) && drawn < total}
  <button class="btn quiet sm more" onclick={() => rail.more(group)}
    >{t("sessions.more", { n: total - drawn })}</button
  >
{/if}

<style>
  .more {
    justify-content: center;
  }
</style>
