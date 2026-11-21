<script lang="ts">
  import { chatgptPrompt } from "$lib/chatgptPrompt";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import AssessAll from "./AssessAll.svelte";

  const found = $derived(field.candidates.length);

  async function copyPrompt() {
    await navigator.clipboard.writeText(chatgptPrompt(field.projects, field.config?.lang ?? "en"));
    field.say(t("first.chatgpt.copied"));
  }

  function done() {
    if (field.config) void field.saveConfig({ ...field.config, firstRunDone: true });
  }
</script>

<!-- Three steps in the order they feed each other: first the projects that exist on this Mac,
     then the ideas that only ChatGPT remembers, then Claude reading the folders to say where each
     one really stands. Each step has its own colour so the card never reads as one block. -->
<div class="panel tint stack" style="--c:var(--amber)">
  <div class="row">
    <div class="pixel lab flat">{t("first.title")}</div>
    <span class="grow"></span>
    <button class="btn quiet sm" onclick={done}>{t("first.done")}</button>
  </div>

  <div class="lane stack" style="--c:var(--cyan)">
    <div class="pixel lab flat">1 · {t("first.mac.title")}</div>
    <p>{t(found ? "first.mac.found" : "first.mac.none", { n: found })}</p>
    <div class="row">
      {#if found}
        <button class="btn sm" onclick={() => nav.go("discover")}>{t("first.mac.choose")}</button>
        <button class="btn fin sm" onclick={() => field.addAllCandidates()}
          >{t("discover.addAll", { n: found })}</button
        >
      {/if}
      <button class="btn t sm" style="--c:var(--cyan)" onclick={() => nav.go("settings")}
        >{t("first.mac.folders")}</button
      >
    </div>
  </div>

  <div class="lane stack" style="--c:var(--pink)">
    <div class="pixel lab flat">2 · {t("first.chatgpt.title")}</div>
    <p>{t("first.chatgpt.sub")}</p>
    <div class="row">
      <button class="btn pinkb sm" onclick={copyPrompt}>{t("first.chatgpt.copy")}</button>
      <button class="btn t sm" style="--c:var(--pink)" onclick={() => (nav.overlay = "paste")}
        >{t("first.chatgpt.import")}</button
      >
    </div>
  </div>

  <div class="lane stack" style="--c:var(--violet)">
    <div class="pixel lab flat">3 · {t("first.assess.title")}</div>
    <p>{t("first.assess.sub")}</p>
    <AssessAll />
  </div>
</div>
