<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { ago, monthYear } from "$lib/format";
  import Sigil from "./Sigil.svelte";
  import Avatar from "./Avatar.svelte";

  interface Props {
    view: ProjectView;
    px?: number;
  }
  let { view, px = 9 }: Props = $props();
  const p = $derived(view.project);
  const lang = $derived(field.config?.lang ?? "en");
  const hint = $derived.by(() => {
    switch (view.stage) {
      case "blocked":
        return `${t("on")}: ${p.waitingOn ?? ""} · ${ago(p.waitingSince ?? p.touched?.at, lang)}`;
      case "shelf":
        return monthYear(p.shelvedAt, lang);
      default:
        return p.next ?? p.oneLiner ?? "";
    }
  });
</script>

<button class="creature" onclick={() => field.openProject(p.id)}>
  <Sigil
    cells={view.cells}
    progress={view.progress}
    color="var(--c-{p.domain})"
    {px}
    live={view.live}
  />
  <span class="name"
    >{p.title}{#if view.liveOthers.length}<span class="others"
        >{#each view.liveOthers as who (who)}<Avatar login={who} size={12} />{/each}</span
      >{/if}</span
  >
  <span class="hint" dir="auto">{hint}</span>
</button>

<style>
  .creature {
    display: grid;
    justify-items: center;
    gap: 14px;
    text-align: center;
    min-width: 0;
    padding: 14px 6px 10px;
    border-radius: 6px;
  }
  .creature:hover {
    background: var(--surface);
  }
  .name {
    font-size: 12.5px;
    display: inline-flex;
    gap: 8px;
    align-items: center;
  }
  .others {
    display: inline-flex;
    gap: 3px;
    padding: 1px;
    border: 1px solid var(--green);
    border-radius: 2px;
  }
  .hint {
    font-size: 12px;
    color: var(--fg2);
    font-weight: 300;
    max-width: 100%;
    line-height: 1.4;
  }
</style>
