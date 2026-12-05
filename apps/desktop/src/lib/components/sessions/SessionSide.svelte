<script lang="ts">
  import { onMount } from "svelte";
  import { t } from "$lib/i18n/index.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import * as api from "$lib/terminal/api";
  import { ACTIVITY_LABEL } from "$lib/terminal/describe";
  import type { Term, Unsaved } from "$lib/terminal/types";
  import { nextStep, parseNotes, standing, type NextStep } from "./sessionSide";

  interface Props {
    /** The selected session. Key the component on its id. */
    term: Term;
    /** Brings the terminal forward with the cursor in it. */
    onterminal: () => void;
  }
  let { term, onterminal }: Props = $props();

  /** Claude rewrites the notes as it works; git changes under it too. Read both this often. */
  const REFRESH_MS = 5000;
  const STEPS_SHOWN = 6;

  let notesText = $state("");
  let unsaved = $state<Unsaved | null>(null);

  const notes = $derived(parseNotes(notesText));
  const activity = $derived(terms.activity(term));
  const step = $derived(nextStep(term, notes, unsaved));
  const steps = $derived(standing(notes.steps, STEPS_SHOWN));
  const summary = $derived(notes.handover.length ? notes.handover : notes.goal ? [notes.goal] : []);

  async function load() {
    // An agent from Claude's list has no notes; its folder may still be a repo.
    const [text, git] = await Promise.all([
      term.kind === "claude" ? api.notesRead(term.id) : Promise.resolve(""),
      api.termUnsaved(term.id).catch(() => null),
    ]);
    notesText = text;
    unsaved = git;
  }

  onMount(() => {
    const timer = setInterval(() => void load(), REFRESH_MS);
    return () => clearInterval(timer);
  });
  // A turn that ends is when the notes and the repo have most likely changed.
  $effect(() => {
    void activity;
    void load();
  });

  const label = (s: NextStep) =>
    "text" in s.label ? s.label.text : t(s.label.key, { n: s.label.n ?? 0 });
  const why = (s: NextStep) => ("text" in s.why ? s.why.text : t(s.why.key));

  function go(s: NextStep) {
    if (s.action.kind === "moves") return nav.go("today");
    if (s.action.kind === "say") void terms.say(term.id, s.action.prompt);
    onterminal();
  }
</script>

<aside class="side" aria-label={t("side.label")}>
  <section class="next" aria-label={t("side.next")}>
    <p class="lbl pink pixel">{t("side.next")} · {t(step.source)}</p>
    <button
      class="go"
      class:calm={step.calm}
      disabled={activity === "running" && step.action.kind === "say"}
      onclick={() => go(step)}><bdi>{label(step)}</bdi></button
    >
    <p class="why" dir="auto">{why(step)}</p>
  </section>

  <section class="sum">
    <p class="lbl pixel">{t("side.on")}</p>
    {#each summary as line, i (i)}
      <p class="on" dir="auto">{line}</p>
    {/each}
    <p class="lbl pixel">{t("side.stands")}</p>
    {#if steps.length}
      <ul>
        {#each steps as s, i (i)}
          <li class:done={s.done}>
            <span aria-hidden="true">{s.done ? "✓" : "○"}</span><bdi>{s.text}</bdi>
          </li>
        {/each}
      </ul>
    {:else}
      <p class="why">{t("side.noSteps")}</p>
    {/if}
  </section>

  <p class="foot">{t(ACTIVITY_LABEL[activity])} · {t("side.foot")}</p>
</aside>

<style>
  .side {
    border-inline-start: 1px solid var(--line);
    background: var(--surface);
    padding: 18px 16px;
    display: flex;
    flex-direction: column;
    gap: 20px;
    overflow: auto;
    min-block-size: 0;
  }
  .lbl {
    margin: 0;
    font-size: 10px;
    letter-spacing: 0.08em;
    color: var(--fg3);
    text-transform: uppercase;
  }
  .lbl.pink {
    color: var(--pink);
  }
  .next,
  .sum {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .sum {
    border-block-start: 1px solid var(--line);
    padding-block-start: 18px;
  }
  /* The one button in the app that glows: something here is waiting on the person. */
  .go {
    min-block-size: 50px;
    padding: 8px 14px;
    border-radius: 10px;
    border: 1px solid var(--pink);
    background: var(--pink);
    color: var(--on-accent);
    font: inherit;
    font-size: 15px;
    font-weight: 600;
    text-align: center;
    cursor: pointer;
    animation: glow 2.4s ease-in-out infinite;
  }
  .go:hover {
    filter: brightness(1.1);
  }
  .go:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .go.calm {
    background: transparent;
    color: var(--fg2);
    border-color: var(--line2);
    animation: none;
  }
  @keyframes glow {
    0%,
    100% {
      box-shadow:
        0 0 14px color-mix(in srgb, var(--pink) 45%, transparent),
        0 0 0 1px color-mix(in srgb, var(--pink) 90%, transparent);
    }
    50% {
      box-shadow:
        0 0 30px color-mix(in srgb, var(--pink) 75%, transparent),
        0 0 0 1px color-mix(in srgb, var(--pink) 60%, white);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .go {
      animation: none;
      box-shadow: 0 0 18px color-mix(in srgb, var(--pink) 60%, transparent);
    }
  }
  .why,
  .foot {
    margin: 0;
    font-size: 13px;
    line-height: 1.5;
    color: var(--fg2);
  }
  .on {
    margin: 0;
    font-size: 14px;
    line-height: 1.55;
    color: var(--fg);
  }
  ul {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 8px;
    font-size: 13px;
    line-height: 1.45;
    color: var(--fg);
  }
  li {
    display: flex;
    gap: 9px;
  }
  li span {
    color: var(--amber);
  }
  li.done {
    color: var(--fg2);
  }
  li.done span {
    color: var(--green);
  }
  .foot {
    margin-block-start: auto;
    font-size: 12px;
    color: var(--fg3);
  }
</style>
