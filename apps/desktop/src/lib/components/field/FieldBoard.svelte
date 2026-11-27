<script lang="ts">
  import { STAGES } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import AnalyzePanel from "./AnalyzePanel.svelte";
  import ChatgptPanel from "./ChatgptPanel.svelte";
  import Lane from "./Lane.svelte";

  /** The tool open above the lanes; both bring outside knowledge about the apps in. */
  let tool = $state<"analyze" | "chatgpt" | null>(null);
  const toggle = (next: "analyze" | "chatgpt") => (tool = tool === next ? null : next);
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
      class:on={tool === "chatgpt"}
      aria-pressed={tool === "chatgpt"}
      style="--c:var(--pink)"
      onclick={() => toggle("chatgpt")}>{t("chatgpt.title")}</button
    >
  </div>
  {#if tool === "analyze"}<AnalyzePanel />{:else if tool === "chatgpt"}<ChatgptPanel />{/if}
  {#each STAGES as stage (stage)}
    <Lane {stage} projects={field.byStage(stage)} />
  {/each}
</section>
