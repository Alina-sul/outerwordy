<script lang="ts">
  import { focus } from "$lib/focus";
  import type { ProjectView } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);

  let editing = $state(false);
  let draft = $state("");

  function start() {
    draft = p.description ?? "";
    editing = true;
  }
  async function save() {
    editing = false;
    const text = draft.trim();
    if (text !== (p.description ?? "")) await field.patch(p.id, { description: text || null });
  }
  const useReadme = () => field.patch(p.id, { description: view.repo?.readme ?? null });
</script>

<div class="stack tight">
  <span class="pixel label">{t("description")}</span>
  {#if editing}
    <textarea
      id="description"
      rows="7"
      dir="auto"
      aria-label={t("description")}
      bind:value={draft}
      onblur={save}
      onkeydown={(e) => e.key === "Escape" && (editing = false)}
      use:focus
    ></textarea>
  {:else if p.description}
    <button class="text" onclick={start} dir="auto">{p.description}</button>
  {:else}
    <div class="row">
      <button class="text none" onclick={start}>{t("description.none")}</button>
      {#if view.repo?.readme}
        <button class="mono link" onclick={useReadme}>{t("description.fromReadme")}</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .label {
    color: var(--pink);
  }
  .text {
    font-size: 13.5px;
    color: var(--fg2);
    white-space: pre-wrap;
    line-height: 1.55;
    max-width: 60ch;
    text-align: start;
    cursor: text;
  }
  .text.none {
    color: var(--fg3);
  }
  textarea {
    font: 300 14px/1.5 var(--ui);
    width: 100%;
  }
</style>
