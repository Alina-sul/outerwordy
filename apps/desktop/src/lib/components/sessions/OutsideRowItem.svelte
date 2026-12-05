<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { bulk } from "$lib/stores/bulk.svelte";
  import Monster from "../shared/Monster.svelte";
  import ChooseMark from "./ChooseMark.svelte";
  import DeleteSession from "./DeleteSession.svelte";
  import { removeOutside, type OutsideRow } from "./outsideRows";

  interface Props {
    row: OutsideRow;
    /** The rail section it sits in; choosing there toggles it instead of opening it. */
    group: string;
  }
  let { row, group }: Props = $props();

  let opening = $state(false);
  const choosing = $derived(bulk.choosing(group));

  async function open() {
    if (choosing) return bulk.toggle(row.key);
    opening = true;
    await row.open();
    opening = false;
  }
</script>

<div class="rel">
  <button
    class="orow"
    class:needs={row.mood === "needs"}
    class:on={row.on}
    aria-pressed={choosing ? undefined : row.on}
    class:chosen={choosing && bulk.has(row.key)}
    disabled={!choosing && (row.locked || opening)}
    onclick={open}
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
    <DeleteSession ondelete={() => removeOutside([row])} />
  {/if}
</div>

<style>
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
  .orow.on {
    background: var(--panel2);
    box-shadow: 0 0 0 1.5px var(--fg);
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
