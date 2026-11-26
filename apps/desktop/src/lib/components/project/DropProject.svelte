<script lang="ts">
  import type { Project } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    project: Project;
    /** Inside a row of other buttons: no space of its own above. */
    inline?: boolean;
  }
  let { project, inline = false }: Props = $props();
  // Dropping asks once more: it takes the project off the field for both of us.
  let confirming = $state(false);
</script>

<div class="row danger" class:inline>
  {#if confirming}
    <span>{t("archive.confirm")}</span>
    <button class="btn pinkb sm" onclick={() => field.archive(project.id)}
      >{t("archive.yes")}</button
    >
    <button class="btn ghost sm" onclick={() => (confirming = false)}>{t("archive.keep")}</button>
  {:else}
    <button class="btn t sm" style="--c:var(--pink)" onclick={() => (confirming = true)}
      >{t("archive")}</button
    >
  {/if}
</div>

<style>
  .danger {
    padding-top: 18px;
    color: var(--fg3);
  }
  .danger.inline {
    padding-top: 0;
  }
</style>
