<script lang="ts">
  import { focus } from "$lib/focus";
  import { previewAll } from "$lib/api";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { PastePart } from "$lib/types";

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();
  let text = $state("");
  /** What the text holds: one envelope, or a list of them from a file. */
  let parts = $state<PastePart[]>([]);
  let problem = $state<string | null>(null);
  let busy = $state(false);
  let timer: ReturnType<typeof setTimeout> | null = null;

  function schedule() {
    if (timer) clearTimeout(timer);
    timer = setTimeout(refresh, 250);
  }
  async function refresh() {
    const body = text.trim();
    problem = null;
    if (!body) {
      parts = [];
      return;
    }
    try {
      parts = await previewAll(body);
    } catch (e) {
      parts = [];
      problem = String(e);
    }
  }

  /** Reads a chosen file into the box, so a file and a paste go down the same road. */
  async function load(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    text = await file.text();
    await refresh();
  }

  /** Applies every part in order and stops at the first that fails, which stays reported. */
  async function apply() {
    if (!parts.length || busy) return;
    busy = true;
    const todo = [...parts];
    for (const part of todo) {
      if (!(await field.applyText(part.envelope))) {
        busy = false;
        return;
      }
    }
    busy = false;
    // One project opens on its page; a batch lands on the field, where all of them are.
    const [only, ...rest] = todo;
    if (only && !rest.length) nav.openProject(only.preview.id);
    else nav.go("field");
    onclose();
  }
</script>

<div class="sheet">
  <b class="pixel">{t("paste")}</b>
  <textarea
    id="paste-text"
    rows="9"
    placeholder={t("paste.placeholder")}
    bind:value={text}
    oninput={schedule}
    use:focus
  ></textarea>
  <label class="btn t sm file" style="--c:var(--cyan)">
    {t("paste.file")}
    <input type="file" accept=".json,.txt,.md,application/json,text/plain" onchange={load} />
  </label>
  {#if problem}
    <p class="mono problem">{problem}</p>
  {/if}
  {#if parts.length > 1}<b>{t("paste.many", { n: parts.length })}</b>{/if}
  <div class="parts">
    {#each parts as { preview }, i (i)}
      <div class="diff">
        <b
          >{preview.creates
            ? t("paste.willCreate", { id: preview.id })
            : t("paste.willUpdate", { id: preview.id })}</b
        >
        {#if preview.changes.length === 0}<span class="mono">{t("paste.noChanges")}</span>{/if}
        {#each preview.changes as c, n (n)}
          <div class="ln">
            <span class="mono">{c.field}</span>
            <span dir="auto"
              >{#if c.before}<del>{c.before}</del> →
              {/if}<ins>{c.after ?? "—"}</ins></span
            >
          </div>
        {/each}
      </div>
    {/each}
  </div>
  <div class="acts">
    <button class="btn" disabled={!parts.length || busy} onclick={apply}
      >{t("paste.apply")} <kbd>⌘↩</kbd></button
    >
    <button class="btn ghost" onclick={onclose}>{t("paste.discard")} <kbd>esc</kbd></button>
  </div>
</div>

<style>
  .sheet {
    display: grid;
    gap: 14px;
    padding: 20px 26px 26px;
  }
  .sheet b.pixel {
    color: var(--fg3);
  }
  textarea {
    width: 100%;
  }
  .file {
    justify-self: start;
    cursor: pointer;
  }
  .file input {
    display: none;
  }
  .problem {
    color: var(--amber);
    margin: 0;
  }
  /* A file can hold twenty projects; the list scrolls so Apply stays in reach. */
  .parts {
    display: grid;
    gap: 14px;
    max-block-size: 38vh;
    overflow-y: auto;
  }
  .diff {
    display: grid;
    gap: 4px;
    font-size: 12.5px;
  }
  .ln {
    display: grid;
    grid-template-columns: 100px 1fr;
    gap: 10px;
    padding: 6px 0;
    border-bottom: 1px solid var(--line);
  }
  ins {
    text-decoration: none;
    color: var(--green);
  }
  del {
    color: var(--fg3);
  }
  .acts {
    display: flex;
    gap: 10px;
  }
</style>
