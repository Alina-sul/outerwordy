<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Sigil from "./Sigil.svelte";

  let index = $state(0);
  let nextDraft = $state("");
  // Items answered with "it can rest" are only hidden for this sitting.
  let dismissed = $state<string[]>([]);

  const items = $derived(field.review.filter((r) => !dismissed.includes(r.id)));
  const item = $derived(items[Math.min(index, Math.max(items.length - 1, 0))]);
  const view = $derived(item ? field.projects.find((p) => p.project.id === item.id) : undefined);

  const text = $derived.by(() => {
    if (!item || !view) return "";
    const title = view.project.title;
    if (item.kind === "stale-block")
      return t("review.staleBlock", { title, on: view.project.waitingOn ?? "", days: item.days });
    if (item.kind === "no-next") return t("review.noNext", { title });
    return t("review.slipped", { title, days: item.days });
  });

  async function answer(patch: Parameters<typeof field.patch>[1] | null) {
    if (!item) return;
    if (patch) await field.patch(item.id, patch);
    else dismissed = [...dismissed, item.id];
    nextDraft = "";
  }
  export function pick(n: number) {
    const buttons = document.querySelectorAll<HTMLButtonElement>(".acts button");
    buttons[n - 1]?.click();
  }
</script>

<section class="review">
  {#if !item || !view}
    <p class="mono">{t("review.empty")}</p>
  {:else}
    <div class="card" style="--ink: var(--c-{view.project.domain})">
      <Sigil
        cells={view.cells}
        progress={view.progress}
        color="var(--c-{view.project.domain})"
        px={7}
      />
      <span class="mono">{t("review.of", { i: index + 1, n: items.length })}</span>
      <p class="q" dir="auto">{text}</p>
      <div class="acts">
        {#if item.kind === "stale-block"}
          <button
            class="p"
            data-tip={t("review.stillWaiting.tip")}
            onclick={() => answer({ waitingSince: new Date().toISOString() })}
            >{t("review.stillWaiting")}<kbd>1</kbd></button
          >
          <button
            data-tip={t("review.unblock.tip")}
            onclick={() => answer({ waitingOn: null, stage: "now" })}
            >{t("review.unblock")}<kbd>2</kbd></button
          >
          <button data-tip={t("review.letGo.tip")} onclick={() => answer({ waitingOn: null })}
            >{t("review.letGo")}<kbd>3</kbd></button
          >
        {:else if item.kind === "slipped"}
          <button
            class="p"
            data-tip={t("review.stillOnIt.tip")}
            onclick={() => answer({ stage: "now" })}>{t("review.stillOnIt")}<kbd>1</kbd></button
          >
          <button data-tip={t("review.itsAnIdea.tip")} onclick={() => answer(null)}
            >{t("review.itsAnIdea")}<kbd>2</kbd></button
          >
          <button onclick={() => answer({ stage: "shelf" })}>{t("review.ship")}<kbd>3</kbd></button>
        {:else}
          <input
            id="review-next"
            placeholder={t("next.edit")}
            bind:value={nextDraft}
            onkeydown={(e) =>
              e.key === "Enter" && nextDraft.trim() && answer({ next: nextDraft.trim() })}
          />
          <button class="p" onclick={() => nextDraft.trim() && answer({ next: nextDraft.trim() })}
            >{t("review.setNext")}</button
          >
        {/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .review {
    display: grid;
    place-items: center;
    height: 100%;
    padding: 40px 26px;
  }
  .card {
    max-width: 480px;
    display: grid;
    gap: 18px;
    text-align: center;
    justify-items: center;
  }
  .q {
    font-size: 18px;
    font-weight: 300;
    line-height: 1.45;
    margin: 0;
  }
  .acts {
    display: flex;
    gap: 10px;
    flex-wrap: wrap;
    justify-content: center;
  }
  .acts button {
    font-size: 12px;
    padding: 7px 12px;
    border: 1px solid var(--line2);
    border-radius: 3px;
    text-transform: uppercase;
    letter-spacing: 0.08em;
    color: var(--fg2);
  }
  .acts button.p {
    border-color: var(--pink);
    color: var(--fg);
  }
  .acts kbd {
    margin-inline-start: 8px;
  }
  .acts input {
    min-width: 260px;
  }
</style>
