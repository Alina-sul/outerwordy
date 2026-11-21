<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { DIGEST_COLOR, KEY_ENTER, KEY_ESCAPE, QUICK_ACTIONS } from "$lib/terminal/constants";
  import { activityOf, describeNeed } from "$lib/terminal/describe";
  import type { DigestKind, Term } from "$lib/terminal/types";

  interface Props {
    term: Term;
    /** Asks for Claude's latest message retold short. */
    ondigest: (kind: DigestKind) => void;
  }
  let { term, ondigest }: Props = $props();
  const DIGEST_KINDS: DigestKind[] = ["summarize", "explain"];
  const need = $derived(term.state?.need ? describeNeed(term.state.need) : null);
</script>

<!-- Buttons that type for you. They sit under the terminal because that is where the eyes are
     after reading its output; the first one is whatever the session's state calls for. -->
<div class="under">
  {#if term.kind === "claude"}
    {#if need?.acceptWithEnter}
      <button class="chip lead" onclick={() => terms.press(term.id, KEY_ENTER)}
        >{t(need.key, { tool: term.state?.need?.text ?? "" })}</button
      >
    {:else if activityOf(term) === "running"}
      <button
        class="chip stop"
        style="--c:var(--coral)"
        onclick={() => terms.press(term.id, KEY_ESCAPE)}>{t("term.interrupt")}</button
      >
    {/if}
    <!-- Reading helpers come before the typing ones: after a long message the first question is
         what it said, and only then what to answer. -->
    {#each DIGEST_KINDS as kind (kind)}
      <button
        class="chip read"
        style="--c:var(--{DIGEST_COLOR[kind]})"
        disabled={!term.state}
        onclick={() => ondigest(kind)}>{t(`digest.${kind}`)}</button
      >
    {/each}
    <i class="sep"></i>
    {#each QUICK_ACTIONS as action (action.key)}
      <!-- dir=auto keeps a command such as /next-task reading left to right in a Hebrew window. -->
      <button class="chip" dir="auto" onclick={() => terms.say(term.id, action.text)}
        >{t(action.key)}</button
      >
    {/each}
  {/if}
  <span class="mono hint">{t("term.hint")}</span>
</div>

<style>
  .under {
    display: flex;
    gap: 7px;
    flex-wrap: wrap;
    align-items: center;
    padding-block-start: 10px;
  }
  .lead {
    background: var(--amber);
    color: var(--on-accent);
    font-weight: 600;
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--amber) 22%, transparent);
  }
  .stop {
    color: var(--c);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--c) 45%, transparent);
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
  .sep {
    inline-size: 1px;
    block-size: 18px;
    background: var(--line2);
  }
  .hint {
    margin-inline-start: auto;
  }
</style>
