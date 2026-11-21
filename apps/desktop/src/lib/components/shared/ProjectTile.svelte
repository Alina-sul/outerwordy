<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { OTHER_COLOR } from "$lib/constants";
  import { ago, isolate } from "$lib/format";
  import { openMoves } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import StatePill from "../terminal/StatePill.svelte";
  import Avatars from "./Avatars.svelte";
  import Sigil from "./Sigil.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  const lang = $derived(field.config?.lang ?? "en");
  const session = $derived(terms.busy(p.id));
  const open = $derived(openMoves(view, field.login).length);
  const ideas = $derived(view.notes.filter((n) => n.kind === "idea").length);
  const counts = $derived(
    [
      open ? t("count.moves", { n: open }) : "",
      view.plan ? isolate(`${view.plan.done}/${view.plan.total}`) : "",
      ideas ? t("count.ideas", { n: ideas }) : "",
    ]
      .filter(Boolean)
      .join(" · "),
  );
  const sub = $derived.by(() => {
    if (view.stage === "blocked")
      return t("tile.waiting", {
        w: p.waitingOn ?? "",
        s: ago(p.waitingSince ?? p.touched?.at, lang),
      });
    if (view.stage === "shelf") return t("stage.shelf.sub");
    return view.next ?? t("next.none");
  });
</script>

<button class="tile" onclick={() => nav.openSheet(p.id)}>
  <Sigil
    cells={view.cells}
    progress={view.progress}
    color="var(--c-{p.domain})"
    px={7}
    live={view.live}
    frame={false}
  />
  <span class="row"><bdi class="name">{p.title}</bdi><Avatars {view} /></span>
  <span class="s" dir="auto">{sub}</span>
  {#if session}<StatePill term={session} />{/if}
  {#each view.liveOthers as who (who)}
    <span class="pill" style="--c:var(--{OTHER_COLOR})">{t("here.now", { who: isolate(who) })}</span
    >
  {/each}
  {#if counts}<span class="mono">{counts}</span>{/if}
</button>
