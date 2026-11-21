<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { ago } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");
  const repo = $derived(view.repo);
</script>

{#if repo}
  <div class="kv">
    <span class="mono">{t("repo.branch")}</span>
    <span
      ><bdi dir="ltr">{repo.branch ?? "—"}</bdi>{#if repo.dirty}
        · {t("repo.dirty")}{/if}</span
    >
  </div>
  <div class="kv">
    <span class="mono">{t("repo.lastCommit")}</span>
    <span
      ><span dir="auto">{repo.lastCommit ?? "—"}</span>
      <span class="mono">{ago(repo.lastCommitAt, lang)}</span></span
    >
  </div>
  <div class="kv">
    <span class="mono">{t("repo.commits")}</span><span>{repo.commits}</span>
  </div>
  <div class="kv">
    <span class="mono">{t("repo.planned")}</span>
    <span dir="ltr"
      >{[repo.hasPlan ? "docs/PLAN.md" : "", repo.hasClaudeMd ? "CLAUDE.md" : ""]
        .filter(Boolean)
        .join(" · ") || "—"}</span
    >
  </div>
{:else}
  <span>{t("repo.none")}</span>
{/if}

<style>
  .kv:first-child {
    border-top: 0;
  }
</style>
