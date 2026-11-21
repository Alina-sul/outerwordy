<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { DIGEST_ACTION_MARK, DIGEST_COLOR } from "$lib/terminal/constants";
  import type { DigestKind } from "$lib/terminal/types";

  interface Props {
    kind: DigestKind;
    /** The retelling, one thought per line; `null` while it is being written. */
    text: string | null;
    error: string | null;
    /** Asks for the other retelling of the same message. */
    onswitch: (kind: DigestKind) => void;
    onclose: () => void;
  }
  let { kind, text, error, onswitch, onclose }: Props = $props();
  const other = $derived<DigestKind>(kind === "summarize" ? "explain" : "summarize");
  const lines = $derived((text ?? "").split("\n").filter((line) => line.trim()));
</script>

<!-- Sits over the lower part of the terminal: the long message it retells is right behind it,
     and closing it puts the eyes back where they were. -->
<section class="digest" style="--c:var(--{DIGEST_COLOR[kind]})" aria-live="polite">
  <header class="row">
    <b class="pixel">{t(`digest.title.${kind}`)}</b>
    <span class="grow"></span>
    <button
      class="btn sm t"
      style="--c:var(--{DIGEST_COLOR[other]})"
      onclick={() => onswitch(other)}>{t(`digest.${other}`)}</button
    >
    <button class="btn sm quiet" onclick={onclose}>{t("digest.close")}</button>
  </header>
  {#if error}
    <p class="bad" dir="auto">{error}</p>
  {:else if text === null}
    <p class="wait">{t("digest.working")}</p>
  {:else}
    {#each lines as line, i (i)}
      <!-- No dir=auto here: the retelling is in the window's language, and a line that opens
           with a file name would otherwise flip to the other side. -->
      <p class:act={line.startsWith(DIGEST_ACTION_MARK)}>{line}</p>
    {/each}
  {/if}
</section>

<style>
  .digest {
    position: absolute;
    inset-inline: 12px;
    inset-block-end: 12px;
    max-block-size: 78%;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 14px 16px;
    border-radius: 14px;
    background: var(--surface);
    color: var(--fg);
    border-block-start: 3px solid var(--c);
    box-shadow: 0 10px 40px rgb(0 0 0 / 45%);
  }
  .pixel {
    color: var(--c);
  }
  p {
    font-size: 14px;
    line-height: 1.55;
  }
  /* The one line that asks something of the person stands apart from what merely informs. */
  .act {
    padding: 8px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--amber) 16%, transparent);
    font-weight: 600;
  }
  .wait {
    color: var(--fg2);
  }
  .bad {
    color: var(--coral);
  }
</style>
