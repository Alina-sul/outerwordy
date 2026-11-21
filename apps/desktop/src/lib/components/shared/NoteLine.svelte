<script lang="ts">
  import type { Snippet } from "svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";
  import type { Note } from "$lib/types";
  import { NOTE_COLOR } from "$lib/constants";
  import { ago } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import Avatar from "./Avatar.svelte";

  interface Props {
    note: Note;
    /** Who saved it and when; left out where space is tight. */
    meta?: boolean;
    actions?: Snippet;
  }
  let { note, meta = false, actions }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");
</script>

<div class="note">
  <span class="pill" style="--c:var(--{NOTE_COLOR[note.kind]})"
    >{t(`note.kind.${note.kind}` as Key)}</span
  >
  {#if note.url}
    <button class="tt link" dir="auto" onclick={() => openUrl(note.url ?? "")}>{note.title}</button>
  {:else}
    <span class="tt" dir="auto">{note.title}</span>
  {/if}
  {#if meta}
    <Avatar login={note.by} />
    <span class="mono">{ago(note.at, lang)}</span>
  {/if}
  {@render actions?.()}
</div>
