<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { SIDE_NOTES } from "$lib/constants";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import NoteLine from "../shared/NoteLine.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
</script>

<div class="panel tint" style="--c:var(--pink)">
  <div class="pixel lab">{t("notebook.n", { n: view.notes.length })}</div>
  {#each view.notes.slice(0, SIDE_NOTES) as note (note.id)}
    <NoteLine {note} />
  {:else}
    <p class="mono">{t("notebook.empty")}</p>
  {/each}
  <button
    class="btn t sm"
    style="--c:var(--pink)"
    onclick={() => nav.openSheet(view.project.id, "notebook")}>{t("notebook.open")}</button
  >
</div>

<style>
  button {
    margin-top: 10px;
  }
</style>
