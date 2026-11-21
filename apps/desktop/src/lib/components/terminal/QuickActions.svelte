<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { KEY_ENTER, KEY_ESCAPE, QUICK_ACTIONS } from "$lib/terminal/constants";
  import { activityOf, describeNeed } from "$lib/terminal/describe";
  import type { Term } from "$lib/terminal/types";

  interface Props {
    term: Term;
  }
  let { term }: Props = $props();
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
  .hint {
    margin-inline-start: auto;
  }
</style>
