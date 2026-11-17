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

## Set up

```sh
cargo build --release -p ow && cp target/release/ow ~/.local/bin/   # or anywhere on PATH
ow init --data ~/outerwordy-data --user <github-login> --remote git@github.com:Alina-sul/outerwordy-data.git
cd apps/desktop && pnpm install && pnpm tauri dev
```

The data repo is shared: clone `outerwordy-data` to the same path on both machines, or point
`ow init --data` at your clone.
