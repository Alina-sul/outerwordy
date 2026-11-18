<script lang="ts">
  import { onMount } from "svelte";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { STAGES } from "$lib/types";
  import { initial } from "$lib/format";
  import Rail from "$lib/components/Rail.svelte";
  import StageScreen from "$lib/components/StageScreen.svelte";
  import OpenProject from "$lib/components/OpenProject.svelte";
  import Review from "$lib/components/Review.svelte";
  import ListView from "$lib/components/ListView.svelte";
  import Settings from "$lib/components/Settings.svelte";
  import PasteSheet from "$lib/components/PasteSheet.svelte";
  import Jump from "$lib/components/Jump.svelte";

  let overlay = $state<"paste" | "jump" | null>(null);
  let review = $state<Review | null>(null);

  const people = $derived(
    [
      ...new Set(field.projects.flatMap((p) => [p.project.owner, ...p.project.collaborators])),
    ].sort(),
  );

  /** Browser mode only: `#view=open&id=partgeist&stage=ideas&lang=he&theme=light` for screenshots. */
  async function applyHash() {
    if ("__TAURI_INTERNALS__" in window || !location.hash) return;
    const q = new URLSearchParams(location.hash.slice(1));
    const lang = q.get("lang");
    const theme = q.get("theme");
    if (field.config && (lang || theme)) {
      await field.saveConfig({
        ...field.config,
        lang: (lang ?? field.config.lang) as never,
        theme: (theme ?? field.config.theme) as never,
      });
    }
    const stage = q.get("stage");
    if (stage) field.showField(stage as never);
    const view = q.get("view");
    const id = q.get("id");
    if (view === "open" && id) field.openProject(id);
    else if (view) field.show(view as never);
    if (q.get("tips")) field.tipsOn = true;
  }

  onMount(() => {
    field.load().then(applyHash);
    // Sessions change outside the app; a slow refresh keeps the live dots honest.
    const timer = setInterval(() => field.load(), 60_000);
    const onFocus = () => field.load();
    window.addEventListener("focus", onFocus);
    return () => {
      clearInterval(timer);
      window.removeEventListener("focus", onFocus);
    };
  });

  function inField(e: KeyboardEvent): boolean {
    const el = e.target as HTMLElement | null;
    return !!el && (el.tagName === "INPUT" || el.tagName === "TEXTAREA");
  }

  function keydown(e: KeyboardEvent) {
    const meta = e.metaKey || e.ctrlKey;
    if (e.key === "Escape") {
      if (overlay) overlay = null;
      else if (field.view !== "field") field.showField(field.stage);
      return;
    }
    if (inField(e)) {
      if (meta && e.key === "Enter" && overlay === "paste")
        document.querySelector<HTMLButtonElement>(".sheet .btn")?.click();
      return;
    }
    if (meta && e.key >= "1" && e.key <= "4") {
      field.showField(STAGES[Number(e.key) - 1]!);
    } else if (meta && e.key.toLowerCase() === "l") {
      field.show("list");
    } else if (meta && e.key.toLowerCase() === "r") {
      field.show("review");
    } else if (meta && e.key === ",") {
      field.show("settings");
    } else if (meta && e.key.toLowerCase() === "k") {
      overlay = "jump";
    } else if (meta && e.key.toLowerCase() === "v") {
      // The paste event that follows lands in the sheet's textarea, which autofocuses.
      overlay = "paste";
      return;
    } else if (meta && e.key === "Enter" && field.view === "open" && field.open) {
      field.continueInTerminal(field.open.project.id, field.open.sessions[0]?.id);
    } else if (e.key === "?") {
      field.tipsOn = !field.tipsOn;
    } else if (field.view === "review" && ["1", "2", "3"].includes(e.key)) {
      review?.pick(Number(e.key));
    } else {
      return;
    }
    e.preventDefault();
  }
</script>

<svelte:window onkeydown={keydown} />

