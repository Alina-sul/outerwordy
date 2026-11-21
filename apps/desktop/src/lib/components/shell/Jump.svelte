<script lang="ts">
  import { JUMP_LIMIT, STAGE_COLOR } from "$lib/constants";
  import { focus } from "$lib/focus";
  import type { ProjectView } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import Sigil from "../shared/Sigil.svelte";

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();
  let q = $state("");
  let cursor = $state(0);

  // Recent projects lead, in the order they were opened; everything else follows.
  const ordered = $derived.by(() => {
    const recent = nav.recent.flatMap((id) => field.find(id) ?? []);
    return [...recent, ...field.projects.filter((p) => !nav.recent.includes(p.project.id))];
  });
  const matches = (p: ProjectView) =>
    `${p.project.title} ${p.project.id}`.toLowerCase().includes(q.trim().toLowerCase());
  const hits = $derived(ordered.filter(matches).slice(0, JUMP_LIMIT));

  /** Enter opens the project; ⌥Enter opens its popup where you are. */
  function go(i: number, peek = false) {
    const hit = hits[i];
    if (!hit) return;
    onclose();
    if (peek) nav.openSheet(hit.project.id);
    else nav.openProject(hit.project.id);
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowDown") cursor = Math.min(cursor + 1, hits.length - 1);
    else if (e.key === "ArrowUp") cursor = Math.max(cursor - 1, 0);
    else if (e.key === "Enter") go(cursor, e.altKey);
    else return;
    e.preventDefault();
  }
</script>

<div class="jump">
  <input
    id="jump"
    placeholder={t("jump.placeholder")}
    aria-label={t("jump.placeholder")}
    bind:value={q}
    oninput={() => (cursor = 0)}
    onkeydown={keys}
    use:focus
  />
  <ul>
    {#each hits as h, i (h.project.id)}
      <li>
        <button class:on={i === cursor} onclick={() => go(i)}>
          <Sigil
            cells={h.cells}
            progress={h.progress}
            color="var(--c-{h.project.domain})"
            px={2.5}
            frame={false}
          />
          <bdi class="name">{h.project.title}</bdi>
          {#if nav.recent.includes(h.project.id)}<span class="mono">{t("jump.recent")}</span>{/if}
          <span class="pill" style="--c:var(--{STAGE_COLOR[h.stage]})"
            >{t(`stage.${h.stage}` as Key)}</span
          >
        </button>
      </li>
    {/each}
  </ul>
  <span class="mono">{t("jump.hint")}</span>
</div>

<style>
  .jump {
    display: grid;
    gap: 8px;
    padding: 16px;
  }
  input {
    width: 100%;
    font-size: 15px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
  }
  li button {
    display: flex;
    gap: 12px;
    align-items: center;
    width: 100%;
    padding: 8px 10px;
    border-radius: 8px;
    font-size: 12px;
  }
  li button.on,
  li button:hover {
    background: var(--surface);
  }
  li .name {
    flex: 1;
    min-width: 0;
  }
</style>
