<script lang="ts">
  import { BUDGETS, BUDGET_CAPS } from "$lib/constants";
  import { dayLabel } from "$lib/format";
  import { day } from "$lib/stores/day.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import PickCard from "./PickCard.svelte";

  const lang = $derived(field.config?.lang ?? "en");
  const date = $derived(field.today ? dayLabel(field.today.date, lang) : "");
</script>

<div class="head">
  <h2><b>▶</b> {t("nav.today")}</h2>
  <p>{date} · {t("today.pick.sub")}</p>
</div>

<div class="panel tint stack" style="--c:var(--cyan)">
  <div class="pixel lab flat">{t("today.budget")}</div>
  <div class="seg" role="group" aria-label={t("today.budget")}>
    {#each BUDGETS as b (b)}
      <button
        class:on={day.budget === b}
        aria-pressed={day.budget === b}
        onclick={() => day.setBudget(b)}>{t(`budget.${b}` as Key, { n: BUDGET_CAPS[b] })}</button
      >
    {/each}
  </div>
</div>

<div class="lane stack" style="--c:var(--violet)">
  <div class="pixel lab flat">
    {t("today.projects")}<span class="mono">{t("today.projects.hint")}</span>
  </div>
  {#if day.offered.length}
    <div class="tiles">
      {#each day.offered as offer (offer.view.project.id)}
        <PickCard {offer} />
      {/each}
    </div>
  {:else}
    <p class="mono">{t("today.none")}</p>
  {/if}
</div>

<div class="row">
  {#if day.drafting}
    <i class="dot spin" style="--c:var(--violet)"></i>
    <b>{t("today.claude.running", { a: day.drafted, b: day.drafting })}</b>
  {:else}
    <button class="btn big" onclick={() => day.planWithClaude()}>{t("today.claude")}</button>
    <button class="btn t" style="--c:var(--cyan)" onclick={() => day.build()}
      >{t("today.build")}</button
    >
    <button class="btn quiet" onclick={() => day.pickForMe()}>{t("today.skip")}</button>
  {/if}
  <span class="mono">{t("today.summary", { a: day.picks.length, b: BUDGET_CAPS[day.budget] })}</span
  >
</div>