<div class="app" class:tips-on={field.tipsOn}>
  <header class="top" data-tauri-drag-region>
    <span class="pixel wm">OUTERWORDY</span>
    <span class="right">
      {#if field.warnings.length}<span class="mono" title={field.warnings.join("\n")}
          >{t("warnings", { n: field.warnings.length })}</span
        >{/if}
      <label class="knob mono" data-tip={t("look.size.tip")}>
        <span class="pixel">Aa</span>
        <input
          id="text-scale"
          type="range"
          min="0.8"
          max="1.6"
          step="0.05"
          value={field.config?.textScale ?? 1}
          oninput={(e) =>
            field.applyLook(Number(e.currentTarget.value), field.config?.contrast ?? 60)}
          onchange={(e) =>
            field.config &&
            field.saveConfig({ ...field.config, textScale: Number(e.currentTarget.value) })}
        />
      </label>
      <label class="knob mono" data-tip={t("look.contrast.tip")}>
        <span class="pixel">◐</span>
        <input
          id="contrast"
          type="range"
          min="0"
          max="100"
          step="5"
          value={field.config?.contrast ?? 60}
          oninput={(e) =>
            field.applyLook(field.config?.textScale ?? 1, Number(e.currentTarget.value))}
          onchange={(e) =>
            field.config &&
            field.saveConfig({ ...field.config, contrast: Number(e.currentTarget.value) })}
        />
      </label>
      <button class="mono" onclick={() => (overlay = "paste")} data-tip={t("paste.tip")}
        >{t("paste")} <kbd>⌘V</kbd></button
      >
      <button class="mono" onclick={() => (overlay = "jump")}>{t("jump")} <kbd>⌘K</kbd></button>
      <button class="mono" onclick={() => (field.tipsOn = !field.tipsOn)}
        >{t("explain")} <kbd>?</kbd></button
      >
      {#each people as who (who)}<span
          class="pxav"
          style="background: var(--c-{who === field.config?.user ? 'software' : 'electronics'})"
          >{initial(who)}</span
        >{/each}
    </span>
  </header>

  <div class="body">
    <Rail />
    <main>
      {#if field.loading}
        <p class="mono center">{t("loading")}</p>
      {:else if field.view === "open" && field.open}
        <OpenProject view={field.open} />
      {:else if field.view === "review"}
        <Review bind:this={review} />
      {:else if field.view === "list"}
        <ListView />
      {:else if field.view === "settings"}
        <Settings />
      {:else}
        <StageScreen />
      {/if}
    </main>
  </div>

  {#if overlay}
    <button class="scrim" aria-label="close" onclick={() => (overlay = null)}></button>
    <div class="panel" class:wide={overlay === "paste"}>
      {#if overlay === "paste"}
        <PasteSheet onclose={() => (overlay = null)} />
      {:else}
        <Jump onclose={() => (overlay = null)} />
      {/if}
    </div>
  {/if}

  {#if field.toast}
    <div class="toast" dir="auto">{field.toast}</div>
  {/if}
</div>

<style>
  .app {
    height: 100%;
    display: grid;
    grid-template-rows: 48px 1fr;
    position: relative;
  }
  .top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 22px 0 84px;
    border-bottom: 1px solid var(--line);
  }
  :global([dir="rtl"]) .top {
    padding: 0 84px 0 22px;
  }
  .wm {
    color: var(--fg2);
    letter-spacing: 0.16em;
    font-size: 10px;
  }
  .right {
    display: flex;
    align-items: center;
    gap: 16px;
  }
  .right button {
    color: var(--fg3);
  }
  .right button:hover {
    color: var(--fg2);
  }
  .pxav {
    width: 16px;
    height: 16px;
    display: inline-grid;
    place-items: center;
    font: 700 7px var(--pixel);
    color: var(--on-accent);
    border-radius: 2px;
  }
  .body {
    display: flex;
    min-height: 0;
  }
  main {
    flex: 1;
    min-width: 0;
    min-height: 0;
  }
  .center {
    text-align: center;
    padding-top: 60px;
  }
  .scrim {
    position: absolute;
    inset: 0;
    background: rgba(5, 7, 20, 0.55);
    z-index: 20;
  }
  .panel {
    position: absolute;
    top: 60px;
    inset-inline: 0;
    margin: 0 auto;
    width: min(560px, 92vw);
    background: var(--bg);
    border: 1px solid var(--line2);
    border-radius: 8px;
    box-shadow: 0 30px 80px rgba(0, 0, 0, 0.5);
    z-index: 30;
    max-height: calc(100% - 90px);
    overflow: auto;
  }
  .panel.wide {
    width: min(760px, 94vw);
  }
  .toast {
    position: absolute;
    bottom: 18px;
    inset-inline-start: 50%;
    transform: translateX(-50%);
    background: var(--fg);
    color: var(--bg);
    padding: 8px 14px;
    border-radius: 3px;
    font-size: 12.5px;
    z-index: 40;
    max-width: 70%;
  }
  :global([dir="rtl"]) .toast {
    transform: translateX(50%);
  }
</style>
