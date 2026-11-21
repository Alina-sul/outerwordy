<script lang="ts">
  import { LEVEL_CELLS, XP_PER_LEVEL } from "$lib/constants";
  import { isolate } from "$lib/format";
  import { field } from "$lib/stores/field.svelte";
  import { nav } from "$lib/stores/nav.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import type { Term } from "$lib/terminal/types";
  import { t } from "$lib/i18n/index.svelte";
  import Avatar from "../shared/Avatar.svelte";
  import Cells from "../shared/Cells.svelte";

  const me = $derived(field.today?.me);
  const others = $derived(field.today?.others ?? []);
  const filtered = (login: string) => field.who !== "all" && field.who !== login;
  const waiting = $derived(terms.needing[0]);

  function answer(term: Term) {
    terms.select(term.project, term.id);
    nav.openProject(term.project, "session");
  }
</script>

<header class="top" data-tauri-drag-region>
  <span class="wm" dir="ltr">OUTERWORDY</span>
  {#if me && others.length}
    <span class="seg" role="group" aria-label={t("top.viewer")}>
      <button class:on={!nav.viewer} aria-pressed={!nav.viewer} onclick={() => nav.viewDay(null)}>
        <Avatar login={me.login} size={16} />{t("top.me")}
      </button>
      {#each others as other (other.login)}
        <button
          class:on={nav.viewer === other.login}
          aria-pressed={nav.viewer === other.login}
          onclick={() => nav.viewDay(other.login)}
        >
          <Avatar login={other.login} size={16} live={!!other.onProject} /><bdi dir="ltr"
            >{other.login}</bdi
          >
        </button>
      {/each}
    </span>
  {/if}
  <span class="grow"></span>
  {#if waiting}
    <!-- Reachable from anywhere: the session that has waited longest for an answer. -->
    <button class="pill" style="--c:var(--amber)" onclick={() => answer(waiting)}
      >{t("top.needs", { n: terms.needing.length })}</button
    >
  {/if}
  {#if me}
    <span class="pill" style="--c:var(--coral)">{t("top.streak", { n: me.standing.streak })}</span>
    <span class="lvl">
      <span class="mono">{t("top.level", { n: me.standing.level })}</span>
      <Cells
        done={Math.round((me.standing.intoLevel / XP_PER_LEVEL) * LEVEL_CELLS)}
        total={LEVEL_CELLS}
        color="pink"
      />
    </span>
  {/if}
  {#if field.update}
    <button class="update" disabled={field.updating} onclick={() => field.installUpdate()}>
      {field.updating ? t("update.busy") : t("update.get", { v: field.update.version })}
    </button>
  {/if}
  {#if field.warnings.length}
    <button class="mono quiet" onclick={() => field.say(field.warnings.join(" · "))}
      >{t("warnings", { n: field.warnings.length })}</button
    >
  {/if}
  <button class="mono quiet" onclick={() => (nav.overlay = "paste")}
    >{t("paste")} <kbd>⌘V</kbd></button
  >
  <button class="mono quiet" onclick={() => (nav.overlay = "jump")}
    >{t("jump")} <kbd>⌘K</kbd></button
  >
  <span class="people">
    {#each field.people as who (who.login)}
      <button
        class="person"
        aria-pressed={field.who === who.login}
        aria-label={t("top.people", { who: isolate(who.login) })}
        onclick={() => (field.who = field.who === who.login ? "all" : who.login)}
      >
        <Avatar login={who.login} size={18} dim={filtered(who.login)} />
      </button>
    {/each}
    {#if !field.me}<span class="mono">{t("github.signedOut")}</span>{/if}
  </span>
</header>

<style>
  .top {
    display: flex;
    align-items: center;
    gap: 12px;
    /* The start side leaves room for the window's traffic lights. */
    padding-inline: 84px 18px;
    border-bottom: 1px solid var(--line);
    min-width: 0;
  }
  .wm {
    font-family: "Silkscreen", ui-monospace, monospace;
    font-size: 10.5px;
    letter-spacing: 0.2em;
    color: var(--fg2);
  }
  .lvl {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .quiet {
    white-space: nowrap;
  }
  .quiet:hover {
    color: var(--fg);
  }
  .update {
    color: var(--on-accent);
    background: var(--green);
    padding: 3px 10px;
    border-radius: 999px;
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
  }
  .update:hover {
    filter: brightness(1.1);
  }
  .people {
    display: inline-flex;
    gap: 6px;
    align-items: center;
  }
  .person {
    display: inline-grid;
    border-radius: 5px;
  }
</style>
