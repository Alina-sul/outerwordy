<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { firstRun } from "$lib/stores/firstRun.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";

  const found = $derived(field.candidates);
  const picked = $derived(firstRun.picked.length);
</script>

<p>{t(found.length ? "first.mac.found" : "first.mac.none", { n: found.length })}</p>
{#if found.length}
  <!-- Everything found starts ticked: on a first run most of it is wanted, so the work is
       unticking the few that are not. -->
  <div class="found">
    {#each found as c (c.path)}
      {@const on = !firstRun.left.includes(c.path)}
      <button class="pick" class:on aria-pressed={on} onclick={() => firstRun.toggle(c.path)}>
        <i class="box">{on ? "✓" : ""}</i>
        <b><bdi>{c.name}</bdi></b>
        <span class="mono" dir="ltr">{c.path}</span>
      </button>
    {/each}
  </div>
{/if}
<div class="row">
  {#if found.length}
    <button class="btn" disabled={!picked || firstRun.adding} onclick={() => firstRun.addPicked()}
      >{t("first.mac.add", { n: picked })}</button
    >
  {/if}
  <button class="btn t sm" style="--c:var(--violet)" onclick={() => firstRun.go("assess")}
    >{t(found.length ? "first.skip" : "first.next")}</button
  >
  <span class="grow"></span>
  <button class="btn quiet sm" onclick={() => nav.go("settings")}>{t("first.mac.folders")}</button>
</div>

<style>
  .found {
    display: grid;
    gap: 6px;
    max-block-size: 34vh;
    overflow-y: auto;
  }
  .pick {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 8px 10px;
    border-radius: 10px;
    background: var(--dim);
    text-align: start;
    opacity: 0.6;
  }
  .pick.on {
    opacity: 1;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--cyan) 45%, transparent);
  }
  .box {
    flex: none;
    inline-size: 20px;
    block-size: 20px;
    display: grid;
    place-items: center;
    border-radius: 6px;
    font-style: normal;
    color: var(--on-accent);
    box-shadow: inset 0 0 0 1px var(--line2);
  }
  .pick.on .box {
    background: var(--cyan);
    box-shadow: none;
  }
  .pick .mono {
    margin-inline-start: auto;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
