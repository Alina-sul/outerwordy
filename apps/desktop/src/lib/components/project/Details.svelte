<script lang="ts">
  import { untrack } from "svelte";
  import type { Project } from "$lib/types";
  import { DOMAINS } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";

  interface Props {
    project: Project;
  }
  let { project }: Props = $props();

  // A plain form over the fields ChatGPT may not have filled in. Drafts start from the record
  // once (untracked on purpose) and are stored as one replace on submit.
  const start = untrack(() => project);
  let title = $state(start.title);
  let oneLiner = $state(start.oneLiner ?? "");
  let domain = $state(start.domain);
  let category = $state(start.category ?? "");
  let owner = $state(start.owner);
  let collaborators = $state(start.collaborators.join(", "));
  let repo = $state(start.repo ?? "");
  let localPath = $state(start.localPath ?? "");
  let tags = $state(start.tags.join(", "));
  let effort = $state(start.effort ?? "");

  const list = (s: string) =>
    s
      .split(",")
      .map((x) => x.trim())
      .filter(Boolean);
  async function save() {
    await field.replace({
      ...project,
      title: title.trim() || project.title,
      oneLiner: oneLiner.trim() || undefined,
      domain,
      category: category.trim() || undefined,
      owner: owner.trim() || project.owner,
      collaborators: list(collaborators),
      repo: repo.trim() || undefined,
      localPath: localPath.trim() || undefined,
      tags: list(tags),
      effort: effort.trim() || undefined,
    });
  }
</script>

<form class="details" onsubmit={(e) => (e.preventDefault(), save())}>
  <label
    ><span class="mono">{t("details.title")}</span><input
      id="d-title"
      bind:value={title}
      dir="auto"
    /></label
  >
  <label
    ><span class="mono">{t("details.oneLiner")}</span><input
      id="d-one"
      bind:value={oneLiner}
      dir="auto"
    /></label
  >
  <label
    ><span class="mono">{t("details.domain")}</span>
    <select id="d-domain" bind:value={domain}>
      {#each DOMAINS as d (d)}<option value={d}>{t(`domain.${d}` as Key)}</option>{/each}
    </select>
  </label>
  <label
    ><span class="mono">{t("details.category")}</span><input
      id="d-category"
      bind:value={category}
      list="d-categories"
      dir="auto"
    /></label
  >
  <datalist id="d-categories">
    {#each field.categories as c (c)}<option value={c}></option>{/each}
  </datalist>
  <label
    ><span class="mono">{t("details.owner")}</span><input id="d-owner" bind:value={owner} /></label
  >
  <label
    ><span class="mono">{t("details.collaborators")}</span><input
      id="d-collab"
      bind:value={collaborators}
      placeholder="login, login"
    /></label
  >
  <label
    ><span class="mono">{t("details.repo")}</span><input
      id="d-repo"
      bind:value={repo}
      placeholder="owner/name"
    /></label
  >
  <label
    ><span class="mono">{t("details.path")}</span><input
      id="d-path"
      bind:value={localPath}
      placeholder="~/…"
    /></label
  >
  <label
    ><span class="mono">{t("details.tags")}</span><input
      id="d-tags"
      bind:value={tags}
      placeholder="a, b"
    /></label
  >
  <label
    ><span class="mono">{t("details.effort")}</span><input
      id="d-effort"
      bind:value={effort}
      placeholder="hours · days · weeks · months"
    /></label
  >
  <button class="btn ghost" type="submit">{t("details.save")}</button>
</form>

<style>
  .details {
    display: grid;
    gap: 8px;
  }
  label {
    display: grid;
    grid-template-columns: 110px 1fr;
    gap: 10px;
    align-items: center;
  }
  input,
  select {
    width: 100%;
    font-size: 12.5px;
    padding: 5px 8px;
  }
  select {
    color: var(--fg);
    background: var(--surface);
    border: 1px solid var(--line2);
    border-radius: 3px;
  }
  button {
    justify-self: start;
    margin-top: 4px;
  }
</style>
