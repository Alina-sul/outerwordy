<script lang="ts">
  import { focus } from "$lib/focus";
  import { previewText } from "$lib/api";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import type { Preview } from "$lib/types";

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();
  let text = $state("");
  let preview = $state<Preview | null>(null);
  let problem = $state<string | null>(null);
  let timer: ReturnType<typeof setTimeout> | null = null;

  function schedule() {
    if (timer) clearTimeout(timer);
    timer = setTimeout(refresh, 250);
  }
  async function refresh() {
    const body = text.trim();
    if (!body) {
      preview = null;
      problem = null;
      return;
    }
    try {
      preview = await previewText(body);
      problem = null;
    } catch (e) {
      preview = null;
      problem = String(e);
    }
  }
  async function apply() {
    if (!preview) return;
    if (await field.applyText(text)) {
      nav.openProject(preview.id);
      onclose();
    }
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
  {#if problem}
    <p class="mono problem">{problem}</p>
  {:else if preview}
    <div class="diff">
      <b
        >{preview.creates
          ? t("paste.willCreate", { id: preview.id })
          : t("paste.willUpdate", { id: preview.id })}</b
      >
      {#if preview.changes.length === 0}<span class="mono">{t("paste.noChanges")}</span>{/if}
      {#each preview.changes as c (c.field)}
        <div class="ln">
          <span class="mono">{c.field}</span>
          <span dir="auto"
            >{#if c.before}<del>{c.before}</del> →
            {/if}<ins>{c.after ?? "—"}</ins></span
          >
        </div>
      {/each}
    </div>
  {/if}
  <div class="acts">
    <button class="btn" disabled={!preview} onclick={apply}>{t("paste.apply")} <kbd>⌘↩</kbd></button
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
  .problem {
    color: var(--amber);
    margin: 0;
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
