# ow-pty

Terminal sessions that outlive the window.

- `host.rs`: the detached process that owns one pseudo-terminal and the program in it. Started
  as `ow pty-host <socket> <cwd> <cols> <rows> -- <program> [args…]`. Keeps the last 2 MB of
  output, serves any number of attached windows, removes its socket when the program ends.
- `client.rs`: what the app uses. `spawn_host` starts a host and waits for its socket, `Conn`
  attaches (replay first, then live output and the exit code), `send_input` types into a session
  without attaching.
- `frame.rs`: the wire format, one kind byte, a four-byte length, the payload.

Unix only. The end-to-end test lives in `crates/cli/tests/pty_host.rs` because it needs the real
`ow` binary.
