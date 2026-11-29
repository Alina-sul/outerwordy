<script lang="ts">
  import { STAGES } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import AnalyzePanel from "./AnalyzePanel.svelte";
  import IdeaPanel from "./IdeaPanel.svelte";
  import Lane from "./Lane.svelte";

  /** The tool open above the lanes: an analysis of the apps here, or a new one from a chat. */
  let tool = $state<"analyze" | "idea" | null>(null);
  const toggle = (next: "analyze" | "idea") => (tool = tool === next ? null : next);
</script>

<section class="screen">
  <div class="head row">
    <div class="grow">
      <h2><b>▶</b> {t("nav.field")}</h2>
      <p>{t("field.sub")}</p>
    </div>
    <button
      class="btn t sm"
      class:on={tool === "analyze"}
      aria-pressed={tool === "analyze"}
      style="--c:var(--violet)"
      onclick={() => toggle("analyze")}>{t("analyze.title")}</button
    >
    <button
      class="btn t sm"
      class:on={tool === "idea"}
      aria-pressed={tool === "idea"}
      style="--c:var(--pink)"
      onclick={() => toggle("idea")}>{t("idea.title")}</button
    >
  </div>
  {#if tool === "analyze"}<AnalyzePanel />{:else if tool === "idea"}<IdeaPanel />{/if}
  {#each STAGES as stage (stage)}
    <Lane {stage} projects={field.byStage(stage)} />
  {/each}
</section>
