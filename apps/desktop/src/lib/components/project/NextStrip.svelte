<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { ago } from "$lib/format";
  import { nextMove } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import KindPill from "../shared/KindPill.svelte";
  import MoveButtons from "../shared/MoveButtons.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  const lang = $derived(field.config?.lang ?? "en");
  const move = $derived(nextMove(view, field.login));
</script>

{#if view.stage === "blocked"}
  <div class="nextstrip" style="--c:var(--amber)">
    <span class="pixel">{t("strip.on")}</span>
    <div class="m" dir="auto">{p.waitingOn} · {ago(p.waitingSince, lang)}</div>
  </div>
{:else if move}
  <div class="nextstrip" style="--c:var(--cyan)">
    <span class="pixel">{t(move.state === "doing" ? "strip.doing" : "next")}</span>
    <div class="m" dir="auto">{move.text}</div>
    <KindPill {move} />
    <MoveButtons projectId={p.id} {move} small />
  </div>
{:else}
  <div class="nextstrip" style="--c:var(--fg3)">
    <span class="pixel">{t("next")}</span>
    <div class="m none">
      {view.next ?? t(view.stage === "shelf" ? "strip.shipped" : "strip.none")}
    </div>
  </div>
{/if}

<style>
  .none {
    color: var(--fg3);
  }
</style>
