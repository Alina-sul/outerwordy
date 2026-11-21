<script lang="ts">
  import { openUrl } from "@tauri-apps/plugin-opener";
  import { reveal } from "$lib/api";
  import { focus } from "$lib/focus";
  import type { Project, Resource } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    project: Project;
  }
  let { project: p }: Props = $props();

  let adding = $state(false);
  let label = $state("");
  let target = $state("");

  async function add() {
    const to = target.trim();
    if (!to) return;
    const resource: Resource = /^https?:\/\//.test(to)
      ? { label: label.trim() || to.replace(/^https?:\/\//, "").slice(0, 40), url: to }
      : { label: label.trim() || to.split("/").pop() || to, path: to };
    adding = false;
    label = "";
    target = "";
    await field.patch(p.id, { resources: [...p.resources, resource] });
  }
  // A patch unions lists, so taking one out has to store the record whole.
  const remove = (r: Resource) =>
    field.replace({ ...p, resources: p.resources.filter((x) => x !== r) });
  function open(r: Resource) {
    if (r.url) openUrl(r.url);
    else if (r.path) reveal(r.path);
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "Enter") add();
    if (e.key === "Escape") adding = false;
  }
</script>

<div class="stack tight">
  <span class="pixel label">{t("resources")}</span>
  <ul>
    {#if p.repo}
      <li>
        <button class="link" dir="ltr" onclick={() => openUrl(`https://github.com/${p.repo}`)}
          >github.com/{p.repo}</button
        >
      </li>
    {/if}
    {#if p.localPath}
      <li>
        <button class="link" dir="ltr" onclick={() => reveal(p.localPath ?? "")}
          >{p.localPath}</button
        ><span class="mono">{t("resources.finder")}</span>
      </li>
    {/if}
    {#each p.resources as r (r.label + (r.url ?? r.path))}
      <li>
        <button class="link" onclick={() => open(r)} dir="auto">{r.label}</button>
        <span class="mono where" dir="ltr"
          >{r.url ? r.url.replace(/^https?:\/\//, "").slice(0, 48) : r.path}</span
        >
        <button class="mono x" aria-label="{t('archive')} {r.label}" onclick={() => remove(r)}
          >×</button
        >
      </li>
    {/each}
  </ul>
  {#if adding}
    <div class="tin">
      <input
        id="res-label"
        dir="auto"
        placeholder={t("resources.label")}
        aria-label={t("resources.label")}
        bind:value={label}
      />
      <input
        id="res-target"
        dir="ltr"
        placeholder={t("resources.target")}
        aria-label={t("resources.target")}
        bind:value={target}
        onkeydown={keys}
        use:focus
      />
      <button class="btn ghost sm" onclick={add}>{t("resources.add")}</button>
    </div>
  {:else}
    <button class="mono link" onclick={() => (adding = true)}>+ {t("resources.add")}</button>
  {/if}
</div>

<style>
  .label {
    color: var(--pink);
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 6px;
  }
  li {
    display: flex;
    gap: 10px;
    align-items: baseline;
    min-width: 0;
  }
  .where {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .x {
    margin-inline-start: auto;
  }
</style>
