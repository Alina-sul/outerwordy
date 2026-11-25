<script lang="ts">
  import { t } from "$lib/i18n/index.svelte";
  import { SCREEN_LABEL } from "$lib/i18n/screens";
  import { field } from "$lib/stores/field.svelte";
  import { MORE_SCREENS, nav, type Overlay, type Screen } from "$lib/stores/nav.svelte";

  let open = $state(false);
  // Discover has nothing to show until a repo that is not a project yet was found.
  const screens = $derived(
    MORE_SCREENS.filter((s) => s !== "discover" || field.candidates.length > 0),
  );
  const badge = (s: Screen) =>
    s === "review" ? field.review.length : s === "discover" ? field.candidates.length : 0;

  function go(screen: Screen) {
    open = false;
    nav.go(screen);
  }
  function show(overlay: Overlay) {
    open = false;
    nav.overlay = overlay;
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") open = false;
  }}
/>

<!-- Everything that is not daily work lives here, so the top bar holds four screens and no more. -->
<div class="more">
  <button
    class="knob"
    class:on={open}
    aria-expanded={open}
    aria-label={t("nav.more")}
    onclick={() => (open = !open)}>≡</button
  >
  {#if open}
    <button class="away" aria-label={t("close")} onclick={() => (open = false)}></button>
    <div class="drop" role="menu">
      {#each screens as s (s)}
        <button role="menuitem" class:on={nav.place.screen === s} onclick={() => go(s)}>
          <span class="grow">{t(SCREEN_LABEL[s])}</span>
          {#if badge(s)}<span class="mono">{badge(s)}</span>{/if}
        </button>
      {/each}
      <i class="sep"></i>
      <button role="menuitem" onclick={() => show("jump")}>
        <span class="grow">{t("more.jump")}</span><kbd>⌘K</kbd>
      </button>
      <button role="menuitem" onclick={() => show("paste")}>
        <span class="grow">{t("more.paste")}</span><kbd>⌘V</kbd>
      </button>
      {#if field.warnings.length}
        <i class="sep"></i>
        <button role="menuitem" onclick={() => field.say(field.warnings.join(" · "))}>
          {t("warnings", { n: field.warnings.length })}
        </button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .more {
    position: relative;
  }
  .knob {
    display: grid;
    place-items: center;
    inline-size: 32px;
    block-size: 28px;
    border-radius: 999px;
    font-size: 16px;
    color: var(--fg);
    background: var(--dim);
  }
  .knob.on {
    background: var(--cyan);
    color: var(--on-accent);
  }
  .away {
    position: fixed;
    inset: 0;
    z-index: 29;
    cursor: default;
  }
  .drop {
    position: absolute;
    inset-block-start: calc(100% + 8px);
    inset-inline-end: 0;
    z-index: 30;
    inline-size: 220px;
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 6px;
    border-radius: 12px;
    background: var(--bg);
    box-shadow:
      0 0 0 1px var(--line2),
      0 18px 50px rgba(0, 0, 0, 0.5);
  }
  .drop button {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 8px;
    text-align: start;
    font-size: 13px;
    text-transform: capitalize;
  }
  .drop button.on {
    background: var(--dim);
  }
  .sep {
    block-size: 1px;
    background: var(--line);
    margin-block: 4px;
  }
</style>
