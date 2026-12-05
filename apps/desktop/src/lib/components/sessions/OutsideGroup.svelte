<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { bulk } from "$lib/stores/bulk.svelte";
  import { rail } from "$lib/stores/rail.svelte";
  import Monster from "../shared/Monster.svelte";
  import ChooseMark from "./ChooseMark.svelte";
  import DeleteSession from "./DeleteSession.svelte";
  import GroupHead from "./GroupHead.svelte";
  import MoreRows from "./MoreRows.svelte";
  import type { OutsideRow } from "./outsideRow";

  interface Props {
    /** The rail section's id, for folding, paging and choosing. */
    group: string;
    label: string;
    /** The section's tint, a colour token name. */
    color: string;
    rows: OutsideRow[];
    /** Deletes the chosen rows. */
    ondelete: (keys: string[]) => Promise<void>;
  }
  let { group, label, color, rows, ondelete }: Props = $props();

  const drawn = $derived(rail.page(group, rows));
  let opening = $state<string | null>(null);
  const choosing = $derived(bulk.choosing(group));

  async function open(row: OutsideRow) {
    if (choosing) return bulk.toggle(row.key);
    opening = row.key;
    await row.open();
    opening = null;
  }
</script>

{#if rows.length}
  <div class="out tint" style="--c:var(--{color})">
    <GroupHead {group} {label} keys={rows.map((row) => row.key)} {ondelete} />
    {#each drawn as row (row.key)}
      <div class="rel">
        <button
          class="orow"
          class:needs={row.mood === "needs"}
          class:chosen={choosing && bulk.has(row.key)}
          disabled={!choosing && (row.locked || opening === row.key)}
          onclick={() => open(row)}
        >
          <Monster view={row.app} mood={row.mood} px={3} />
          <span class="tx">
            {#if row.app}<span class="mono app"><bdi>{row.app.project.title}</bdi></span>{/if}
            <b dir="auto">{row.title ?? t("sessions.noGoal")}</b>
            <span class="line">{row.line}</span>
          </span>
        </button>
        {#if choosing}
          <ChooseMark chosen={bulk.has(row.key)} />
        {:else}
          <DeleteSession ondelete={row.remove} />
        {/if}
      </div>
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
  .rel {
    position: relative;
  }
  .orow {
    display: flex;
    gap: 10px;
    align-items: center;
    inline-size: 100%;
    text-align: start;
    border-radius: 10px;
    padding: 7px 9px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--line);
    padding-inline-end: 26px;
  }
  .orow.needs {
    box-shadow: 0 0 0 1.5px var(--amber);
  }
  .orow.needs .line {
    color: var(--amber);
  }
  .orow.chosen {
    box-shadow: 0 0 0 1.5px var(--pink);
  }
  .orow:disabled {
    opacity: 0.6;
  }
  .tx {
    flex: 1;
    min-inline-size: 0;
    display: grid;
  }
  .app {
    font-size: 11px;
  }
  .tx b {
    font-weight: 600;
    font-size: 13px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .line {
    font-size: 11.5px;
    color: var(--fg2);
  }
</style>
