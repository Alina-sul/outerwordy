<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import AskBar from "../ask/AskBar.svelte";
  import MoveList from "../shared/MoveList.svelte";
  import NotebookCard from "./NotebookCard.svelte";
  import TogetherCard from "./TogetherCard.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
</script>

<div class="cols">
  <div class="stack">
    <div class="panel stack"><MoveList {view} /></div>
    <!-- Under the moves, because an idea shows up while looking at the list. -->
    <AskBar {view} lead="moves" />
  </div>
  <aside class="stack">
    <NotebookCard {view} />
    <TogetherCard {view} />
  </aside>
</div>
