<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { ago, shortId } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");

  /** Reopens a past Claude conversation in a terminal here and puts it on screen. */
  async function resume(session: string) {
    if (!(await terms.open(view.project.id, "claude", { resume: session })) && terms.error)
      field.say(terms.error);
  }
</script>

{#each view.sessions as s (s.id)}
  <div class="sess" class:run={s.running}>
    <button class="main" onclick={() => resume(s.id)}>
      <span class="mono"
        ><bdi dir="ltr">{shortId(s.id)}</bdi> · {ago(s.lastAt, lang)}{#if s.running}
          · <span class="live">{t("live")}</span>{/if}</span
      >
      <span dir="ltr">{s.title ?? ""}</span>
    </button>
    <!-- The way out to the user's own terminal app stays, for a session that is better there. -->
    <button class="btn quiet sm" onclick={() => field.continueInTerminal(view.project.id, s.id)}
      >{t("term.external")}</button
    >
  </div>
{:else}
  <span class="mono">{t("sessions.none")}</span>
{/each}

<style>
  .sess {
    display: flex;
    align-items: center;
    gap: 8px;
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
  .main {
    display: grid;
    gap: 2px;
    text-align: start;
    padding: 6px 10px;
    flex: 1;
    min-inline-size: 0;
  }
  .live {
    color: var(--green);
  }
</style>
