<script lang="ts">
  import type { MoveKind, ProjectView, Size } from "$lib/types";
  import { MOVE_KINDS, NEW_MOVE_KIND, NEW_MOVE_SIZE, SIZES } from "$lib/constants";
  import { groupMoves } from "$lib/moves";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import MoveRow from "./MoveRow.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const groups = $derived(groupMoves(view.moves));

  let text = $state("");
  let size = $state<Size>(NEW_MOVE_SIZE);
  let kind = $state<MoveKind>(NEW_MOVE_KIND);

  async function add() {
    const body = text.trim();
    if (!body) return;
    if (await field.addMove(view.project.id, body, size, kind)) text = "";
  }
</script>

{#each groups as g (g.state)}
  <div class="grp" style="--c:var(--{g.color})">
    <div class="pixel lab">{t(`group.${g.state}` as Key)} {g.moves.length}</div>
    {#each g.moves as move (move.id)}
      <MoveRow projectId={view.project.id} {move} />
    {/each}
  </div>
{/each}
<form class="tin" onsubmit={(e) => (e.preventDefault(), add())}>
  <input
    type="text"
    dir="auto"
    placeholder={t("move.add.placeholder")}
    aria-label={t("move.add.label")}
    bind:value={text}
  />
  <select bind:value={kind} aria-label={t("move.kind")}>
    {#each MOVE_KINDS as k (k)}<option value={k}>{t(`kind.${k}` as Key)}</option>{/each}
  </select>
  <select bind:value={size} aria-label={t("move.size")} dir="ltr">
    {#each SIZES as s (s)}<option value={s}>{s}</option>{/each}
  </select>
  <button class="btn t sm" style="--c:var(--violet)" type="submit">{t("add")}</button>
</form>
