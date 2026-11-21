# Outerwordy

A quiet field of small creatures. Each one is a project. You stand in front of one at a time,
see the next move, and step into the terminal.

- **Now · Blocked · Ideas · Shelf**, one screen each. Now and Ideas sort themselves from your
  Claude sessions and touches; you only ever set "waiting on" and "shipped".
- **Creatures** grow from the project id, species by domain, revealed one block per closed issue.
- **Paste** an `outerwordy/v1` block from ChatGPT or Claude, see the diff, apply. See
  `docs/CONTRACT.md`.
- **Continue in terminal** reopens the latest Claude Code session for the project.
- English and Hebrew, dark and light.

## Install

On an Apple Silicon Mac with the GitHub CLI logged in (`brew install gh && gh auth login`):

```sh
bash ~/Downloads/install-outerwordy.sh
```

`install-outerwordy.sh` is attached to every release and lives in `scripts/`. It accepts the
invitations to the two private repos, installs the newest release into Applications, links the
`ow` command, clones the shared data to `~/outerwordy-data` and opens the app. After that the
app updates itself: a green button appears at the top of the window when a new version is out.

Sessions inside the app need [Claude Code](https://claude.com/claude-code) installed and logged in.

## Work on it

```sh
cargo build -p ow                                  # the helper the app starts terminals with
cd apps/desktop && pnpm install && pnpm tauri dev  # the app, against your real data
cd apps/desktop && pnpm dev                        # the interface alone in a browser, on sample data
```

`scripts/release.sh <version> "notes"` publishes a release from a clean commit that is on main.
The plan and what is left are in `docs/PLAN.md`.
