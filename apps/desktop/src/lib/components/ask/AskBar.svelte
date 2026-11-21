<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import * as api from "$lib/terminal/api";
  import type { AskMode, AskReply } from "$lib/terminal/types";
  import AskCard from "./AskCard.svelte";

  interface Props {
    view: ProjectView;
    /** The button that leads here: updating the moves beside a move list, asking elsewhere. */
    lead: AskMode;
  }
  let { view, lead }: Props = $props();

  let said = $state("");
  /** The run in flight, or the one whose result is on the card. */
  let asked = $state<{ mode: AskMode; text: string } | null>(null);
  let reply = $state<AskReply | null>(null);
  let busy = $state(false);
  const other = $derived<AskMode>(lead === "moves" ? "ask" : "moves");
  const label = (mode: AskMode) => t(mode === "moves" ? "ask.moves" : "ask.ask");

  /**
   * One line in, one run, one card back. Nothing is written until the card's Apply. An
   * assessment needs no line; anything typed goes along as what to look at.
   */
  async function send(mode: AskMode) {
    const text = said.trim();
    if ((!text && mode !== "assess") || busy) return;
    asked = { mode, text: text || t("ask.assess") };
    reply = null;
    busy = true;
    said = "";
    try {
      reply = await api.ask(view.project.id, mode, text);
    } catch (e) {
      field.say(String(e));
      said = text;
      asked = null;
    } finally {
      busy = false;
    }
  }

  function clear() {
    asked = null;
    reply = null;
  }
</script>

<div class="askbar tint" style="--c:var(--violet)">
  <div class="pixel lab flat">{t("ask.title")}</div>
  {#if busy && asked}
    <div class="card row">
      <i class="dot spin" style="--c:var(--violet)"></i><b
        >{t(asked.mode === "assess" ? "ask.assessing" : "ask.busy")}</b
      >
      <span class="mono" dir="auto">{asked.text}</span>
    </div>
  {:else if reply && asked}
    <AskCard {view} question={asked.text} mode={asked.mode} {reply} onclose={clear} />
  {/if}
  <form
    class="row"
    onsubmit={(e) => {
      e.preventDefault();
      void send(lead);
    }}
  >
    <input
      class="grow"
      type="text"
      dir="auto"
      bind:value={said}
      placeholder={t("ask.placeholder")}
      aria-label={t("ask.title")}
      disabled={busy}
    />
    <button class="btn sm" class:vio={lead === "ask"} type="submit" disabled={busy}
      >{label(lead)}</button
    >
    <button
      class="btn t sm"
      style="--c:var(--{other === 'ask' ? 'violet' : 'cyan'})"
      type="button"
      disabled={busy}
      onclick={() => send(other)}>{label(other)}</button
    >
  </form>
  <div class="row">
    <span class="mono grow">{t("ask.hint")}</span>
    <!-- Apart from the two that need a line typed: this one reads the project by itself, for the
         moment of opening a project cold and not knowing where it stands. -->
    <button
      class="btn t sm"
      style="--c:var(--amber)"
      type="button"
      disabled={busy}
      onclick={() => send("assess")}>{t("ask.assess")}</button
    >
  </div>
</div>

<style>
  .askbar {
    border-radius: 12px;
    padding: 12px 14px;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
</style>
