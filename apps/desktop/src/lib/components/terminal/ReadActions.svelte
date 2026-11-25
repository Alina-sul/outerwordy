<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { DIGEST_COLOR, NEED_PROMPT } from "$lib/terminal/constants";
  import type { DigestKind, Term } from "$lib/terminal/types";

  interface Props {
    term: Term;
    /** Asks for Claude's latest message retold short. */
    ondigest: (kind: DigestKind) => void;
  }
  let { term, ondigest }: Props = $props();
  const DIGEST_KINDS: DigestKind[] = ["summarize", "explain"];
</script>

<!-- Only reading helpers live under the terminal. Everything else the person types into the
     terminal itself, which is the real Claude Code; buttons for it would be a second way to do
     the same thing. -->
{#if term.kind === "claude"}
  <div class="under">
    {#each DIGEST_KINDS as kind (kind)}
      <button
        class="chip read"
        style="--c:var(--{DIGEST_COLOR[kind]})"
        disabled={!term.state}
        onclick={() => ondigest(kind)}>{t(`digest.${kind}`)}</button
      >
    {/each}
    <button
      class="chip read"
      style="--c:var(--violet)"
      onclick={() => terms.say(term.id, NEED_PROMPT)}>{t("read.need")}</button
    >
    <span class="mono hint">{t("term.hint")}</span>
  </div>
{/if}

<style>
  .under {
    display: flex;
    gap: 7px;
    flex-wrap: wrap;
    align-items: center;
    padding-block-start: 10px;
  }
  .read {
    background: color-mix(in srgb, var(--c) 18%, transparent);
    color: var(--c);
    font-weight: 600;
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 45%, transparent);
  }
  .read:disabled {
    opacity: 0.45;
  }
  .hint {
    margin-inline-start: auto;
  }
</style>
