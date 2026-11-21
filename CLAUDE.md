# Outerwordy

The map screen for everything Alina and Dor build. A Mac app (Tauri 2, Rust core, Svelte 5)
plus the `ow` CLI, sharing one core crate. The data is a separate private git repo
(`outerwordy-data`, default `~/outerwordy-data`): one folder per project with `project.json`.

## Commands

| What | Command |
| --- | --- |
| Core tests | `cargo test -q -p ow-core` |
| CLI | `cargo run -q -p ow -- <args>` or `target/debug/ow` (`list`, `show`, `paste`, `touch`, `wait`, `ship`, `discover`, `add`, `refresh`) |
| Front-end types + lint | `cd apps/desktop && pnpm check` |
| Format | `cd apps/desktop && pnpm format` |
| Run the app | `cd apps/desktop && pnpm tauri dev` |
| Build the .app and .dmg | `cd apps/desktop && pnpm tauri build` |
| Publish a release | `scripts/release.sh <version> "notes"` from a clean commit that is already on main |

## Releases and updates

`scripts/release.sh` builds the `.app`, puts the `ow` CLI inside it, uploads
`Outerwordy-macos-arm64.tar.gz` to a GitHub Release and tags `v<version>`. Installed copies check
the latest release through `gh` (`crates/core/src/update.rs`) and show a green update button;
clicking it swaps the bundle in place and reopens. `scripts/install-outerwordy.sh` is the one file
to send someone: it accepts the repo invitations, installs the newest release, links `ow`, clones
the data repo and runs `ow init`. Builds are ad-hoc signed, Apple Silicon only.

No CI and no pull requests in this repo: commit to main and push (Alina's call, 2026-11-21).

## Structure

```
crates/core      ow-core: model, derived stage, sigil (creature) generator, patch merge, git store,
                 Claude session scanner, terminal launcher, config
crates/cli       ow: thin argument parsing over the core
apps/desktop     Svelte front end (src/) + Tauri shell (src-tauri/, commands over the core)
docs/            PLAN.md (next version), DECISIONS.md, CONTRACT.md, FIRST-RUN.md (the ChatGPT
                 import prompt, Assess, working outside the day's run), the design page exports
```

## Conventions

- **Stage is derived, never stored.** `shelvedAt` → shelf, `waitingOn` → blocked, pinned or work in
  the last 7 days (`workedAt`, or a Claude session for `localPath`) → now, else ideas. Changing
  this lives in `crates/core/src/stage.rs` only.
- **Stage inputs come from the machine.** Claude sessions (`sessions.rs`), the local repo
  (`repo.rs`: commits, README, PLAN.md) and GitHub through `gh` (`github.rs`, cached in
  `cache.rs`). ChatGPT input is optional.
- **One write path.** Every change, from a ChatGPT paste to a pin toggle in the window, is an
  `outerwordy/v1` envelope merged by `crates/core/src/patch.rs`. Do not write project files
  any other way.
- **The sigil is a contract.** `sigil.rs`, `apps/desktop/src/lib/species.ts` and the design page
  share one algorithm; a test pins the Partgeist creature. Change all three together or none.
- **Every UI string goes through `t("key")`** with `en.ts` and `he.ts` holding identical keys
  (TypeScript enforces it). Logical CSS only (`inset-inline-start`, `margin-inline`), so Hebrew
  mirrors. User content renders with `dir="auto"`.
- **No `any`.** Front-end types in `src/lib/types.ts` mirror the Rust structs by hand.
- Tests live beside the Rust modules (`#[cfg(test)]`). Keep them.

## Contract for assistants

`outerwordy/v1`, documented in `docs/CONTRACT.md`. Give ChatGPT the instruction block there.
