<script lang="ts">
  import type { PersonDay } from "$lib/types";
  import { OTHER_COLOR } from "$lib/constants";
  import { dayLabel, isolate } from "$lib/format";
  import { dayProgress, doneCount, resolveRun } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Avatar from "../shared/Avatar.svelte";
  import MoveMark from "../shared/MoveMark.svelte";
  import ProjectTile from "../shared/ProjectTile.svelte";
  import Sigil from "../shared/Sigil.svelte";
  import DayCard from "./DayCard.svelte";

  interface Props {
    person: PersonDay;
  }
  let { person }: Props = $props();

  const lang = $derived(field.config?.lang ?? "en");
  const who = $derived(isolate(person.login));
  const date = $derived(field.today?.date ?? "");
  const stops = $derived(resolveRun(person.run, field.projects));
  const done = $derived(doneCount(stops));
  const shared = $derived(
    field.projects.filter(
      (v) =>
        v.stage !== "shelf" &&
        [v.project.owner, ...v.project.collaborators].includes(person.login) &&
        [v.project.owner, ...v.project.collaborators].includes(field.login),
    ),
  );
</script>

<div class="banner" style="--c:var(--{OTHER_COLOR})">
  <div class="m row">
    <Avatar login={person.login} live={!!person.onProject} />
    <span>{t("day.banner", { who })}</span>
  </div>
  <button class="btn sm" onclick={() => nav.viewDay(null)}>{t("day.back")}</button>
</div>

<div class="head">
  <h2><b>▶</b> {t("day.title", { who })}</h2>
  <p>{date ? dayLabel(date, lang) : ""} · {t("run.count", { a: done, b: stops.length })}</p>
</div>

<div class="cols">
  <div class="stack">
    <div class="panel tint stack tight" style="--c:var(--{OTHER_COLOR})">
      <div class="pixel lab flat">{t("day.run")}</div>
      {#each stops as stop (stop.view.project.id + stop.move.id)}
        {@const p = stop.view.project}
        <button
          class="stop"
          class:done={stop.move.state === "done"}
          onclick={() => nav.openSheet(p.id)}
        >
          <MoveMark move={stop.move} theirs />
          <Sigil
            cells={stop.view.cells}
            progress={stop.view.progress}
            color="var(--c-{p.domain})"
            px={2}
            frame={false}
          />
          <span class="tt" dir="auto">{stop.move.text}</span>
          {#if stop.move.state === "doing"}
            <span class="pill" style="--c:var(--{OTHER_COLOR})">{t("day.doing")}</span>
          {/if}
          <bdi class="mono">{p.title}</bdi>
        </button>
      {:else}
        <p class="mono">{t("day.noRun")}</p>
      {/each}
    </div>
    <div class="lane" style="--c:var(--violet)">
      <div class="pixel lab"><i class="bar"></i>{t("day.shared")}</div>
      {#if shared.length}
        <div class="tiles">
          {#each shared as view (view.project.id)}<ProjectTile {view} />{/each}
        </div>
      {:else}
        <p class="mono">{t("stage.empty")}</p>
      {/if}
    </div>
  </div>
  <aside class="stack">
    <DayCard
      seed="{person.login}-{date}"
      progress={dayProgress(stops)}
      {done}
      total={stops.length}
      label={t("day.creature", { who })}
      sub={t("standing.line", { a: person.standing.level, b: person.standing.streak })}
      color={OTHER_COLOR}
    />
  </aside>
</div>
