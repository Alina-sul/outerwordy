<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { field } from "$lib/stores/field.svelte";
  import Avatar from "./Avatar.svelte";

  interface Props {
    view: ProjectView;
    /** Show the row even when the project is mine alone. */
    always?: boolean;
  }
  let { view, always = false }: Props = $props();
  const others = $derived(field.sharedWith(view));
</script>

{#if always || others.length}
  <span class="avs">
    <Avatar login={field.login} />
    {#each others as login (login)}
      <Avatar {login} live={view.liveOthers.includes(login)} />
    {/each}
  </span>
{/if}

<style>
  .avs {
    display: inline-flex;
    gap: 3px;
    vertical-align: middle;
  }
</style>
