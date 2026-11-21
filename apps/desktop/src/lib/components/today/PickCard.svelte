<script lang="ts">
  import { REASON_COLOR } from "$lib/constants";
  import { isolate } from "$lib/format";
  import { openMoves } from "$lib/moves";
  import { day, type Offer } from "$lib/stores/day.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import Avatars from "../shared/Avatars.svelte";
  import Sigil from "../shared/Sigil.svelte";

  interface Props {
    offer: Offer;
  }
  let { offer }: Props = $props();
  const view = $derived(offer.view);
  const p = $derived(view.project);
  const on = $derived(day.picks.includes(p.id));
  const reason = $derived(offer.suggestion.reason);
</script>

<div class="tile" class:sel={on}>
  <button
    class="tick"
    aria-pressed={on}
    aria-label={t("today.pickFor", { p: isolate(p.title) })}
    onclick={() => day.toggle(p.id)}>{on ? "✓" : ""}</button
  >
  <button class="main" onclick={() => nav.openSheet(p.id)}>
    <span class="row">
      <Sigil
        cells={view.cells}
        progress={view.progress}
        color="var(--c-{p.domain})"
        px={7}
        frame={false}
      /><Avatars {view} />
    </span>
    <bdi class="name">{p.title}</bdi>
    <span class="pill wrap" style="--c:var(--{REASON_COLOR[reason]})"
      >{t(`reason.${reason}` as Key, { n: offer.suggestion.n })}</span
    >
    <span class="mono">
      {t("moves.open", { n: openMoves(view, field.login).length })}{#if view.plan}
        · <bdi dir="ltr">{view.plan.done}/{view.plan.total}</bdi>{/if}
    </span>
  </button>
</div>
