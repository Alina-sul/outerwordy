<script lang="ts">
  import { focus } from "$lib/focus";
  import type { ProjectView, Resource, Stage } from "$lib/types";
  import { STAGES } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { ago, shortDate, shortId } from "$lib/format";
  import { reveal } from "$lib/api";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import Sigil from "./Sigil.svelte";
  import Drawer from "./Drawer.svelte";
  import Details from "./Details.svelte";
  import RawEditor from "./RawEditor.svelte";
  import Avatar from "./Avatar.svelte";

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
  let editingDesc = $state(false);
  let descDraft = $state("");
  let addingRes = $state(false);
  let resLabel = $state("");
  let resTarget = $state("");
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
  function startDesc() {
    descDraft = p.description ?? "";
    editingDesc = true;
  }
  async function saveDesc() {
    editingDesc = false;
    const d = descDraft.trim();
    if (d !== (p.description ?? "")) await field.patch(p.id, { description: d || null });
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
  async function addResource() {
    const target = resTarget.trim();
    if (!target) return;
    const r: Resource = /^https?:\/\//.test(target)
      ? { label: resLabel.trim() || target.replace(/^https?:\/\//, "").slice(0, 40), url: target }
      : { label: resLabel.trim() || target.split("/").pop() || target, path: target };
    addingRes = false;
    resLabel = "";
    resTarget = "";
    await field.patch(p.id, { resources: [...p.resources, r] });
  }
  async function removeResource(r: Resource) {
    const keep = p.resources.filter((x) => x !== r);
    await field.replace({ ...p, resources: keep });
  }
  function openResource(r: Resource) {
    if (r.url) openUrl(r.url);
    else if (r.path) reveal(r.path);
  }
  const continueLatest = () => field.continueInTerminal(p.id, latest?.id);
  function key(e: KeyboardEvent, save: () => void, cancel: () => void) {
    if (e.key === "Enter" && !e.shiftKey) save();
    if (e.key === "Escape") cancel();
  }
  const useDescription = () =>
    view.repo?.readme && field.patch(p.id, { description: view.repo.readme });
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
        {#if p.oneLiner}<div class="one" dir="auto">{p.oneLiner}</div>{/if}
        <div class="sub mono">
          <span>{t(`domain.${p.domain}` as Key)}</span>
          <span class="who"
            >{#each [p.owner, ...p.collaborators] as login (login)}<Avatar
                {login}
                size={14}
              />{/each}</span
          >
          {#if view.liveOthers.length}<span style="color:var(--green)"
              >● {view.liveOthers.join(", ")}</span
            >{/if}
        </div>
      </div>
    </div>

    <div class="stage">
      {#each STAGES as s (s)}
        <button class:on={view.stage === s} onclick={() => setStage(s)}
          >{t(`stage.${s}` as Key)}</button
        >
      {/each}
      <button class="pin mono" onclick={() => field.patch(p.id, { pinned: !p.pinned })}
        >{p.pinned ? t("unpin") : t("pin")}</button
      >
    </div>
    {#if askingWait}
      <input
        id="waiting-on"
        placeholder={t("waiting.edit")}
        bind:value={waitDraft}
        onkeydown={(e) => key(e, saveWait, () => (askingWait = false))}
        use:focus
      />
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

    <div class="block">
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
        <button class="btn" onclick={continueLatest}>{t("continue")} <kbd>⌘↩</kbd></button>
        {#if latest}<button class="btn ghost" onclick={() => field.continueInTerminal(p.id)}
            >{t("fresh")}</button
          >{/if}
      {:else}
        <span class="mono">{t("continue.noPath")}</span>
      {/if}
      {#if latest}
        <span class="sub mono">
          {#if view.live}<span style="color:var(--green)">● live</span>{/if}
          <span>{shortId(latest.id)}</span><span>{ago(latest.lastAt, lang)}</span>
        </span>
      {/if}
    </div>

    <div class="block">
      <em class="pixel">{t("description")}</em>
      {#if editingDesc}
        <textarea
          id="description"
          rows="7"
          bind:value={descDraft}
          onblur={saveDesc}
          onkeydown={(e) => e.key === "Escape" && (editingDesc = false)}
          use:focus
        ></textarea>
      {:else if p.description}
        <button class="text desc" onclick={startDesc} dir="auto">{p.description}</button>
      {:else}
        <div class="row-actions">
          <button class="text none" onclick={startDesc}>{t("description.none")}</button>
          {#if view.repo?.readme}<button class="mono link" onclick={useDescription}
              >{t("description.fromReadme")}</button
            >{/if}
        </div>
      {/if}
    </div>

    <div class="block">
      <em class="pixel">{t("resources")}</em>
      <ul class="res">
        {#if p.repo}<li>
            <button class="link" onclick={() => openUrl(`https://github.com/${p.repo}`)}
              >github.com/{p.repo}</button
            >
          </li>{/if}
        {#if p.localPath}<li>
            <button class="link" onclick={() => reveal(p.localPath!)}>{p.localPath}</button><span
              class="mono">{t("resources.finder")}</span
            >
          </li>{/if}
        {#each p.resources as r (r.label + (r.url ?? r.path))}
          <li>
            <button class="link" onclick={() => openResource(r)} dir="auto">{r.label}</button>
            <span class="mono"
              >{r.url ? r.url.replace(/^https?:\/\//, "").slice(0, 48) : r.path}</span
            >
            <button class="mono x" onclick={() => removeResource(r)}>×</button>
          </li>
        {/each}
      </ul>
      {#if addingRes}
        <div class="addres">
          <input id="res-label" placeholder={t("resources.label")} bind:value={resLabel} />
          <input
            id="res-target"
            placeholder={t("resources.target")}
            bind:value={resTarget}
            onkeydown={(e) => key(e, addResource, () => (addingRes = false))}
            use:focus
          />
          <button class="btn ghost" onclick={addResource}>{t("resources.add")}</button>
        </div>
      {:else}
        <button class="mono link" onclick={() => (addingRes = true)}>+ {t("resources.add")}</button>
      {/if}
    </div>
  </div>

  <div class="drawers">
    <Drawer
      title={t("plan")}
      count={view.plan ? `${view.plan.done} / ${view.plan.total}` : ""}
      bind:open={planOpen}
    >
      {#if view.plan}
        <div class="bar">
          {#each Array(Math.max(view.plan.total, 1)) as _, i (i)}<i class:on={i < view.plan.done}
            ></i>{/each}
        </div>
        <span class="mono">
          {t(`plan.source.${view.planSource ?? "record"}` as Key)}
          {#if view.plan.openPrs}· {t("plan.openPrs", { n: view.plan.openPrs })}{/if}
          {#if view.plan.mergedPrs}· {t("plan.mergedPrs", { n: view.plan.mergedPrs })}{/if}
        </span>
      {:else}
        <span>{t("plan.none")}</span>
      {/if}
      {#if p.repo || view.repo?.slug}
        <button
          class="link"
          onclick={() => openUrl(`https://github.com/${p.repo ?? view.repo?.slug}/issues`)}
          >{t("plan.issues")}</button
        >
      {/if}
    </Drawer>
    <Drawer title={t("repo")} count={view.repo ? `${view.repo.commits}` : ""}>
      {#if view.repo}
        <div class="kv">
          <span class="mono">{t("repo.branch")}</span><span
            >{view.repo.branch ?? "—"}{#if view.repo.dirty}
              · {t("repo.dirty")}{/if}</span
          >
        </div>
        <div class="kv">
          <span class="mono">{t("repo.lastCommit")}</span><span dir="auto"
            >{view.repo.lastCommit ?? "—"}
            <span class="mono">{ago(view.repo.lastCommitAt, lang)}</span></span
          >
        </div>
        <div class="kv">
          <span class="mono">{t("repo.commits")}</span><span>{view.repo.commits}</span>
        </div>
        <div class="kv">
          <span class="mono">{t("repo.planned")}</span><span
            >{[view.repo.hasPlan ? "docs/PLAN.md" : "", view.repo.hasClaudeMd ? "CLAUDE.md" : ""]
              .filter(Boolean)
              .join(" · ") || "—"}</span
          >
        </div>
      {:else}
        <span>{t("repo.none")}</span>
      {/if}
    </Drawer>
    <Drawer title={t("sessions")} count={view.sessions.length}>
      {#if view.sessions.length === 0}<span>{t("sessions.none")}</span>{/if}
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
    <Drawer title={t("log")} count={p.decisions.length}>
      {#each p.decisions as d (d.date + d.text)}
        <div class="logline">
          <span class="mono">{shortDate(d.date, lang)}</span><span dir="auto"
            >{d.text} <b class="pixel">{d.by}</b></span
          >
        </div>
      {/each}
      {#if p.touched}<span class="mono"
          >{t("touched")} · {p.touched.by} · {p.touched.via} · {ago(p.touched.at, lang)}</span
        >{/if}
    </Drawer>
    <Drawer title={t("details")}>
      <Details project={p} />
    </Drawer>
    <Drawer title={t("json")}>
      <RawEditor project={p} />
    </Drawer>
    <div class="danger">
      {#if confirmDrop}
        <span>{t("archive.confirm")}</span>
        <button class="btn pink" onclick={() => field.archive(p.id)}>{t("archive")}</button>
        <button class="btn ghost" onclick={() => (confirmDrop = false)}>{t("paste.discard")}</button
        >
      {:else}
        <button class="mono" onclick={() => (confirmDrop = true)}>{t("archive")}</button>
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
    gap: 20px;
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
  .one {
    color: var(--fg2);
    margin-top: 2px;
  }
  .sub {
    display: flex;
    gap: 12px;
    flex-wrap: wrap;
    align-items: center;
    margin-top: 6px;
  }
  .who {
    display: inline-flex;
    gap: 4px;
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
  .block {
    display: grid;
    gap: 8px;
  }
  .block em {
    color: var(--pink);
    font-style: normal;
  }
  .text {
    font-size: 19px;
    font-weight: 300;
    line-height: 1.4;
    max-width: 40ch;
    text-align: start;
    cursor: text;
  }
  .text.desc {
    font-size: 13.5px;
    font-weight: 400;
    color: var(--fg2);
    white-space: pre-wrap;
    line-height: 1.55;
    max-width: 60ch;
  }
  .text.none {
    color: var(--fg3);
    font-size: 13.5px;
  }
  .block input,
  .block textarea {
    font-size: 14px;
    font-weight: 300;
    width: 100%;
  }
  .actions {
    display: flex;
    gap: 12px;
    align-items: center;
    flex-wrap: wrap;
  }
  .row-actions {
    display: flex;
    gap: 14px;
    align-items: center;
  }
  .res {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  .res li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    min-width: 0;
  }
  .res .mono {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .res .x {
    margin-inline-start: auto;
  }
  .addres {
    display: flex;
    gap: 8px;
    flex-wrap: wrap;
  }
  .addres input {
    flex: 1;
    min-width: 120px;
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
  .kv {
    display: grid;
    grid-template-columns: 90px 1fr;
    gap: 10px;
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
</style>
