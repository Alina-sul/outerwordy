<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import MoveList from "../shared/MoveList.svelte";
  import NotebookCard from "./NotebookCard.svelte";
  import TogetherCard from "./TogetherCard.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
</script>

<div class="cols">
  <div class="panel stack"><MoveList {view} /></div>
  <aside class="stack">
    <NotebookCard {view} />
    <TogetherCard {view} />
  </aside>
</div>
