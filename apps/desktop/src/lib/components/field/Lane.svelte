<script lang="ts">
  import type { ProjectView, Stage } from "$lib/types";
  import { STAGE_COLOR } from "$lib/constants";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import ProjectTile from "../shared/ProjectTile.svelte";

  interface Props {
    stage: Stage;
    projects: ProjectView[];
  }
  let { stage, projects }: Props = $props();
</script>

<section class="lane" style="--c:var(--{STAGE_COLOR[stage]})">
  <div class="pixel lab">
    <i class="bar"></i>{t(`stage.${stage}` as Key)}
    {projects.length}<span class="mono">{t(`stage.${stage}.sub` as Key)}</span>
  </div>
  {#if projects.length}
    <div class="tiles">
      {#each projects as view (view.project.id)}<ProjectTile {view} />{/each}
    </div>
  {:else}
    <p class="mono">{t("stage.empty")}</p>
  {/if}
</section>
