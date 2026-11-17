<script lang="ts">
  import { focus } from "$lib/focus";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Sigil from "./Sigil.svelte";

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();
  let q = $state("");
  let cursor = $state(0);
  const hits = $derived(
    field.projects
      .filter((p) =>
        (p.project.title + " " + p.project.id).toLowerCase().includes(q.trim().toLowerCase()),
      )
      .slice(0, 8),
  );
  function go(i: number) {
    const hit = hits[i];
    if (!hit) return;
    field.openProject(hit.project.id);
    onclose();
  }
  function keys(e: KeyboardEvent) {
    if (e.key === "ArrowDown") cursor = Math.min(cursor + 1, hits.length - 1);
    else if (e.key === "ArrowUp") cursor = Math.max(cursor - 1, 0);
    else if (e.key === "Enter") go(cursor);
    else return;
    e.preventDefault();
  }
</script>

<div class="jump">
  <input
    id="jump"
    placeholder={t("jump.placeholder")}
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
          <span class="name" dir="auto">{h.project.title}</span>
          <span class="mono">{h.stage}</span>
        </button>
      </li>
    {/each}
  </ul>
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
    gap: 14px;
    align-items: center;
    width: 100%;
    padding: 8px 10px;
    border-radius: 3px;
    font-size: 11.5px;
  }
  li button.on,
  li button:hover {
    background: var(--surface);
  }
  li .mono {
    margin-inline-start: auto;
  }
</style>
