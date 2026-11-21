<script lang="ts">
  import { HATCHING_FROM, LEVEL_CELLS, XP_PER_LEVEL, XP_PER_SIZE } from "$lib/constants";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Cells from "../shared/Cells.svelte";
  import ProjectTile from "../shared/ProjectTile.svelte";
  import TwoOfYou from "./TwoOfYou.svelte";
  import WeekRow from "./WeekRow.svelte";

  const today = $derived(field.today);
  const mine = $derived(today?.me.standing);
  const closest = $derived(
    field.projects
      .filter((v) => v.stage !== "shelf" && v.progress >= HATCHING_FROM)
      .sort((a, b) => b.progress - a.progress),
  );
  const hatched = $derived(field.byStage("shelf"));
</script>

<section class="screen">
  <div class="head">
    <h2><b>▶</b> {t("nav.hatchery")}</h2>
    <p>{t("hatch.sub")}</p>
  </div>

  {#if today && mine}
    <div class="tiles wide">
      <div class="panel tint stack tight" style="--c:var(--pink)">
        <div class="pixel lab flat">{t("hatch.level", { n: mine.level })}</div>
        <div class="row">
          <Cells
            done={Math.round((mine.intoLevel / XP_PER_LEVEL) * LEVEL_CELLS)}
            total={LEVEL_CELLS}
            color="pink"
          />
          <span class="mono">{t("hatch.xp", { n: mine.intoLevel, of: XP_PER_LEVEL })}</span>
        </div>
        <div class="mono">
          {t("hatch.rule", { s: XP_PER_SIZE.S, m: XP_PER_SIZE.M, l: XP_PER_SIZE.L })}
        </div>
      </div>
      <div class="panel tint stack tight" style="--c:var(--coral)">
        <div class="pixel lab flat">{t("hatch.streak", { n: mine.streak })}</div>
        <div class="mono">{t("hatch.streak.rule")}</div>
      </div>
      <TwoOfYou {today} />
    </div>

    <div class="panel tint" style="--c:var(--violet)">
      <div class="pixel lab">{t("hatch.week")}</div>
      <WeekRow date={today.date} week={mine.week} />
    </div>
  {/if}

  <div class="lane" style="--c:var(--green)">
    <div class="pixel lab"><i class="bar"></i>{t("hatch.closest")}</div>
    {#if closest.length}
      <div class="tiles">
        {#each closest as view (view.project.id)}<ProjectTile {view} />{/each}
      </div>
    {:else}
      <p class="mono">{t("stage.empty")}</p>
    {/if}
  </div>
  <div class="lane" style="--c:var(--cyan)">
    <div class="pixel lab"><i class="bar"></i>{t("hatch.hatched")}</div>
    {#if hatched.length}
      <div class="tiles">
        {#each hatched as view (view.project.id)}<ProjectTile {view} />{/each}
      </div>
    {:else}
      <p class="mono">{t("stage.empty")}</p>
    {/if}
  </div>
</section>
