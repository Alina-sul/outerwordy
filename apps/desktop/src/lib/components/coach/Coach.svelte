<script lang="ts">
  import { onMount } from "svelte";
  import type { Finding, FindingKind } from "$lib/coach/types";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { coach } from "$lib/stores/coach.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";

  // One colour per kind of thing a suggestion creates.
  const COLOR: Record<FindingKind, string> = { rule: "cyan", skill: "violet", claudeMd: "amber" };
  /** The finding being turned into a session, so its button cannot be pressed twice. */
  let starting = $state<string | null>(null);

  const appTitle = (f: Finding) =>
    (f.project && field.find(f.project)?.project.title) || f.project || "";
  const title = (f: Finding) =>
    f.kind === "claudeMd"
      ? t("coach.claudeMd.title", { p: appTitle(f) })
      : t(`coach.${f.id}.title` as Key);
  const why = (f: Finding) =>
    f.kind === "claudeMd"
      ? t("coach.claudeMd.why")
      : t(`coach.${f.id}.why` as Key, { n: f.sessions });

  async function create(finding: Finding) {
    starting = finding.id;
    if (!(await coach.create(finding))) field.say(terms.error ?? t("coach.failed"));
    starting = null;
  }

  // Opening the screen looks again: a rule added a minute ago should already be gone from it.
  onMount(() => void coach.load());
</script>

<div class="page">
  <div class="head">
    <h2><b>▶</b> {t("nav.coach")}</h2>
    <p>{t("coach.sub")}</p>
  </div>
  {#if coach.error}<p class="mono" dir="auto">{coach.error}</p>{/if}
  {#if !coach.open.length}
    <p class="mono">{t("coach.empty")}</p>
  {:else}
    <div class="cards">
      {#each coach.open as finding (finding.id)}
        <article class="panel tint" style="--c:var(--{COLOR[finding.kind]})">
          <div class="row">
            <span class="pill">{t(`coach.kind.${finding.kind}`)}</span>
            <span class="pill" style="--c:var(--fg2)"
              ><bdi>{finding.project ? appTitle(finding) : t("coach.scope.all")}</bdi></span
            >
          </div>
          <h3 dir="auto">{title(finding)}</h3>
          <p dir="auto">{why(finding)}</p>
          <p class="makes">{t(`coach.makes.${finding.kind}`)}</p>
          <div class="row acts">
            <button
              class="btn fin"
              disabled={starting === finding.id}
              onclick={() => create(finding)}>{t("coach.create")}</button
            >
            <button class="btn ghost" onclick={() => coach.snooze(finding.id)}
              >{t("coach.later")}</button
            >
          </div>
        </article>
      {/each}
    </div>
  {/if}
</div>

<style>
  .page {
    padding: 20px 22px 26px;
    display: flex;
    flex-direction: column;
    gap: 16px;
    block-size: 100%;
    overflow: auto;
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 12px;
    align-items: stretch;
  }
  article {
    display: flex;
    flex-direction: column;
    gap: 9px;
  }
  h3 {
    font-size: 16px;
    font-weight: 600;
    line-height: 1.3;
  }
  p {
    color: var(--fg2);
    font-size: 13.5px;
  }
  .makes {
    color: var(--fg);
    padding: 8px 10px;
    border-radius: 8px;
    background: var(--bg);
  }
  .acts {
    margin-block-start: auto;
    padding-block-start: 4px;
  }
</style>
