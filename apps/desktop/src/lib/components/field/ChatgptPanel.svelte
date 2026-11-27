<script lang="ts">
  import { previewAll } from "$lib/api";
  import { chatgptPrompt } from "$lib/chatgptPrompt";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { PastePart } from "$lib/types";

  const prompt = $derived(chatgptPrompt(field.projects, field.config?.lang ?? "en"));
  let box: HTMLTextAreaElement;
  /** The file's envelopes with previews, and why it could not be read. */
  let parts = $state<PastePart[]>([]);
  let problem = $state<string | null>(null);
  let importing = $state(false);
  let imported = $state(false);

  /** Copies the prompt. A webview may refuse the clipboard, so the text is also selected for ⌘C. */
  async function copy() {
    box.select();
    const copied = await navigator.clipboard.writeText(prompt).then(
      () => true,
      () => false,
    );
    field.say(t(copied ? "chatgpt.copied" : "chatgpt.selected"));
  }

  /** Reads the file ChatGPT wrote and previews what importing it would do. */
  async function choose(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    imported = false;
    try {
      parts = await previewAll(await file.text());
      problem = null;
    } catch (e) {
      parts = [];
      problem = String(e);
    }
  }

  async function importParts() {
    importing = true;
    imported = await field.applyAll(parts.map((part) => part.envelope));
    importing = false;
    if (imported) parts = [];
  }
</script>

<!-- Two halves with a letter each, because this leaves the app and comes back: A goes out to
     ChatGPT, B brings its file in. The prompt names the apps already here, so it can run again. -->
<div class="panel tint stack" style="--c:var(--pink)">
  <div class="pixel lab flat">{t("chatgpt.title")}</div>
  <div class="stack tight">
    <b>A · {t("chatgpt.a")}</b>
    <textarea bind:this={box} class="mono" rows="5" dir="ltr" readonly value={prompt}></textarea>
    <div class="row">
      <button class="btn pinkb sm" onclick={copy}>{t("chatgpt.copy")}</button>
      <span class="mono">{t("chatgpt.then")}</span>
    </div>
  </div>
  <div class="stack tight">
    <b>B · {t("chatgpt.b")}</b>
    <div class="row">
      <label class="btn t sm file" style="--c:var(--pink)">
        {t("chatgpt.import")}
        <input type="file" accept=".json,.txt,.md,application/json,text/plain" onchange={choose} />
      </label>
      {#if problem}<span class="mono bad" dir="auto">{problem}</span>{/if}
    </div>
    {#if parts.length}
      <div class="parts">
        {#each parts as { preview }, i (i)}
          <div class="note">
            <span class="pill" style="--c:var(--{preview.creates ? 'green' : 'cyan'})"
              >{t(preview.creates ? "chatgpt.new" : "chatgpt.adds")}</span
            >
            <b><bdi>{preview.project.title}</bdi></b>
            <span class="mono">{t("analyze.changes", { n: preview.changes.length })}</span>
          </div>
        {/each}
      </div>
      <div class="row">
        <button class="btn fin" disabled={importing} onclick={importParts}
          >{t("chatgpt.apply", { n: parts.length })}</button
        >
      </div>
    {/if}
    {#if imported}<p class="ok">{t("chatgpt.imported")}</p>{/if}
  </div>
</div>

<style>
  textarea {
    inline-size: 100%;
    font-size: 11.5px;
  }
  .file {
    cursor: pointer;
  }
  .file input {
    display: none;
  }
  .parts {
    display: grid;
    gap: 6px;
    max-block-size: 30vh;
    overflow-y: auto;
  }
  .bad {
    color: var(--coral);
  }
  .ok {
    color: var(--green);
    font-weight: 600;
  }
</style>
