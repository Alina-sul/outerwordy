<script lang="ts">
  import { changesOf, firstRun } from "$lib/stores/firstRun.svelte";
  import { t } from "$lib/i18n/index.svelte";

  const n = $derived(firstRun.assessable.length);
  const started = $derived(firstRun.total > 0);
</script>

<p>{t(n ? "first.assess.sub" : "first.assess.none")}</p>
{#if firstRun.assessing}
  <div class="row">
    <i class="dot spin" style="--c:var(--violet)"></i>
    <b>{t("first.assess.running", { a: firstRun.finished, b: firstRun.total })}</b>
    <span class="mono">{t("first.assess.wait")}</span>
  </div>
{/if}
{#each firstRun.assessments as assessment (assessment.view.project.id)}
  {@const changes = changesOf(assessment)}
  <div class="card stack tight">
    <div class="row">
      <b><bdi>{assessment.view.project.title}</bdi></b>
      <span class="pill" style="--c:var(--{changes ? 'green' : 'fg3'})"
        >{t("first.assess.changes", { n: changes })}</span
      >
      <span class="grow"></span>
      {#if assessment.reply?.envelope && changes}
        <button class="btn fin sm" onclick={() => firstRun.apply(assessment)}
          >{t("ask.apply")}</button
        >
      {/if}
      <button class="btn quiet sm" onclick={() => firstRun.dismiss(assessment)}
        >{t("ask.dismiss")}</button
      >
    </div>
    {#if assessment.reply?.text}<p dir="auto">{assessment.reply.text}</p>{/if}
    {#if assessment.error}<p class="mono" dir="auto">{assessment.error}</p>{/if}
  </div>
{/each}
<!-- The buttons sit under the results: the one to press next is whatever the results call for. -->
{#if !firstRun.assessing}
  <div class="row">
    {#if firstRun.applicable.length > 1}
      <button class="btn fin" onclick={() => firstRun.applyAll()}
        >{t("first.assess.applyAll", { n: firstRun.applicable.length })}</button
      >
    {/if}
    {#if n}
      <button class="btn vio" class:sm={started} onclick={() => firstRun.assessAll()}
        >{t(started ? "first.assess.again" : "first.assess.go", { n })}</button
      >
      {#if !started}<span class="mono">{t("first.assess.cost")}</span>{/if}
    {/if}
    <button class="btn t sm" style="--c:var(--pink)" onclick={() => firstRun.go("chatgpt")}
      >{t(started ? "first.next" : "first.skip")}</button
    >
  </div>
{/if}
