<script lang="ts">
  import { STAGES } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Lane from "./Lane.svelte";
</script>

<section class="screen">
  <div class="head">
    <h2><b>▶</b> {t("nav.field")}</h2>
    <p>{t("field.sub")}</p>
  </div>
  {#each STAGES as stage (stage)}
    <Lane {stage} projects={field.byStage(stage)} />
  {/each}
</section>
