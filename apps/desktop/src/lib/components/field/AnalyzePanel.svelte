<script lang="ts">
  import { assess, changesOf } from "$lib/stores/assess.svelte";
  import { t } from "$lib/i18n/index.svelte";

  const n = $derived(assess.assessable.length);
  const started = $derived(assess.total > 0);
</script>

<!-- Claude reads each app's folder and proposes where it stands. An app whose analysis was
     applied or dismissed is never offered again; Tell Claude on its page can still assess it. -->
<div class="panel tint stack" style="--c:var(--violet)">
  <div class="pixel lab flat">{t("analyze.title")}</div>
  <p>{t(n ? "analyze.sub" : "analyze.none")}</p>
  {#if assess.running}
    <div class="row">
      <i class="dot spin" style="--c:var(--violet)"></i>
      <b>{t("analyze.running", { a: assess.finished, b: assess.total })}</b>
      <span class="mono">{t("analyze.wait")}</span>
    </div>
  {/if}
  {#each assess.assessments as assessment (assessment.view.project.id)}
    {@const changes = changesOf(assessment)}
    <div class="card stack tight">
      <div class="row">
        <b><bdi>{assessment.view.project.title}</bdi></b>
        <span class="pill" style="--c:var(--{changes ? 'green' : 'fg3'})"
          >{t("analyze.changes", { n: changes })}</span
        >
        <span class="grow"></span>
        {#if assessment.reply?.envelope && changes}
          <button class="btn fin sm" onclick={() => assess.apply(assessment)}
            >{t("ask.apply")}</button
          >
        {/if}
        <button class="btn quiet sm" onclick={() => assess.dismiss(assessment)}
          >{t("ask.dismiss")}</button
        >
      </div>
      {#if assessment.reply?.text}<p dir="auto">{assessment.reply.text}</p>{/if}
      {#if assessment.error}<p class="mono" dir="auto">{assessment.error}</p>{/if}
    </div>
  {/each}
  {#if !assess.running}
    <div class="row">
      {#if assess.applicable.length > 1}
        <button class="btn fin" onclick={() => assess.applyAll()}
          >{t("analyze.applyAll", { n: assess.applicable.length })}</button
        >
      {/if}
      {#if n}
        <button class="btn vio" class:sm={started} onclick={() => assess.all()}
          >{t(started ? "analyze.again" : "analyze.go", { n })}</button
        >
        {#if !started}<span class="mono">{t("analyze.cost")}</span>{/if}
      {/if}
    </div>
  {/if}
</div>
