<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { ago } from "$lib/format";
  import { sigilPreview } from "$lib/species";
  import Sigil from "../shared/Sigil.svelte";

  const lang = $derived(field.config?.lang ?? "en");
  // One run at a time, so a second click cannot add the same repos twice.
  let adding = $state(false);
  async function addAll() {
    adding = true;
    const added = await field.addCandidates(field.candidates.map((c) => c.path));
    adding = false;
    if (added) nav.go("field");
  }
</script>

<section class="discover">
  <header>
    <b class="pixel">▶ {t("discover")}</b>
    <span class="mono"
      >{t("discover.sub", { roots: field.config?.scanRoots.join(", ") ?? "" })}</span
    >
  </header>
  {#if field.candidates.length === 0}
    <p class="mono empty">{t("discover.empty")}</p>
  {:else}
    <!-- Before the list: on a first run most of what was found is wanted, and the few that are
         not are quicker to exclude first or archive after than to add the rest one by one. -->
    <div class="row">
      <button class="btn" disabled={adding} onclick={addAll}
        >{t("discover.addAll", { n: field.candidates.length })}</button
      >
      <span class="mono">{t("discover.addAll.hint")}</span>
    </div>
  {/if}
  <div class="list">
    {#each field.candidates as c (c.path)}
      <div class="cand" style="--ink: var(--c-{c.info.suggestedDomain})">
        <Sigil
          cells={sigilPreview(c.info.suggestedDomain, c.name.toLowerCase())}
          progress={0}
          color="var(--c-{c.info.suggestedDomain})"
          px={5}
        />
        <div class="body">
          <div class="top">
            <span class="name">{c.name}</span><span class="mono"
              >{t(`domain.${c.info.suggestedDomain}` as Key)} · {t("discover.commits", {
                n: c.info.commits,
              })} · {ago(c.info.lastCommitAt, lang)}</span
            >
          </div>
          <div class="mono path">
            {c.path}{#if c.info.hasPlan}
              · docs/PLAN.md{/if}{#if c.info.hasClaudeMd}
              · CLAUDE.md{/if}
          </div>
          {#if c.info.readme}<div class="readme" dir="auto">{c.info.readme}</div>{/if}
        </div>
        <div class="acts">
          <button class="btn ghost" onclick={() => field.addCandidate(c.path)}
            >{t("discover.add")}</button
          >
          <button class="mono" onclick={() => field.excludePath(c.path)}
            >{t("discover.exclude")}</button
          >
        </div>
      </div>
    {/each}
  </div>
</section>

<style>
  .discover {
    padding: 26px 36px 30px;
    display: grid;
    gap: 22px;
    align-content: start;
    overflow: auto;
    height: 100%;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
    gap: 12px;
    flex-wrap: wrap;
  }
  header b::first-letter {
    color: var(--pink);
  }
  .empty {
    padding-top: 40px;
    text-align: center;
  }
  .list {
    display: grid;
    gap: 10px;
  }
  .cand {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: 18px;
    align-items: center;
    padding: 14px 16px;
    border: 1px solid var(--line);
    border-radius: 6px;
  }
  .body {
    display: grid;
    gap: 4px;
    min-width: 0;
  }
  .top {
    display: flex;
    gap: 12px;
    align-items: baseline;
    flex-wrap: wrap;
  }
  .name {
    font-size: 12.5px;
  }
  .path {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .readme {
    color: var(--fg2);
    font-size: 12.5px;
    max-width: 70ch;
  }
  .acts {
    display: grid;
    gap: 8px;
    justify-items: center;
  }
</style>
