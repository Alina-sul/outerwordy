<script lang="ts">
  import { rail } from "$lib/stores/rail.svelte";
  import GroupHead from "./GroupHead.svelte";
  import MoreRows from "./MoreRows.svelte";
  import OutsideRowItem from "./OutsideRowItem.svelte";
  import { removeOutside, type OutsideRow } from "./outsideRows";

  interface Props {
    /** The rail section's id, for folding, paging and choosing. */
    group: string;
    label: string;
    /** The section's tint, a colour token name. */
    color: string;
    rows: OutsideRow[];
  }
  let { group, label, color, rows }: Props = $props();

  const drawn = $derived(rail.page(group, rows));
  const remove = (keys: string[]) => removeOutside(rows.filter((row) => keys.includes(row.key)));
</script>

{#if rows.length}
  <div class="out tint" style="--c:var(--{color})">
    <GroupHead {group} {label} keys={rows.map((row) => row.key)} ondelete={remove} />
    {#each drawn as row (row.key)}
      <OutsideRowItem {row} {group} />
    {/each}
    <MoreRows {group} total={rows.length} drawn={drawn.length} />
  </div>
{/if}

<style>
  .out {
    border-radius: 12px;
    padding: 9px;
    display: flex;
    flex-direction: column;
    gap: 7px;
    text-align: start;
  }
</style>
