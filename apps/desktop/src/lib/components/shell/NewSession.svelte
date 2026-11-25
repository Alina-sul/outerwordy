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

<div class="new">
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
      onkeydown={keys}
      use:focus
    ></textarea>
    <div class="row">
      <label class="mono" for="new-app">{t("new.app")}</label>
      <select
        id="new-app"
        value={app ?? ""}
        onchange={(e) => (chosen = (e.currentTarget as HTMLSelectElement).value)}
      >
        {#each apps as p (p.project.id)}
          <option value={p.project.id}>{p.project.title}</option>
        {/each}
      </select>
      <span class="grow"></span>
      <button class="btn" disabled={busy} onclick={start}>{t("new.start")} <kbd>⌘↵</kbd></button>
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
  select {
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--surface);
    color: var(--fg);
    font-size: 13px;
    box-shadow: inset 0 0 0 1px var(--line2);
    max-inline-size: 60%;
  }
  p {
    color: var(--fg2);
  }
</style>
