<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import type { Term } from "$lib/terminal/types";
  import QuickActions from "./QuickActions.svelte";
  import Terminal from "./Terminal.svelte";

  interface Props {
    term: Term;
  }
  let { term }: Props = $props();

  /** Why the terminal is covered: its program ended, or it could not be reached. */
  let stopped = $state<{ code: number } | { error: string } | null>(null);
  /** Bumped to mount a fresh terminal, which starts the session's program again. */
  let round = $state(0);

  function again() {
    stopped = null;
    round += 1;
  }
</script>

<div class="pane">
  {#key round}
    <Terminal
      id={term.id}
      onexit={(code) => (stopped = { code })}
      onerror={(error) => (stopped = { error })}
    />
  {/key}
  {#if stopped}
    <div class="over">
      <b dir="auto"
        >{"error" in stopped ? stopped.error : t("term.exited", { code: stopped.code })}</b
      >
      {#if term.kind === "claude"}<p>{t("term.exited.sub")}</p>{/if}
      <div class="row">
        <button class="btn vio" onclick={again}>{t("term.again")}</button>
        <button class="btn ghost" onclick={() => terms.end(term.id)}>{t("term.end")}</button>
      </div>
    </div>
  {/if}
</div>
{#if !stopped}<QuickActions {term} />{/if}

<style>
  .pane {
    position: relative;
    block-size: clamp(300px, 54vh, 680px);
  }
  .over {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    padding: 24px;
    text-align: center;
    border-radius: 0 10px 10px 10px;
    background: color-mix(in srgb, var(--term) 88%, transparent);
    color: var(--tfg);
  }
  .over p {
    color: var(--tdim);
  }
  .over .ghost {
    color: var(--tfg);
  }
</style>
