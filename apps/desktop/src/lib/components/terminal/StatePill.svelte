<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { ACTIVITY_COLOR, ACTIVITY_LABEL, activityOf, describeNeed } from "$lib/terminal/describe";
  import type { Term } from "$lib/terminal/types";

  interface Props {
    term: Term;
    /** Only the dot, for a tab or a tight row. */
    dotOnly?: boolean;
  }
  let { term, dotOnly = false }: Props = $props();
  const activity = $derived(activityOf(term));
  const need = $derived(term.state?.need);
  const detail = $derived(
    need
      ? t(describeNeed(need).key, { tool: need.text })
      : activity === "running"
        ? (term.state?.tool ?? "")
        : "",
  );
</script>

{#if dotOnly}
  <i
    class="dot"
    class:spin={activity === "running"}
    class:pulse={activity === "needs"}
    style="--c:var(--{ACTIVITY_COLOR[activity]})"
    aria-label={t(ACTIVITY_LABEL[activity])}
  ></i>
{:else}
  <span class="pill" style="--c:var(--{ACTIVITY_COLOR[activity]})">
    <i class="dot" class:spin={activity === "running"} class:pulse={activity === "needs"}></i>
    {t(ACTIVITY_LABEL[activity])}{#if detail}
      · <bdi>{detail}</bdi>{/if}
  </span>
{/if}

<style>
  /* The one thing in the app allowed to pulse: a session waiting for the person. */
  .pulse {
    animation: pulse 1.6s infinite;
  }
  @keyframes pulse {
    50% {
      box-shadow: 0 0 0 5px color-mix(in srgb, var(--c) 30%, transparent);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .pulse {
      animation: none;
    }
  }
</style>
