<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { OVERVIEW_NOTES } from "$lib/constants";
  import { ago, isolate } from "$lib/format";
  import { nextMove } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Avatars from "../shared/Avatars.svelte";
  import Cells from "../shared/Cells.svelte";
  import NoteLine from "../shared/NoteLine.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();

  const p = $derived(view.project);
  const lang = $derived(field.config?.lang ?? "en");
  const next = $derived(nextMove(view, field.login)?.text ?? view.next);
  const others = $derived(field.sharedWith(view));
  const session = $derived(view.sessions[0]);
  const touched = $derived(
    [view.lastSessionAt, p.workedAt, p.touched?.at].filter(Boolean).sort().at(-1),
  );
  // Branch, uncommitted work and open PRs in one line, each part only when there is something to say.
  const repo = $derived(
    view.repo
      ? [
          isolate(view.repo.branch ?? "—"),
          t(view.repo.dirty ? "repo.dirty" : "repo.clean"),
          view.plan?.openPrs ? t("plan.openPrs", { n: view.plan.openPrs }) : "",
        ]
          .filter(Boolean)
          .join(" · ")
      : t("repo.none.short"),
  );
  const people = $derived.by(() => {
    if (!others.length) return t("shared.onlyYou");
    const here = view.liveOthers[0];
    if (here) return t("here.now", { who: isolate(here) });
    return t("shared.with", { who: others.map(isolate).join(", ") });
  });
</script>

<div class="card tint" style="--c:var(--cyan)">
  <div class="pixel lab">{t("sheet.stands")}</div>
  {#if view.plan}
    <div class="kv">
      <span class="pixel">{t("plan")}</span>
      <span>
        <Cells done={view.plan.done} total={view.plan.total} color="c-{p.domain}" />
        <span class="mono">{t("sheet.planCount", { a: view.plan.done, b: view.plan.total })}</span>
      </span>
    </div>
  {/if}
  <div class="kv">
    <span class="pixel">{t("next")}</span>
    <span>
      {#if next}<span dir="auto">{next}</span>{:else}<span class="mono">{t("sheet.noNext")}</span
        >{/if}
    </span>
  </div>
  {#if p.waitingOn}
    <div class="kv">
      <span class="pixel">{t("sheet.waiting")}</span>
      <span
        ><span dir="auto">{p.waitingOn}</span><span class="mono">{ago(p.waitingSince, lang)}</span
        ></span
      >
    </div>
  {/if}
  <div class="kv">
    <span class="pixel">{t("tab.session")}</span>
    <span>
      {#if !session}
        <span class="mono">{t("sheet.session.none")}</span>
      {:else if view.live}
        <span class="pill" style="--c:var(--green)">{t("sheet.session.live")}</span>
      {:else}
        <span class="mono">{t("sheet.session.last", { t: ago(session.lastAt, lang) })}</span>
      {/if}
      {#if session?.title}<span class="mono" dir="ltr">{session.title}</span>{/if}
    </span>
  </div>
  <div class="kv">
    <span class="pixel">{t("repo")}</span><span><span class="mono">{repo}</span></span>
  </div>
  <div class="kv">
    <span class="pixel">{t("touched")}</span>
    <span><span class="mono">{touched ? ago(touched, lang) : "—"}</span></span>
  </div>
  <div class="kv">
    <span class="pixel">{t("sheet.people")}</span>
    <span><Avatars {view} always /><span class="mono">{people}</span></span>
  </div>
</div>

{#if p.description ?? p.oneLiner}
  <div class="card">
    <div class="pixel lab">{t("sheet.what")}</div>
    <p class="what" dir="auto">{p.description ?? p.oneLiner}</p>
  </div>
{/if}

<div class="card tint" style="--c:var(--pink)">
  <div class="pixel lab">{t("sheet.comeBack")}</div>
  {#each view.notes.slice(0, OVERVIEW_NOTES) as note (note.id)}
    <NoteLine {note} meta />
  {:else}
    <p class="mono">{t("sheet.noNotes")}</p>
  {/each}
  {#if view.notes.length}
    <button class="btn quiet sm" onclick={() => nav.openSheet(p.id, "notebook")}
      >{t("sheet.allNotes", { n: view.notes.length })}</button
    >
  {/if}
</div>

<style>
  .what {
    white-space: pre-wrap;
    user-select: text;
  }
</style>
