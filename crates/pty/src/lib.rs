//! Terminal sessions that outlive the window.
//!
//! Each session is a small detached **host** process (`ow pty-host …`) that owns one
//! pseudo-terminal and the program running in it (Claude Code, or a shell). The app talks to the
//! host over a unix socket, so closing the window, updating the app or a crash leaves the
//! program running; reopening attaches again and gets the recent output replayed.
//! The pattern is crdash's; the code is written for this app.

pub mod client;
pub mod frame;
pub mod host;

pub use client::{alive, send_input, spawn_host, Conn, Event};
pub use host::Spec;
