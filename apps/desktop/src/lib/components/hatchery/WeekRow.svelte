<script lang="ts">
  import { WEEK_FULL_MOVES, WEEK_PARTIAL_MOVES, WEEK_PARTIAL_PROGRESS } from "$lib/constants";
  import { weekdayLabel, weekEnding } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import DayCreature from "../shared/DayCreature.svelte";

  interface Props {
    /** Today, `YYYY-MM-DD`: the last day of the row. */
    date: string;
    /** Finished moves per day for the seven days ending today. */
    week: number[];
  }
  let { date, week }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");
  const days = $derived(weekEnding(date));

  /** How much of a day's creature shows for the moves finished that day. */
  const reveal = (moves: number) =>
    moves >= WEEK_FULL_MOVES ? 1 : moves >= WEEK_PARTIAL_MOVES ? WEEK_PARTIAL_PROGRESS : 0;
</script>

<div class="week">
  {#each days as d, i (d)}
    <div>
      <DayCreature seed={d} progress={reveal(week[i] ?? 0)} px={5} />
      <span class="mono"
        >{weekdayLabel(d, lang)}{#if d === date}
          · {t("today.word")}{/if}</span
      >
    </div>
  {/each}
</div>
