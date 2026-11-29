<script lang="ts">
  import { focus } from "$lib/focus";
  import { ideaPrompt } from "$lib/ideaPrompt";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";

  let text = $state("");
  let busy = $state(false);

  /** Opens a session outside every app (the project has no folder yet) that starts planning it. */
  async function start() {
    if (!text.trim()) return;
    busy = true;
    const term = await terms.start("", "claude", { prompt: ideaPrompt(text) });
    busy = false;
    if (!term) return field.say(terms.error ?? t("error"));
    text = "";
    terms.focus(term.id);
    nav.go("sessions");
  }

  function keys(e: KeyboardEvent) {
    if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
      e.preventDefault();
      void start();
    }
  }
</script>

<div class="panel tint stack" style="--c:var(--pink)">
  <div class="pixel lab flat">{t("idea.title")}</div>
  <p>{t("idea.sub")}</p>
  <textarea
    rows="8"
    dir="auto"
    placeholder={t("idea.placeholder")}
    aria-label={t("idea.title")}
    bind:value={text}
    onkeydown={keys}
    use:focus
  ></textarea>
  <div class="row">
    <button class="btn pinkb sm" disabled={busy || !text.trim()} onclick={start}
      >{t("idea.start")} <kbd>⌘↵</kbd></button
    >
    <span class="mono">{t("idea.cost")}</span>
  </div>
</div>

<style>
  textarea {
    inline-size: 100%;
    max-block-size: 46vh;
    resize: vertical;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--surface);
    color: var(--fg);
    font: 13px/1.5 var(--mono);
    box-shadow: inset 0 0 0 1px var(--line2);
  }
</style>
