<script lang="ts">
  import { focus } from "$lib/focus";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import type { ProjectView } from "$lib/types";

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();

  /** A name shorter than this matches too many ordinary words to be a sign of which app is meant. */
  const NAME_MIN = 4;
  const STORAGE_KEY = "ow.new.app";

  let text = $state("");
  /** The app the person picked by hand; until then the box follows the text. */
  let chosen = $state<string | null>(null);
  let busy = $state(false);
  /** What is typed in the app search; empty shows every app. */
  let query = $state("");

  // A session needs a folder to run in, so only apps that have one on this Mac are offered.
  const apps = $derived(field.projects.filter((p) => p.project.localPath));

  /** The app a request names, by its title or id. A spec almost always says which app it is for. */
  function named(request: string): ProjectView | undefined {
    const lower = request.toLowerCase();
    return apps.find((p) =>
      [p.project.title, p.project.id].some(
        (name) => name.length >= NAME_MIN && lower.includes(name.toLowerCase()),
      ),
    );
  }

  function remembered(): string | null {
    try {
      return localStorage.getItem(STORAGE_KEY);
    } catch {
      return null;
    }
  }

  // The app named in the text wins; then the one on screen; then the one used last time.
  const guess = $derived(
    named(text)?.project.id ??
      terms.byId(terms.current)?.project ??
      remembered() ??
      apps[0]?.project.id ??
      null,
  );
  const app = $derived(chosen ?? guess);
  const matches = $derived(
    apps.filter((p) =>
      [p.project.title, p.project.id].some((name) =>
        name.toLowerCase().includes(query.trim().toLowerCase()),
      ),
    ),
  );

  /** Enter in the search takes the first app it found. */
  function pickFirst(e: KeyboardEvent) {
    if (e.key !== "Enter" || e.metaKey || e.ctrlKey || !matches[0]) return;
    e.preventDefault();
    chosen = matches[0].project.id;
    query = "";
  }

  async function start() {
    if (!app) return field.say(t("new.pickApp"));
    busy = true;
    const term = await terms.start(app, "claude", { prompt: text.trim() || undefined });
    busy = false;
    if (!term) return field.say(terms.error ?? t("error"));
    try {
      localStorage.setItem(STORAGE_KEY, app);
    } catch {
      // Without storage the next session starts from the app on screen.
    }
    terms.focus(term.id);
    nav.go("sessions");
    onclose();
  }

  function keys(e: KeyboardEvent) {
    if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      e.stopPropagation();
      void start();
    }
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="new" onkeydown={keys}>
  <span class="pixel">{t("new.title")}</span>
  {#if !apps.length}
    <p>{t("new.noApps")}</p>
  {:else}
    <textarea
      id="new-session"
      placeholder={t("new.placeholder")}
      aria-label={t("new.title")}
      dir="auto"
      bind:value={text}
      use:focus
    ></textarea>
    <div class="row">
      <label class="mono" for="new-app">{t("new.app")}</label>
      <input
        id="new-app"
        type="search"
        placeholder={t("new.search")}
        bind:value={query}
        onkeydown={pickFirst}
      />
      <span class="grow"></span>
      <button class="btn" disabled={busy} onclick={start}>{t("new.start")} <kbd>⌘↵</kbd></button>
    </div>
    <div class="apps">
      {#each matches as p (p.project.id)}
        <button
          class="app"
          class:on={p.project.id === app}
          aria-pressed={p.project.id === app}
          onclick={() => (chosen = p.project.id)}><bdi>{p.project.title}</bdi></button
        >
      {:else}
        <span class="mono">{t("new.none")}</span>
      {/each}
    </div>
  {/if}
</div>

<style>
  .new {
    display: flex;
    flex-direction: column;
    gap: 12px;
    padding: 18px;
  }
  textarea {
    min-block-size: 150px;
    max-block-size: 46vh;
    resize: vertical;
    padding: 12px 14px;
    border-radius: 10px;
    background: var(--surface);
    color: var(--fg);
    font: 14px/1.5 var(--mono);
    box-shadow: inset 0 0 0 1px var(--line2);
  }
  input {
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--surface);
    color: var(--fg);
    font-size: 13px;
    box-shadow: inset 0 0 0 1px var(--line2);
    inline-size: min(240px, 50%);
  }
  .apps {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    max-block-size: 120px;
    overflow: auto;
  }
  .app {
    padding: 5px 11px;
    border-radius: 999px;
    font-size: 12.5px;
    color: var(--fg2);
    background: var(--surface);
    box-shadow: inset 0 0 0 1px var(--line2);
  }
  .app.on {
    background: var(--cyan);
    color: var(--on-accent);
    font-weight: 600;
    box-shadow: none;
  }
  p {
    color: var(--fg2);
  }
</style>
