<script lang="ts">
  import { STAGES } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import AnalyzePanel from "./AnalyzePanel.svelte";
  import CategoryBar from "./CategoryBar.svelte";
  import { inCategory, NO_CATEGORY, type CategoryPick } from "./category";
  import IdeaPanel from "./IdeaPanel.svelte";
  import Lane from "./Lane.svelte";

  /** The tool open above the lanes: an analysis of the apps here, or a new one from a chat. */
  let tool = $state<"analyze" | "idea" | null>(null);
  const toggle = (next: "analyze" | "idea") => (tool = tool === next ? null : next);

  const PICK_KEY = "ow.apps.category";
  /** The category on screen, remembered on this Mac. */
  let picked = $state<CategoryPick>(readPick());

  // A remembered category nobody uses any more falls back to all, so the lanes never sit empty.
  const active = $derived(
    picked === null ||
      field.categories.includes(picked) ||
      (picked === NO_CATEGORY && field.visible.some((view) => inCategory(view, NO_CATEGORY)))
      ? picked
      : null,
  );

  function readPick(): CategoryPick {
    try {
      return localStorage.getItem(PICK_KEY);
    } catch {
      return null;
    }
  }

  function pick(next: CategoryPick) {
    picked = next;
    try {
      if (next === null) localStorage.removeItem(PICK_KEY);
      else localStorage.setItem(PICK_KEY, next);
    } catch {
      // Without storage the choice lasts until the window closes.
    }
  }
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
  <CategoryBar projects={field.visible} picked={active} onpick={pick} />
  {#if tool === "analyze"}<AnalyzePanel />{:else if tool === "idea"}<IdeaPanel />{/if}
  {#each STAGES as stage (stage)}
    <Lane {stage} projects={field.byStage(stage).filter((view) => inCategory(view, active))} />
  {/each}
</section>
