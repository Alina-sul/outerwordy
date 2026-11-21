<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { nav, NUMBERED_SCREENS, type Screen } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { SCREEN_LABEL } from "$lib/i18n/screens";

  // The colour of each main screen is the colour of what lives there.
  const colors: Partial<Record<Screen, string>> = {
    today: "cyan",
    field: "pink",
    sessions: "violet",
    hatchery: "green",
  };
  const onField = $derived(field.projects.filter((p) => p.stage !== "shelf").length);
  const on = (s: Screen) => nav.place.screen === s;
</script>

<nav class="rail" aria-label={t("nav.sections")}>
  {#each NUMBERED_SCREENS as s, i (s)}
    <button
      class="pixel main"
      class:on={on(s)}
      style="--c:var(--{colors[s] ?? 'pink'})"
      aria-current={on(s) ? "page" : undefined}
      onclick={() => nav.go(s)}
    >
      <i class="nd"></i>
      <span class="grow">{t(SCREEN_LABEL[s])}</span>
      {#if s === "field"}<span class="mono">{onField}</span>{/if}
      {#if s === "sessions" && terms.list.length}<span class="mono">{terms.list.length}</span>{/if}
      <kbd>⌘{i + 1}</kbd>
    </button>
  {/each}
  <span class="sp"></span>
  <button class="pixel" class:on={on("review")} onclick={() => nav.go("review")}>
    <span>{t("review")}</span>
    {#if field.review.length}<i class="alert"></i>{/if}
  </button>
  {#if field.candidates.length}
    <button class="pixel" class:on={on("discover")} onclick={() => nav.go("discover")}>
      <span>{t("discover")}</span><span class="mono">{field.candidates.length}</span>
    </button>
  {/if}
  <button class="pixel" class:on={on("list")} onclick={() => nav.go("list")}>
    <span>{t("list")}</span><kbd>⌘L</kbd>
  </button>
  <button class="pixel" class:on={on("settings")} onclick={() => nav.go("settings")}>
    <span>{t("settings")}</span><kbd>⌘,</kbd>
  </button>
</nav>

<style>
  .rail {
    border-inline-end: 1px solid var(--line);
    padding: 14px 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 150px;
    flex: none;
  }
  button {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    padding: 9px 16px;
    color: var(--fg3);
    border-inline-start: 2px solid transparent;
  }
  button:hover {
    color: var(--fg);
  }
  button.on {
    color: var(--fg);
    border-inline-start-color: var(--c, var(--pink));
    background: var(--dim);
  }
  .nd {
    width: 8px;
    height: 8px;
    border-radius: 2px;
    background: var(--c);
    opacity: 0.5;
    flex: none;
  }
  .on .nd {
    opacity: 1;
  }
  kbd {
    opacity: 0;
  }
  button:hover kbd,
  button:focus-visible kbd {
    opacity: 1;
  }
  .sp {
    flex: 1;
  }
  .alert {
    width: 6px;
    height: 6px;
    background: var(--pink);
    box-shadow: 0 0 8px var(--pink);
    border-radius: 50%;
  }
</style>
