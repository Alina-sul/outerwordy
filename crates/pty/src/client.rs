//! The window side: start a host, attach to it, type into it.

use std::io;
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::frame::{self, ATTACH, EXIT, HANGUP, INPUT, OUTPUT, RESIZE};
use crate::host::Spec;

/// How long to wait for a freshly started host to open its socket.
const START_TIMEOUT: Duration = Duration::from_secs(5);
const START_POLL: Duration = Duration::from_millis(40);

/// Whether a host is serving this socket right now.
pub fn alive(sock: &Path) -> bool {
    UnixStream::connect(sock).is_ok()
}

/// Starts a detached host through the `ow` binary and waits until it accepts connections.
/// `ow` is passed in because the app and the CLI find it in different places.
pub fn spawn_host(ow: &Path, spec: &Spec) -> io::Result<()> {
    let status = Command::new(ow)
        .arg("pty-host")
        .arg(&spec.sock)
        .arg(&spec.cwd)
        .arg(spec.cols.to_string())
        .arg(spec.rows.to_string())
        .arg("--")
        .args(&spec.argv)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()?;
    if !status.success() {
        return Err(io::Error::other("the terminal host did not start"));
    }
    // The launcher has exited (the host detached); its socket appears a moment later.
    let started = Instant::now();
    while !alive(&spec.sock) {
        if started.elapsed() > START_TIMEOUT {
            return Err(io::Error::new(io::ErrorKind::TimedOut, "the terminal host did not open its socket"));
        }
        std::thread::sleep(START_POLL);
    }
    Ok(())
}

/// What a host sends to an attached window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Output(Vec<u8>),
    Exit(i32),
}

/// An attached connection. Clone it with `try_clone` to read on one thread and write on another.
pub struct Conn {
    stream: UnixStream,
}

impl Conn {
    /// Connects and asks for output, starting with the recent scrollback.
    pub fn attach(sock: &Path) -> io::Result<Conn> {
        let mut stream = UnixStream::connect(sock)?;
        frame::write_frame(&mut stream, ATTACH, &[])?;
        Ok(Conn { stream })
    }

    pub fn try_clone(&self) -> io::Result<Conn> {
        Ok(Conn { stream: self.stream.try_clone()? })
    }

    /// Makes `read` give up after `limit` instead of waiting forever. `None` waits forever.
    pub fn set_read_timeout(&self, limit: Option<Duration>) -> io::Result<()> {
        self.stream.set_read_timeout(limit)
    }

    /// Blocks for the next event; `None` when the host is gone or a read timeout passed.
    pub fn read(&mut self) -> Option<Event> {
        loop {
            let (kind, payload) = frame::read_frame(&mut self.stream).ok()??;
            match kind {
                OUTPUT => return Some(Event::Output(payload)),
                EXIT => return Some(Event::Exit(payload.try_into().map(i32::from_be_bytes).unwrap_or(-1))),
                _ => {}
            }
        }
    }

    pub fn input(&mut self, bytes: &[u8]) -> io::Result<()> {
        frame::write_frame(&mut self.stream, INPUT, bytes)
    }

    pub fn resize(&mut self, cols: u16, rows: u16) -> io::Result<()> {
        frame::write_frame(&mut self.stream, RESIZE, &frame::size_payload(cols, rows))
    }

    /// Ends the program in the terminal.
    pub fn hangup(&mut self) -> io::Result<()> {
        frame::write_frame(&mut self.stream, HANGUP, &[])
    }

    /// Stops reading and writing, which also unblocks a thread sitting in `read`.
    pub fn close(&self) {
        let _ = self.stream.shutdown(std::net::Shutdown::Both);
    }
}

/// Types into a session without attaching: how a button sends a command to a terminal that
/// may not be on screen.
pub fn send_input(sock: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut stream = UnixStream::connect(sock)?;
    frame::write_frame(&mut stream, INPUT, bytes)
}
