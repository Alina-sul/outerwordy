<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { ago, initial } from "$lib/format";
  import { STAGES } from "$lib/types";
  import Sigil from "../shared/Sigil.svelte";

  const lang = $derived(field.config?.lang ?? "en");
  const rows = $derived(STAGES.flatMap((s) => field.byStage(s)));
</script>

<section class="list">
  <table>
    <thead>
      <tr
        ><th class="pixel">{t("list.project")}</th><th class="pixel">{t("list.stage")}</th><th
          class="pixel">{t("list.next")}</th
        ><th class="pixel">{t("list.who")}</th><th class="pixel">{t("list.touched")}</th></tr
      >
    </thead>
    <tbody>
      {#each rows as v (v.project.id)}
        <tr onclick={() => nav.openProject(v.project.id)}>
          <td class="n"
            ><Sigil
              cells={v.cells}
              progress={v.progress}
              color="var(--c-{v.project.domain})"
              px={2.5}
              live={v.live}
            /><span class="name" dir="auto">{v.project.title}</span></td
          >
          <td class="st">{t(`stage.${v.stage}` as Key)}</td>
          <td dir="auto"
            >{v.stage === "blocked"
              ? `${t("on")}: ${v.project.waitingOn}`
              : (v.project.next ?? "—")}</td
          >
          <td class="mono"
            >{[v.project.owner, ...v.project.collaborators].map(initial).join(" · ")}</td
          >
          <td class="mono"
            >{ago(v.lastSessionAt ?? v.project.workedAt ?? v.project.touched?.at, lang)}</td
          >
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<style>
  .list {
    padding: 14px 26px 30px;
    overflow: auto;
    height: 100%;
  }
  table {
    border-collapse: collapse;
    width: 100%;
    font-size: 12.5px;
  }
  th {
    text-align: start;
    padding: 9px 10px;
    border-bottom: 1px solid var(--line);
    color: var(--fg3);
  }
  td {
    padding: 10px;
    border-bottom: 1px solid var(--line);
    color: var(--fg2);
    vertical-align: middle;
  }
  tbody tr:hover {
    background: var(--surface);
  }
  td.n {
    color: var(--fg);
    font-size: 11.5px;
    display: flex;
    align-items: center;
    gap: 14px;
    padding-inline-start: 14px;
  }
  td.st {
    text-transform: uppercase;
    letter-spacing: 0.08em;
    font-size: 10.5px;
  }
</style>
