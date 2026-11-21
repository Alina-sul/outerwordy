<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { t } from "$lib/i18n/index.svelte";
  import Drawer from "../shared/Drawer.svelte";
  import Description from "./Description.svelte";
  import Details from "./Details.svelte";
  import DropProject from "./DropProject.svelte";
  import LogLines from "./LogLines.svelte";
  import PlanStatus from "./PlanStatus.svelte";
  import RawEditor from "./RawEditor.svelte";
  import RepoFacts from "./RepoFacts.svelte";
  import Resources from "./Resources.svelte";
  import SessionList from "./SessionList.svelte";
  import StageControl from "./StageControl.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const p = $derived(view.project);
  let planOpen = $state(true);
</script>

<div class="details" style="--ink: var(--c-{p.domain})">
  <div class="panel stack lead">
    <StageControl {view} />
    <Description {view} />
    <Resources project={p} />
  </div>
  <div class="panel drawers">
    <Drawer
      label={t("plan")}
      count={view.plan ? `${view.plan.done} / ${view.plan.total}` : ""}
      bind:open={planOpen}
    >
      <PlanStatus {view} />
    </Drawer>
    <Drawer label={t("repo")} count={view.repo ? `${view.repo.commits}` : ""}>
      <RepoFacts {view} />
    </Drawer>
    <Drawer label={t("sessions")} count={view.sessions.length}>
      <SessionList {view} />
    </Drawer>
    <Drawer label={t("log")} count={p.decisions.length}>
      <LogLines project={p} />
    </Drawer>
    <Drawer label={t("details")}>
      <Details project={p} />
    </Drawer>
    <Drawer label={t("json")}>
      <RawEditor project={p} />
    </Drawer>
    <DropProject project={p} />
  </div>
</div>

<style>
  .details {
    display: grid;
    grid-template-columns: minmax(0, 1.1fr) minmax(0, 1fr);
    gap: 16px;
    align-items: start;
  }
  .lead {
    gap: 20px;
  }
  .drawers {
    display: grid;
    align-content: start;
  }
  @media (max-width: 920px) {
    .details {
      grid-template-columns: minmax(0, 1fr);
    }
  }
</style>
