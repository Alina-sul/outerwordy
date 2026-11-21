<script lang="ts">
  import { XP_PER_SIZE } from "$lib/constants";
  import { dayLabel } from "$lib/format";
  import { dayProgress, doneCount, openMoves, runNow, type RunStop } from "$lib/moves";
  import { day } from "$lib/stores/day.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import KindPill from "../shared/KindPill.svelte";
  import MoveMark from "../shared/MoveMark.svelte";
  import Sigil from "../shared/Sigil.svelte";
  import NeedsStrip from "../terminal/NeedsStrip.svelte";
  import DayCard from "./DayCard.svelte";
  import NowCard from "./NowCard.svelte";
  import OtherNow from "./OtherNow.svelte";
  import ParkIdea from "./ParkIdea.svelte";

  let showLater = $state(false);

  const lang = $derived(field.config?.lang ?? "en");
  const stops = $derived(day.stops);
  const now = $derived(runNow(stops));
  const done = $derived(doneCount(stops));
  const inRun = (s: RunStop) =>
    stops.some((x) => x.view.project.id === s.view.project.id && x.move.id === s.move.id);
  // Everything still open that was left out of today on purpose.
  const later = $derived(
    field.projects
      .filter((view) => view.stage !== "shelf")
      .flatMap((view) => openMoves(view, field.login).map((move) => ({ view, move })))
      .filter((s) => !inRun(s)),
  );
</script>

<div class="head">
  <h2><b>▶</b> {t("nav.today")}</h2>
  <p>
    {field.today ? dayLabel(field.today.date, lang) : ""} · {t("run.count", {
      a: done,
      b: stops.length,
    })}
  </p>
  <button class="btn quiet sm" onclick={() => day.replan()}>{t("run.change")}</button>
</div>

<div class="cols">
  <div class="stack">
    <NeedsStrip />
    {#if !now}
      <div class="banner flash" style="--c:var(--green)">
        <div class="m"><b>{t("run.cleared")}</b> {t("run.cleared.sub", { n: done })}</div>
        <button class="btn t sm" style="--c:var(--cyan)" onclick={() => day.bonus()}
          >{t("run.bonus")}</button
        >
        <button class="btn pinkb sm" onclick={() => nav.go("hatchery")}>{t("run.grew")}</button>
      </div>
    {/if}
    <ol class="trail">
      {#each stops as stop, i (stop.view.project.id + stop.move.id)}
        {@const p = stop.view.project}
        {#if stop.move.state === "done"}
          <li class="stop done">
            <span class="box on" aria-hidden="true">✓</span>
            <span class="tt" dir="auto">{stop.move.text}</span>
            <span class="mono"
              ><bdi>{p.title}</bdi> · <bdi dir="ltr">+{XP_PER_SIZE[stop.move.size]}</bdi></span
            >
          </li>
        {:else if stop === now}
          <li><NowCard {stop} index={i + 1} total={stops.length} /></li>
        {:else}
          <li>
            <button class="stop next" onclick={() => nav.openProject(p.id, "moves")}>
              <MoveMark move={stop.move} />
              <Sigil
                cells={stop.view.cells}
                progress={stop.view.progress}
                color="var(--c-{p.domain})"
                px={2}
                frame={false}
              />
              <span class="tt" dir="auto">{stop.move.text}</span>
              {#if stop.move.state === "back"}
                <span class="pill" style="--c:var(--amber)">{t("move.back")}</span>
              {/if}
              <KindPill move={stop.move} />
              <span class="mono"><bdi>{p.title}</bdi> · <bdi dir="ltr">{stop.move.size}</bdi></span>
            </button>
          </li>
        {/if}
      {/each}
    </ol>
    <div class="row">
      <button
        class="btn quiet sm"
        aria-expanded={showLater}
        onclick={() => (showLater = !showLater)}
        >{t(showLater ? "run.later.hide" : "run.later.show", { n: later.length })}</button
      >
    </div>
    {#if showLater}
      <div class="panel stack tight">
        {#each later as s (s.view.project.id + s.move.id)}
          <button class="stop" onclick={() => nav.openProject(s.view.project.id, "moves")}>
            <MoveMark move={s.move} />
            <span class="tt" dir="auto">{s.move.text}</span>
            <bdi class="mono">{s.view.project.title}</bdi>
          </button>
        {/each}
      </div>
    {/if}
  </div>

  <aside class="stack">
    <DayCard
      seed={field.today?.date ?? ""}
      progress={dayProgress(stops)}
      {done}
      total={stops.length}
      label={t("run.creature")}
      sub={t("run.creature.sub", { a: done, b: stops.length })}
    />
    {#each field.today?.others ?? [] as person (person.login)}
      <OtherNow {person} />
    {/each}
    <ParkIdea prefer={now?.view.project.id} />
  </aside>
</div>
