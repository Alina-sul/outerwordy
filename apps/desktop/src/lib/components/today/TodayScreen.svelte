<script lang="ts">
  import { day } from "$lib/stores/day.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import FirstRunCard from "../firstrun/FirstRunCard.svelte";
  import OtherDay from "./OtherDay.svelte";
  import Planning from "./Planning.svelte";
  import Run from "./Run.svelte";

  const viewed = $derived(field.today?.others.find((o) => o.login === nav.viewer));
</script>

<section class="screen">
  <!-- Above the day until it is closed: a day cannot be planned well before the projects are in. -->
  {#if field.config && !field.config.firstRunDone && !viewed}<FirstRunCard />{/if}
  {#if viewed}
    <OtherDay person={viewed} />
  {:else if day.planning}
    <Planning />
  {:else}
    <Run />
  {/if}
</section>
