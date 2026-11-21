<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { describeNeed } from "$lib/terminal/describe";
  import type { Term } from "$lib/terminal/types";
  import Sigil from "../shared/Sigil.svelte";

  /** Takes the person straight to the terminal that is waiting. */
  function answer(term: Term) {
    terms.select(term.project, term.id);
    nav.openProject(term.project, "session");
  }
</script>

<!-- A Claude stopped on an answer is the cheapest progress there is, so it comes before the plan. -->
{#each terms.needing as term (term.id)}
  {@const view = field.find(term.project)}
  {@const need = term.state?.need}
  <div class="needs">
    {#if view}
      <Sigil
        cells={view.cells}
        progress={view.progress}
        color="var(--c-{view.project.domain})"
        px={3}
        frame={false}
      />
    {/if}
    <div class="grow">
      <b><bdi>{view?.project.title ?? term.project}</bdi></b>
      · {t("needs.waiting")}{#if need}: {t(describeNeed(need).key, { tool: need.text })}{/if}
    </div>
    <button class="btn amber sm" onclick={() => answer(term)}>{t("needs.answer")}</button>
  </div>
{/each}

<style>
  .needs {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
    padding: 10px 14px;
    border-radius: 12px;
    background: color-mix(in srgb, var(--amber) 13%, var(--surface));
    box-shadow: 0 0 0 1px color-mix(in srgb, var(--amber) 45%, transparent);
  }
</style>
