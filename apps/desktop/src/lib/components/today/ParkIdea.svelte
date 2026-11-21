<script lang="ts">
  import { isolate } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";

  interface Props {
    /** The project offered first: the one being worked on. */
    prefer?: string;
  }
  let { prefer }: Props = $props();

  const projects = $derived(field.projects.filter((p) => p.stage !== "shelf"));
  let idea = $state("");
  /** The project picked by hand; until then the preferred one, else the first. */
  let picked = $state<string | null>(null);
  const target = $derived(field.find(picked) ?? field.find(prefer) ?? projects[0]);

  async function park() {
    const text = idea.trim();
    if (!text) {
      field.say(t("park.empty"));
      return;
    }
    if (!target) return;
    if (await field.addNote(target.project.id, "idea", text)) {
      idea = "";
      field.say(t("park.done", { p: isolate(target.project.title) }));
    }
  }
</script>

<form
  class="panel tint stack tight"
  style="--c:var(--pink)"
  onsubmit={(e) => (e.preventDefault(), park())}
>
  <div class="pixel lab flat">{t("park")}</div>
  <input
    type="text"
    dir="auto"
    placeholder={t("park.placeholder")}
    aria-label={t("park.idea")}
    bind:value={idea}
  />
  <div class="row">
    <select
      class="grow"
      aria-label={t("park.project")}
      value={target?.project.id}
      onchange={(e) => (picked = e.currentTarget.value)}
    >
      {#each projects as p (p.project.id)}
        <option value={p.project.id}>{p.project.title}</option>
      {/each}
    </select>
    <button class="btn pinkb sm" type="submit">{t("park.go")}</button>
  </div>
</form>
