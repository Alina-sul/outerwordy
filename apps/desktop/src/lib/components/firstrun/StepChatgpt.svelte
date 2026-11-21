<script lang="ts">
  import { chatgptPrompt } from "$lib/chatgptPrompt";
  import { field } from "$lib/stores/field.svelte";
  import { firstRun } from "$lib/stores/firstRun.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** Closes the first run for good. */
    ondone: () => void;
  }
  let { ondone }: Props = $props();

  const prompt = $derived(chatgptPrompt(field.projects, field.config?.lang ?? "en"));
  let box: HTMLTextAreaElement;

  /** Copies the prompt. A webview may refuse the clipboard, so the text is also selected for ⌘C. */
  async function copy() {
    box.select();
    const copied = await navigator.clipboard.writeText(prompt).then(
      () => true,
      () => false,
    );
    field.say(t(copied ? "first.chatgpt.copied" : "first.chatgpt.selected"));
  }

  function choose(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (file) void firstRun.read(file);
  }
</script>

<!-- Two halves with a letter each, because this step leaves the app and comes back: A goes out
     to ChatGPT, B brings its file in. -->
<div class="stack tight">
  <b>A · {t("first.chatgpt.a")}</b>
  <textarea bind:this={box} class="mono" rows="5" dir="ltr" readonly value={prompt}></textarea>
  <div class="row">
    <button class="btn pinkb sm" onclick={copy}>{t("first.chatgpt.copy")}</button>
    <span class="mono">{t("first.chatgpt.then")}</span>
  </div>
</div>
<div class="stack tight">
  <b>B · {t("first.chatgpt.b")}</b>
  <div class="row">
    <label class="btn t sm file" style="--c:var(--pink)">
      {t("first.chatgpt.import")}
      <input type="file" accept=".json,.txt,.md,application/json,text/plain" onchange={choose} />
    </label>
    {#if firstRun.problem}<span class="mono bad" dir="auto">{firstRun.problem}</span>{/if}
  </div>
  {#if firstRun.parts.length}
    <div class="parts">
      {#each firstRun.parts as { preview }, i (i)}
        <div class="note">
          <span class="pill" style="--c:var(--{preview.creates ? 'green' : 'cyan'})"
            >{t(preview.creates ? "first.chatgpt.new" : "first.chatgpt.adds")}</span
          >
          <b><bdi>{preview.project.title}</bdi></b>
          <span class="mono">{t("first.assess.changes", { n: preview.changes.length })}</span>
        </div>
      {/each}
    </div>
    <div class="row">
      <button class="btn fin" disabled={firstRun.importing} onclick={() => firstRun.importParts()}
        >{t("first.chatgpt.apply", { n: firstRun.parts.length })}</button
      >
    </div>
  {/if}
  {#if firstRun.imported}<p class="ok">{t("first.chatgpt.imported")}</p>{/if}
</div>
<div class="row">
  <button class="btn" class:quiet={!firstRun.imported} onclick={ondone}>{t("first.finish")}</button>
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
