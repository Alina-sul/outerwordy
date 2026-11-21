<script lang="ts">
  import { ASSESS_AT_ONCE } from "$lib/constants";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import * as api from "$lib/terminal/api";
  import type { AskReply } from "$lib/terminal/types";
  import type { ProjectView } from "$lib/types";

  /** One project's proposal, or why there is none. */
  interface Result {
    view: ProjectView;
    reply: AskReply | null;
    error: string | null;
  }

  // Claude reads a folder, so only projects that have one on this Mac can be assessed.
  const assessable = $derived(field.projects.filter((v) => v.project.localPath));
  let results = $state<Result[]>([]);
  let total = $state(0);
  let finished = $state(0);
  const running = $derived(finished < total);
  const changesOf = (r: Result) => r.reply?.preview?.changes.length ?? 0;
  const applicable = $derived(results.filter((r) => r.reply?.envelope && changesOf(r) > 0));

  async function assess(view: ProjectView) {
    const result = await api.ask(view.project.id, "assess", "").then(
      (reply): Result => ({ view, reply, error: reply.previewError }),
      (e: unknown): Result => ({ view, reply: null, error: String(e) }),
    );
    results.push(result);
    finished += 1;
  }

  /** Assesses every project, a few at a time: each run takes a minute or two. */
  async function start() {
    const queue = [...assessable];
    results = [];
    finished = 0;
    total = queue.length;
    const worker = async () => {
      for (let view = queue.shift(); view; view = queue.shift()) await assess(view);
    };
    await Promise.all(Array.from({ length: ASSESS_AT_ONCE }, worker));
  }

  async function apply(result: Result) {
    if (result.reply?.envelope && (await field.applyText(result.reply.envelope)))
      results = results.filter((r) => r !== result);
  }

  async function applyAll() {
    for (const result of [...applicable]) await apply(result);
  }
</script>

{#if running}
  <div class="row">
    <i class="dot spin" style="--c:var(--violet)"></i>
    <b>{t("first.assess.running", { a: finished, b: total })}</b>
  </div>
{:else}
  <div class="row">
    <button class="btn vio sm" disabled={!assessable.length} onclick={start}
      >{t("first.assess.go", { n: assessable.length })}</button
    >
    <span class="mono">{t("first.assess.cost")}</span>
  </div>
{/if}
{#each results as result (result.view.project.id)}
  <div class="card stack tight">
    <div class="row">
      <b><bdi>{result.view.project.title}</bdi></b>
      <span class="pill" style="--c:var(--{changesOf(result) ? 'green' : 'fg3'})"
        >{t("first.assess.changes", { n: changesOf(result) })}</span
      >
      <span class="grow"></span>
      {#if result.reply?.envelope && changesOf(result)}
        <button class="btn fin sm" onclick={() => apply(result)}>{t("ask.apply")}</button>
      {/if}
      <button class="btn quiet sm" onclick={() => (results = results.filter((r) => r !== result))}
        >{t("ask.dismiss")}</button
      >
    </div>
    {#if result.reply?.text}<p dir="auto">{result.reply.text}</p>{/if}
    {#if result.error}<p class="mono" dir="auto">{result.error}</p>{/if}
  </div>
{/each}
{#if !running && applicable.length > 1}
  <div class="row">
    <button class="btn fin" onclick={applyAll}
      >{t("first.assess.applyAll", { n: applicable.length })}</button
    >
  </div>
{/if}
