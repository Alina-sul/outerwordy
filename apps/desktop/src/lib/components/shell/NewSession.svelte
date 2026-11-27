<script lang="ts">
  import { focus } from "$lib/focus";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { IMAGE_EXT, imageSave } from "$lib/terminal/api";
  import type { ProjectView } from "$lib/types";

  interface Props {
    onclose: () => void;
  }
  let { onclose }: Props = $props();

  /** A name shorter than this matches too many ordinary words to be a sign of which app is meant. */
  const NAME_MIN = 4;

  let text = $state("");
  /** Images pasted or chosen, saved to files: Claude reads an image from its path in the prompt. */
  let images = $state<{ path: string; url: string }[]>([]);
  /** The app the person picked by hand, `null` for none; `undefined` until they pick. */
  let chosen = $state<string | null | undefined>(undefined);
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

  // The app is optional: like Claude's own agents, a session can run outside every app. Until the
  // person picks by hand, an app the text names is picked for them, otherwise none.
  const app = $derived(chosen === undefined ? (named(text)?.project.id ?? null) : chosen);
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

  /** Saves each image file and shows it; anything that is not an image Claude reads is skipped. */
  async function attach(files: File[]) {
    for (const file of files) {
      const ext = IMAGE_EXT[file.type];
      if (!ext) continue;
      try {
        const path = await imageSave(new Uint8Array(await file.arrayBuffer()), ext);
        images = [...images, { path, url: URL.createObjectURL(file) }];
      } catch (e) {
        field.say(String(e));
      }
    }
  }

  /** ⌘V with an image on the clipboard attaches it, like Claude Code does; text pastes as usual. */
  function paste(e: ClipboardEvent) {
    const files = [...(e.clipboardData?.files ?? [])].filter((f) => IMAGE_EXT[f.type]);
    if (!files.length) return;
    e.preventDefault();
    void attach(files);
  }

  function choose(e: Event) {
    const input = e.currentTarget as HTMLInputElement;
    void attach([...(input.files ?? [])]);
    input.value = "";
  }

  function unattach(index: number) {
    URL.revokeObjectURL(images[index]!.url);
    images = images.filter((_, i) => i !== index);
  }

  /** The first message: what was typed, then each image as a path Claude opens. */
  function firstMessage(): string | undefined {
    const lines = images.map((img, i) => `[Image #${i + 1}] ${img.path}`);
    return [text.trim(), lines.join("\n")].filter(Boolean).join("\n\n") || undefined;
  }

  async function start() {
    busy = true;
    // An empty project runs the session in the home folder, outside every app.
    const term = await terms.start(app ?? "", "claude", { prompt: firstMessage() });
    busy = false;
    if (!term) return field.say(terms.error ?? t("error"));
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
  <textarea
    id="new-session"
    placeholder={t("new.placeholder")}
    aria-label={t("new.title")}
    dir="auto"
    bind:value={text}
    onpaste={paste}
    use:focus
  ></textarea>
  <div class="row imgs">
    {#each images as img, i (img.path)}
      <span class="thumb">
        <img src={img.url} alt={t("new.image", { n: i + 1 })} />
        <span class="mono">#{i + 1}</span>
        <button aria-label={t("new.image.remove")} onclick={() => unattach(i)}>×</button>
      </span>
    {/each}
    <label class="btn quiet sm file">
      {t("new.image.add")}
      <input
        type="file"
        accept="image/png,image/jpeg,image/gif,image/webp"
        multiple
        onchange={choose}
      />
    </label>
    {#if !images.length}<span class="mono">{t("new.image.hint")}</span>{/if}
  </div>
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
    <button
      class="app"
      class:on={app === null}
      aria-pressed={app === null}
      onclick={() => (chosen = null)}>{t("new.noApp")}</button
    >
    {#each matches as p (p.project.id)}
      <button
        class="app"
        class:on={p.project.id === app}
        aria-pressed={p.project.id === app}
        onclick={() => (chosen = p.project.id)}><bdi>{p.project.title}</bdi></button
      >
    {:else}
      {#if query.trim()}<span class="mono">{t("new.none")}</span>{/if}
    {/each}
  </div>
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
  .imgs {
    flex-wrap: wrap;
    gap: 8px;
  }
  .thumb {
    position: relative;
    display: grid;
    justify-items: center;
    gap: 2px;
    font-size: 11px;
  }
  .thumb img {
    inline-size: 64px;
    block-size: 48px;
    object-fit: cover;
    border-radius: 6px;
    box-shadow: 0 0 0 1px var(--line2);
  }
  .thumb button {
    position: absolute;
    inset-block-start: -6px;
    inset-inline-end: -6px;
    inline-size: 18px;
    block-size: 18px;
    border-radius: 999px;
    font-size: 12px;
    line-height: 1;
    background: var(--bg);
    color: var(--fg);
    box-shadow: 0 0 0 1px var(--line2);
  }
  .file {
    cursor: pointer;
  }
  .file input {
    display: none;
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
</style>
