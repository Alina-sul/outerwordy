<script lang="ts">
  import { onMount } from "svelte";
  import { field } from "$lib/stores/field.svelte";
  import { FIRST_RUN_STEPS, firstRun, type FirstRunStep } from "$lib/stores/firstRun.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import StepAssess from "./StepAssess.svelte";
  import StepChatgpt from "./StepChatgpt.svelte";
  import StepProjects from "./StepProjects.svelte";

  const COLOR: Record<FirstRunStep, string> = {
    projects: "cyan",
    assess: "violet",
    chatgpt: "pink",
  };

  // With nothing left to pick, the card opens on the step that still has work in it.
  onMount(() => {
    if (firstRun.step === "projects" && !field.candidates.length && field.projects.length)
      firstRun.go("assess");
  });

  function done() {
    if (field.config) void field.saveConfig({ ...field.config, firstRunDone: true });
  }
</script>

<!-- One step on screen at a time, in the order they feed each other: the projects on this Mac,
     then Claude reading them, then the ideas only ChatGPT remembers (its prompt names the
     projects, so it comes last). Every step happens here; nothing sends the person elsewhere. -->
<div class="panel tint stack" style="--c:var(--amber)">
  <div class="row">
    <div class="pixel lab flat">{t("first.title")}</div>
    <span class="grow"></span>
    <button class="btn quiet sm" onclick={done}>{t("first.done")}</button>
  </div>
  <div class="seg big" role="tablist">
    {#each FIRST_RUN_STEPS as step, i (step)}
      <button
        role="tab"
        class:on={firstRun.step === step}
        aria-selected={firstRun.step === step}
        style="--c:var(--{COLOR[step]})"
        onclick={() => firstRun.go(step)}>{i + 1} · {t(`first.step.${step}`)}</button
      >
    {/each}
  </div>
  <div class="lane stack" style="--c:var(--{COLOR[firstRun.step]})">
    {#if firstRun.step === "projects"}
      <StepProjects />
    {:else if firstRun.step === "assess"}
      <StepAssess />
    {:else}
      <StepChatgpt ondone={done} />
    {/if}
  </div>
</div>
