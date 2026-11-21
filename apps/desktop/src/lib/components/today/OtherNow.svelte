<script lang="ts">
  import type { PersonDay } from "$lib/types";
  import { OTHER_COLOR } from "$lib/constants";
  import { isolate } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Avatar from "../shared/Avatar.svelte";

  interface Props {
    person: PersonDay;
  }
  let { person }: Props = $props();
  const who = $derived(isolate(person.login));
  const project = $derived(field.find(person.onProject));
</script>

<div class="panel tint stack tight" style="--c:var(--{OTHER_COLOR})">
  <div class="pixel lab flat">{t("other.now", { who })}</div>
  <div class="row">
    <Avatar login={person.login} live={!!project} />
    <span class="grow">
      {#if project}
        <b>{t("other.on", { p: isolate(project.project.title) })}</b>
        {#if person.doing}<br /><span class="mono" dir="auto">{person.doing}</span>{/if}
      {:else}
        <span class="mono">{t("other.idle")}</span>
      {/if}
    </span>
  </div>
  <button
    class="btn t sm"
    style="--c:var(--{OTHER_COLOR})"
    onclick={() => nav.viewDay(person.login)}>{t("other.see", { who })}</button
  >
</div>

<style>
  button {
    align-self: flex-start;
  }
</style>
