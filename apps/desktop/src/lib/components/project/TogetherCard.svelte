<script lang="ts">
  import type { ProjectView } from "$lib/types";
  import { OTHER_COLOR } from "$lib/constants";
  import { ago, isolate } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { t } from "$lib/i18n/index.svelte";
  import Avatar from "../shared/Avatar.svelte";

  interface Props {
    view: ProjectView;
  }
  let { view }: Props = $props();
  const lang = $derived(field.config?.lang ?? "en");
  const others = $derived(field.sharedWith(view));

  /** What one collaborator is doing here: on a move now, here now, here earlier, or just sharing. */
  function line(login: string): string {
    const who = isolate(login);
    const seen = field.presence.find((x) => x.login === login && x.project === view.project.id);
    if (view.liveOthers.includes(login))
      return seen?.doing
        ? t("together.here", { who, m: isolate(seen.doing) })
        : t("here.now", { who });
    if (seen) return t("together.was", { who, t: ago(seen.at, lang) });
    return t("shared.with", { who });
  }
</script>

{#if others.length}
  <div class="panel tint stack tight" style="--c:var(--{OTHER_COLOR})">
    <div class="pixel lab flat">{t("together")}</div>
    {#each others as login (login)}
      <div class="row">
        <Avatar {login} live={view.liveOthers.includes(login)} />
        <span class="mono grow">{line(login)}</span>
      </div>
    {/each}
  </div>
{/if}
