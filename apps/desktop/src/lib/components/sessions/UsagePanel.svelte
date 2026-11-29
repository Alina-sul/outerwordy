<script lang="ts">
  import { resetLabel } from "$lib/format";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { field } from "$lib/stores/field.svelte";
  import { terms } from "$lib/stores/terms.svelte";
  import { usage } from "$lib/stores/usage.svelte";
  import { CONTEXT_FULL, HEAVY_MAX, type AuthAction } from "$lib/terminal/constants";
  import type { UsageWindow } from "$lib/terminal/types";

  const account = $derived(usage.view.account);
  const limits = $derived(usage.view.limits);
  const plan = $derived(account?.plan?.replaceAll("_", " "));

  const meters = $derived<{ label: Key; window: UsageWindow | null }[]>([
    { label: "usage.session", window: limits?.fiveHour ?? null },
    { label: "usage.week", window: limits?.sevenDay ?? null },
  ]);

  // Signed in: switch to someone else, or just sign out. Signed out: sign in.
  const actions = $derived<AuthAction[]>(account ? ["switch", "signOut"] : ["signIn"]);

  /** Green with room to spare, amber when it runs low, coral near the end. */
  function color(left: number): string {
    if (left < 15) return "coral";
    return left < 40 ? "amber" : "green";
  }

  const heavy = $derived(
    terms.list
      .filter((term) => term.alive && (term.state?.contextTokens ?? 0) > 0)
      .sort((a, b) => (b.state?.contextTokens ?? 0) - (a.state?.contextTokens ?? 0))
      .slice(0, HEAVY_MAX),
  );
</script>

<div class="usage">
  <div class="who">
    <span class="dot" class:off={!account}></span>
    <span class="email" dir="auto"
      >{account?.email ? t("usage.signedIn", { email: account.email }) : t("usage.signedOut")}</span
    >
    {#if plan}<span class="pill plan">{plan}</span>{/if}
  </div>
  <div class="auth">
    {#each actions as action (action)}
      <button
        class="btn quiet sm"
        title={t(`usage.auth.${action}.title`)}
        onclick={() => usage.auth(action)}>{t(`usage.auth.${action}`)}</button
      >
    {/each}
  </div>
  {#each meters as meter (meter.label)}
    {@const left = meter.window ? Math.max(0, 100 - meter.window.usedPercentage) : null}
    <div class="meter">
      <span class="lab">{t(meter.label)}</span>
      {#if meter.window && left !== null}
        <span class="val" style="--c:var(--{color(left)})"
          >{t("usage.left", { n: Math.round(left) })}</span
        >
        <span class="bar"><span style="inline-size:{left}%;--c:var(--{color(left)})"></span></span>
        <span class="sub">{t("usage.resets", { when: resetLabel(meter.window.resetsAt) })}</span>
      {:else}
        <span class="sub wide">{t("usage.waiting")}</span>
      {/if}
    </div>
  {/each}
  <div class="meter">
    <span class="lab">{t("usage.fable")}</span>
    <span class="sub wide">{t("usage.noFable")}</span>
  </div>
  <details>
    <summary>{t("usage.heavy")}</summary>
    <p class="sub">{t("usage.heavy.sub")}</p>
    {#each heavy as term (term.id)}
      {@const tokens = term.state?.contextTokens ?? 0}
      <button class="heavy" onclick={() => terms.focus(term.id)}>
        <span class="name" dir="auto"
          >{term.goal ?? field.find(term.project)?.project.title ?? t("sessions.noGoal")}</span
        >
        <bdi class="mono" dir="ltr">{Math.round(tokens / 1000)}k</bdi>
        <span class="bar"
          ><span style="inline-size:{Math.min(100, (tokens / CONTEXT_FULL) * 100)}%;--c:var(--cyan)"
          ></span></span
        >
      </button>
    {:else}
      <p class="sub">{t("usage.heavy.none")}</p>
    {/each}
  </details>
</div>

<style>
  .usage {
    border-radius: 12px;
    padding: 9px 10px;
    display: grid;
    gap: 7px;
    background: var(--surface);
    box-shadow: 0 0 0 1px var(--line);
    font-size: 12px;
  }
  .who {
    display: flex;
    align-items: center;
    gap: 7px;
    min-inline-size: 0;
  }
  .dot {
    flex: none;
    inline-size: 8px;
    block-size: 8px;
    border-radius: 50%;
    background: var(--green);
  }
  .dot.off {
    background: var(--coral);
  }
  .email {
    flex: 1;
    min-inline-size: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-weight: 600;
  }
  .auth {
    display: flex;
    gap: 4px;
    margin-block-start: -4px;
    margin-inline-start: 9px;
  }
  .plan {
    flex: none;
    text-transform: capitalize;
  }
  .meter {
    display: grid;
    grid-template-columns: auto 1fr;
    align-items: baseline;
    gap: 2px 8px;
  }
  .lab {
    color: var(--fg2);
  }
  .val {
    justify-self: end;
    font-weight: 600;
    color: var(--c);
  }
  .bar {
    grid-column: 1 / -1;
    block-size: 5px;
    border-radius: 3px;
    background: var(--dim);
    overflow: hidden;
  }
  .bar > span {
    display: block;
    block-size: 100%;
    background: var(--c);
  }
  .sub {
    grid-column: 1 / -1;
    font-size: 11px;
    color: var(--fg3);
  }
  .sub.wide {
    grid-column: auto;
    justify-self: end;
    text-align: end;
  }
  summary {
    cursor: default;
    color: var(--fg2);
  }
  details {
    display: grid;
    gap: 6px;
  }
  details p {
    margin-block: 4px;
  }
  .heavy {
    display: grid;
    grid-template-columns: 1fr auto;
    gap: 3px 8px;
    inline-size: 100%;
    padding: 5px 6px;
    margin-block-start: 4px;
    border-radius: 7px;
  }
  .heavy:hover {
    background: var(--dim);
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
