<script lang="ts">
  import { focus } from "$lib/focus";
  import type { ProjectView, Stage } from "$lib/types";
  import { STAGES } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { ago, shortDate, shortId } from "$lib/format";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Sigil from "./Sigil.svelte";
  import Drawer from "./Drawer.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  const lang = $derived(field.config?.lang ?? "en");
  const latest = $derived(view.sessions[0]);

  let editingNext = $state(false);
  let nextDraft = $state("");
  let askingWait = $state(false);
  let waitDraft = $state("");
  let confirmDrop = $state(false);
  let planOpen = $state(true);

  function startNext() {
    nextDraft = p.next ?? "";
    editingNext = true;
  }
  async function saveNext() {
    editingNext = false;
    const next = nextDraft.trim();
    if (next !== (p.next ?? "")) await field.patch(p.id, { next: next || null });
  }
  async function setStage(s: Stage) {
    if (s === view.stage) return;
    if (s === "blocked") {
      waitDraft = p.waitingOn ?? "";
      askingWait = true;
      return;
    }
    await field.patch(p.id, { stage: s });
  }
  async function saveWait() {
    askingWait = false;
    const on = waitDraft.trim();
    if (on) await field.patch(p.id, { waitingOn: on, stage: "blocked" });
  }
  const continueLatest = () => field.continueInTerminal(p.id, latest?.id);
  function key(e: KeyboardEvent, save: () => void, cancel: () => void) {
    if (e.key === "Enter") save();
    if (e.key === "Escape") cancel();
  }
</script>

