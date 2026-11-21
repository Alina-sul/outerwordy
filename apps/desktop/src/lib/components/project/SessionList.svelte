<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { ago, shortId } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");
</script>

{#each view.sessions as s (s.id)}
  <button
    class="sess"
    class:run={s.running}
    onclick={() => field.continueInTerminal(view.project.id, s.id)}
  >
    <span class="mono"
      ><bdi dir="ltr">{shortId(s.id)}</bdi> · {ago(s.lastAt, lang)}{#if s.running}
        · <span class="live">{t("live")}</span>{/if}</span
    >
    <span dir="ltr">{s.title ?? ""}</span>
  </button>
{:else}
  <span class="mono">{t("sessions.none")}</span>
{/each}

<style>
  .sess {
    display: grid;
    gap: 2px;
    text-align: start;
    padding: 6px 10px;
    width: 100%;
    border-inline-start: 2px solid var(--fg3);
    border-start-end-radius: 8px;
    border-end-end-radius: 8px;
  }
  .sess.run {
    border-inline-start-color: var(--green);
  }
  .sess:hover {
    background: var(--dim);
  }
  .live {
    color: var(--green);
  }
</style>
