<script lang="ts">
  import { field } from "$lib/stores/field.svelte";
  import { t, type Key } from "$lib/i18n/index.svelte";
  import { DOMAINS, type Config, type Lang, type Terminal, type Theme } from "$lib/types";
  import Sigil from "./Sigil.svelte";
  import Avatar from "./Avatar.svelte";
  import { sigilPreview } from "$lib/species";

  const cfg = $derived(field.config);
  const save = (patch: Partial<Config>) => cfg && field.saveConfig({ ...cfg, ...patch });
  const langs: Lang[] = ["en", "he"];
  const themes: Theme[] = ["auto", "dark", "light"];
  const terminals: Terminal[] = ["terminal", "iterm", "ghostty"];
</script>

{#if cfg}
  <section class="settings">
    <div class="row">
      <span class="pixel">{t("settings.lang")}</span>
      <div class="seg">
        {#each langs as l (l)}<button class:on={cfg.lang === l} onclick={() => save({ lang: l })}
            >{l}</button
          >{/each}
      </div>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.theme")}</span>
      <div class="seg">
        {#each themes as th (th)}<button
            class:on={cfg.theme === th}
            onclick={() => save({ theme: th })}>{t(`settings.theme.${th}` as Key)}</button
          >{/each}
      </div>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.text")}</span>
      <div class="seg">
        {#each [["s", 1], ["m", 1.15], ["l", 1.3]] as [k, v] (k)}
          <button
            class:on={(cfg.textScale >= 1.3 ? "l" : cfg.textScale >= 1.15 ? "m" : "s") === k}
            onclick={() => save({ textScale: Number(v) })}>{t(`settings.text.${k}` as Key)}</button
          >
        {/each}
      </div>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.quiet")}</span>
      <div class="seg">
        {#each [["dim", 30], ["normal", 60], ["bright", 90]] as [k, v] (k)}
          <button
            class:on={(cfg.contrast >= 80 ? "bright" : cfg.contrast >= 50 ? "normal" : "dim") === k}
            onclick={() => save({ contrast: Number(v) })}>{t(`settings.quiet.${k}` as Key)}</button
          >
        {/each}
      </div>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.terminal")}</span>
      <div class="seg">
        {#each terminals as tm (tm)}<button
            class:on={cfg.terminal === tm}
            onclick={() => save({ terminal: tm })}>{tm}</button
          >{/each}
      </div>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.github")}</span>
      {#if field.me}
        <span class="id"><Avatar login={field.me.login} size={18} /> {field.me.login}</span>
      {:else}
        <span class="mono">{t("github.signedOut")} · <code>gh auth login</code></span>
      {/if}
    </div>
    <div class="row">
      <span class="pixel">{t("settings.user")}</span>
      <input
        id="user"
        value={cfg.user}
        onchange={(e) => save({ user: (e.currentTarget as HTMLInputElement).value.trim() })}
      />
    </div>
    <div class="row">
      <span class="pixel">{t("settings.data")}</span>
      <span class="mono">{cfg.dataDir}</span>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.remote")}</span>
      <span class="mono">{field.hasRemote ? "origin" : t("settings.remote.none")}</span>
      <button class="btn ghost" onclick={() => field.sync()}>{t("sync")}</button>
    </div>
    <div class="row">
      <span class="pixel">{t("settings.scan")}</span>
      <span class="mono">{cfg.scanRoots.join(", ")}</span>
    </div>
    {#if cfg.excludedPaths.length}
      <div class="row">
        <span class="pixel">{t("settings.excluded")}</span>
        <div class="excl">
          {#each cfg.excludedPaths as p (p)}
            <span class="mono"
              >{p}
              <button
                onclick={() => save({ excludedPaths: cfg.excludedPaths.filter((x) => x !== p) })}
                >×</button
              ></span
            >
          {/each}
        </div>
      </div>
    {/if}
    <div class="row species">
      <span class="pixel">{t("settings.species")}</span>
      <div class="list">
        {#each DOMAINS as d (d)}
          <figure>
            <Sigil cells={sigilPreview(d)} progress={1} color="var(--c-{d})" px={5} />
            <figcaption class="mono">{t(`domain.${d}` as Key)}</figcaption>
          </figure>
        {/each}
      </div>
    </div>
  </section>
{/if}

<style>
  .settings {
    padding: 26px 36px;
    display: grid;
    gap: 22px;
    align-content: start;
    max-width: 640px;
    overflow: auto;
    height: 100%;
  }
  .row {
    display: grid;
    grid-template-columns: 110px 1fr auto;
    gap: 16px;
    align-items: center;
    color: var(--fg3);
  }
  .seg {
    display: flex;
    gap: 14px;
  }
  .seg button {
    text-transform: uppercase;
    letter-spacing: 0.1em;
    font-size: 11.5px;
    color: var(--fg3);
  }
  .seg button.on {
    color: var(--fg);
    border-bottom: 1px solid var(--pink);
  }
  input {
    max-width: 240px;
  }
  .species .list {
    display: flex;
    gap: 24px;
    flex-wrap: wrap;
    padding-top: 10px;
  }
  .id {
    display: inline-flex;
    gap: 8px;
    align-items: center;
    color: var(--fg);
  }
  .excl {
    display: grid;
    gap: 4px;
  }
  figure {
    margin: 0;
    display: grid;
    gap: 10px;
    justify-items: center;
  }
</style>