<section class="open" style="--ink: var(--c-{p.domain})">
  <button class="back mono" onclick={() => field.showField(view.stage)}>← {t("back")}</button>
  <div class="lead">
    <div class="ttl">
      <Sigil
        cells={view.cells}
        progress={view.progress}
        color="var(--c-{p.domain})"
        px={11}
        live={view.live}
      />
      <div>
        <h1 class="name" dir="auto">{p.title}</h1>
        <div class="sub mono">
          <span>{t(`domain.${p.domain}` as Key)}</span>
          <span>{[p.owner, ...p.collaborators].join(" · ")}</span>
          {#if p.localPath}<span>{p.localPath}</span>{/if}
        </div>
      </div>
    </div>

    <div class="stage">
      {#each STAGES as s (s)}
        <button
          class:on={view.stage === s}
          onclick={() => setStage(s)}
          data-tip={t(`stage.${s}.tip` as Key)}
        >
          {t(`stage.${s}` as Key)}
        </button>
      {/each}
      <button
        class="pin mono"
        onclick={() => field.patch(p.id, { pinned: !p.pinned })}
        data-tip={t("pin.tip")}
      >
        {p.pinned ? t("unpin") : t("pin")}
      </button>
    </div>
    {#if askingWait}
      <div class="inline">
        <input
          id="waiting-on"
          placeholder={t("waiting.edit")}
          bind:value={waitDraft}
          onkeydown={(e) => key(e, saveWait, () => (askingWait = false))}
          use:focus
        />
      </div>
    {:else if p.waitingOn}
      <div class="waiting">
        <em class="pixel">{t("on")}</em>
        <span dir="auto">{p.waitingOn}</span>
        <span class="mono">{ago(p.waitingSince, lang)}</span>
        <button class="mono" onclick={() => field.patch(p.id, { waitingOn: null })}
          >{t("waiting.clear")}</button
        >
      </div>
    {/if}

    <div class="nextbig">
      <em class="pixel">{t("next")}</em>
      {#if editingNext}
        <input
          id="next-step"
          placeholder={t("next.edit")}
          bind:value={nextDraft}
          onkeydown={(e) => key(e, saveNext, () => (editingNext = false))}
          onblur={saveNext}
          use:focus
        />
      {:else}
        <button class="text" class:none={!p.next} onclick={startNext} dir="auto"
          >{p.next ?? t("next.none")}</button
        >
      {/if}
    </div>

    <div class="actions">
      {#if p.localPath}
        <button class="btn" onclick={continueLatest} data-tip={t("continue.tip")}>
          {t("continue")} <kbd>⌘↩</kbd>
        </button>
        {#if latest}
          <button class="btn ghost" onclick={() => field.continueInTerminal(p.id)}
            >{t("fresh")}</button
          >
        {/if}
      {:else}
        <span class="mono">{t("continue.noPath")}</span>
      {/if}
    </div>
    {#if latest}
      <div class="sub mono">
        {#if view.live}<span style="color:var(--green)">● live</span>{/if}
        <span>{shortId(latest.id)}</span>
        <span>{ago(latest.lastAt, lang)}</span>
      </div>
    {/if}
  </div>

  <div class="drawers">
    <Drawer
      title={t("plan")}
      count={p.plan ? `${p.plan.done} / ${p.plan.total}` : ""}
      bind:open={planOpen}
    >
      {#if p.plan}
        <div class="bar">
          {#each Array(p.plan.total) as _, i (i)}<i class:on={i < p.plan.done}></i>{/each}
        </div>
      {:else}
        <span>{t("plan.none")}</span>
      {/if}
      {#if p.repo}
        <button class="link" onclick={() => openUrl(`https://github.com/${p.repo}/issues`)}
          >github.com/{p.repo}</button
        >
      {/if}
    </Drawer>
    <Drawer title={t("sessions")} count={view.sessions.length}>
      {#if view.sessions.length === 0}
        <span>{t("sessions.none")}</span>
      {/if}
      {#each view.sessions as s (s.id)}
        <button
          class="sess"
          class:run={s.running}
          onclick={() => field.continueInTerminal(p.id, s.id)}
        >
          <span class="mono">{shortId(s.id)} · {ago(s.lastAt, lang)}</span>
          <span dir="auto">{s.title ?? ""}</span>
        </button>
      {/each}
    </Drawer>
    <Drawer title={t("questions")} count={p.questions.length}>
      {#each p.questions as q (q)}<div dir="auto">? {q}</div>{/each}
    </Drawer>
    <Drawer title={t("log")} count={p.decisions.length}>
      {#each p.decisions as d (d.date + d.text)}
        <div class="logline">
          <span class="mono">{shortDate(d.date, lang)}</span><span dir="auto"
            >{d.text} <b class="pixel">{d.by}</b></span
          >
        </div>
      {/each}
    </Drawer>
    <Drawer title={t("links")} count={p.links.length + (p.repo ? 1 : 0)}>
      {#if p.repo}<button class="link" onclick={() => openUrl(`https://github.com/${p.repo}`)}
          >{t("repo")} · {p.repo}</button
        >{/if}
      {#each p.links as l (l.url)}<button class="link" onclick={() => openUrl(l.url)}
          >{l.label}</button
        >{/each}
      {#if p.touched}<span class="mono"
          >{t("touched")} · {p.touched.by} · {p.touched.via} · {ago(p.touched.at, lang)}</span
        >{/if}
    </Drawer>
    <div class="danger">
      {#if confirmDrop}
        <span>{t("archive.confirm")}</span>
        <button class="btn pink" onclick={() => field.archive(p.id)}>{t("archive")}</button>
        <button class="btn ghost" onclick={() => (confirmDrop = false)}>{t("paste.discard")}</button
        >
      {:else}
        <button class="mono" onclick={() => (confirmDrop = true)} data-tip={t("archive.tip")}
          >{t("archive")}</button
        >
      {/if}
    </div>
  </div>
</section>

<style>
  .open {
    display: grid;
    grid-template-columns: 1.1fr 1fr;
    grid-template-rows: auto 1fr;
    gap: 10px 40px;
    padding: 14px 40px 36px;
    height: 100%;
    overflow: auto;
  }
  .back {
    grid-column: 1 / -1;
    text-align: start;
  }
  .lead {
    display: grid;
    gap: 18px;
    align-content: start;
  }
  .ttl {
    display: flex;
    align-items: center;
    gap: 22px;
  }
  h1 {
    margin: 0;
    font-size: 20px;
  }
  .sub {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
    margin-top: 4px;
  }
  .stage {
    display: flex;
    gap: 16px;
    align-items: center;
    font-size: 11.5px;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--fg3);
  }
  .stage button.on {
    color: var(--fg);
    border-bottom: 1px solid var(--pink);
  }
  .stage .pin {
    margin-inline-start: auto;
    text-transform: none;
    letter-spacing: 0;
  }
  .waiting {
    display: flex;
    gap: 10px;
    align-items: baseline;
    color: var(--fg2);
  }
  .waiting em {
    color: var(--amber);
    font-style: normal;
  }
  .nextbig {
    display: grid;
    gap: 8px;
  }
  .nextbig em {
    color: var(--pink);
    font-style: normal;
  }
  .nextbig .text {
    font-size: 19px;
    font-weight: 300;
    line-height: 1.4;
    max-width: 34ch;
    text-align: start;
    cursor: text;
  }
  .nextbig .text.none {
    color: var(--fg3);
  }
  .nextbig input {
    font-size: 16px;
    font-weight: 300;
  }
  .actions {
    display: flex;
    gap: 10px;
    align-items: center;
    flex-wrap: wrap;
  }
  .drawers {
    display: grid;
    align-content: start;
  }
  .bar {
    display: flex;
    gap: 3px;
  }
  .bar i {
    flex: 1;
    height: 5px;
    background: var(--dim);
  }
  .bar i.on {
    background: var(--ink);
  }
  .link {
    color: var(--cyan);
    text-align: start;
  }
  .sess {
    display: grid;
    gap: 2px;
    text-align: start;
    padding: 6px 10px;
    border-inline-start: 1px solid var(--fg3);
  }
  .sess.run {
    border-inline-start-color: var(--green);
  }
  .sess:hover {
    background: var(--surface);
  }
  .logline {
    display: grid;
    grid-template-columns: 52px 1fr;
    gap: 8px;
  }
  .logline b {
    color: var(--fg3);
    margin-inline-start: 6px;
  }
  .danger {
    display: flex;
    gap: 10px;
    align-items: center;
    padding-top: 22px;
    color: var(--fg3);
    flex-wrap: wrap;
  }
  .inline input {
    width: 100%;
  }
</style>
