<script lang="ts">
  import type { Project } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    project: Project;
  }
  let { project }: Props = $props();

  // The whole record as stored. Saving replaces it, so anything removed here is gone.
  let text = $state("");
  let problem = $state<string | null>(null);
  $effect(() => {
    text = JSON.stringify(project, null, 2);
  });

  async function save() {
    try {
      const parsed = JSON.parse(text) as Project;
      if (parsed.id !== project.id) throw new Error("id cannot change");
      problem = null;
      await field.replace(parsed);
    } catch (e) {
      problem = String(e);
    }
  }
</script>

<div class="raw">
  <textarea id="raw-json" rows="16" bind:value={text} spellcheck="false"></textarea>
  {#if problem}<span class="mono problem">{problem}</span>{/if}
  <div class="acts">
    <button class="btn ghost" onclick={save}>{t("json.save")}</button>
    <span class="mono">{t("json.note")}</span>
  </div>
</div>

<style>
  .raw {
    display: grid;
    gap: 8px;
  }
  textarea {
    width: 100%;
  }
  .problem {
    color: var(--amber);
  }
  .acts {
    display: flex;
    gap: 12px;
    align-items: center;
  }
</style>
