//! The host side: owns the pseudo-terminal and the program in it, and serves windows that attach.

use std::collections::VecDeque;
use std::fs::File;
use std::io::{self, Read, Write};
use std::os::fd::FromRawFd;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::net::{UnixListener, UnixStream};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::frame::{self, ATTACH, EXIT, HANGUP, INPUT, OUTPUT, RESIZE};

/// How much recent output a window gets replayed when it attaches.
const SCROLLBACK: usize = 2 * 1024 * 1024;
/// After the program ends the host stays this long so an open window can read the exit.
const LINGER: Duration = Duration::from_secs(2);
const MIN_COLS: u16 = 10;
const MIN_ROWS: u16 = 2;

/// Everything needed to start one terminal session.
#[derive(Debug, Clone)]
pub struct Spec {
    pub sock: PathBuf,
    pub cwd: PathBuf,
    pub cols: u16,
    pub rows: u16,
    /// The program and its arguments.
    pub argv: Vec<String>,
}

#[derive(Default)]
struct Shared {
    scrollback: VecDeque<u8>,
    clients: Vec<UnixStream>,
    exit: Option<i32>,
}

impl Shared {
    fn remember(&mut self, bytes: &[u8]) {
        self.scrollback.extend(bytes);
        let over = self.scrollback.len().saturating_sub(SCROLLBACK);
        self.scrollback.drain(..over);
    }

    /// Sends a frame to every attached window, forgetting the ones that went away.
    fn broadcast(&mut self, kind: u8, payload: &[u8]) {
        self.clients.retain_mut(|c| frame::write_frame(c, kind, payload).is_ok());
    }
}

fn winsize(cols: u16, rows: u16) -> libc::winsize {
    libc::winsize { ws_row: rows.max(MIN_ROWS), ws_col: cols.max(MIN_COLS), ws_xpixel: 0, ws_ypixel: 0 }
}

fn set_size(fd: i32, cols: u16, rows: u16) {
    let ws = winsize(cols, rows);
    // SAFETY: `fd` is the pty master this process opened and still owns; `ws` outlives the call.
    unsafe { libc::ioctl(fd, libc::TIOCSWINSZ, &ws) };
}

/// A second handle on the same pty end, so reader, writer and child each own one.
fn dup_file(fd: i32) -> io::Result<File> {
    // SAFETY: `dup` returns a new descriptor or -1; a valid one is owned by the `File` from here on.
    let copy = unsafe { libc::dup(fd) };
    if copy < 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_fd(copy) })
}

/// Leaves the launching process behind: the caller's `wait` returns at once and this process
/// carries on under launchd, in its own session, untouched when the app quits.
fn detach() -> io::Result<()> {
    // SAFETY: called before any thread is started, so forking is sound; the parent exits at once.
    match unsafe { libc::fork() } {
        -1 => Err(io::Error::last_os_error()),
        0 => {
            unsafe {
                libc::setsid();
                libc::signal(libc::SIGHUP, libc::SIG_IGN);
            }
            Ok(())
        }
        _ => std::process::exit(0),
    }
}

/// One window's connection: replay, then pass its typing and resizes to the terminal.
fn serve(mut conn: UnixStream, shared: Arc<Mutex<Shared>>, mut input: File, master: i32, child_pid: i32) {
    while let Ok(Some((kind, payload))) = frame::read_frame(&mut conn) {
        match kind {
            ATTACH => {
                let Ok(mut out) = conn.try_clone() else { return };
                let Ok(mut s) = shared.lock() else { return };
                let (a, b) = s.scrollback.as_slices();
                let replay = [a, b].concat();
                if frame::write_frame(&mut out, OUTPUT, &replay).is_err() {
                    return;
                }
                if let Some(code) = s.exit {
                    let _ = frame::write_frame(&mut out, EXIT, &code.to_be_bytes());
                }
                s.clients.push(out);
            }
            INPUT => {
                if input.write_all(&payload).is_err() {
                    return;
                }
            }
            RESIZE => {
                if let Some((cols, rows)) = frame::parse_size(&payload) {
                    set_size(master, cols, rows);
                }
            }
            HANGUP => {
                // SAFETY: plain signal sends to the child this host started and its process group.
                unsafe {
                    libc::kill(-child_pid, libc::SIGHUP);
                    libc::kill(child_pid, libc::SIGHUP);
                }
            }
            _ => {}
        }
    }
}

/// Runs a terminal session until its program ends. Never returns in the launching process: it
/// detaches first. Call it as the whole job of a process (`ow pty-host`).
pub fn run(spec: &Spec) -> io::Result<()> {
    detach()?;
    let (mut master, mut slave) = (0, 0);
    let ws = winsize(spec.cols, spec.rows);
    // SAFETY: both out-pointers are valid for the call; name and termios are optional and null.
    if unsafe { libc::openpty(&mut master, &mut slave, std::ptr::null_mut(), std::ptr::null_mut(), &ws as *const _ as *mut _) } != 0 {
        return Err(io::Error::last_os_error());
    }
    let program = spec.argv.first().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "no program to run"))?;
    let mut cmd = Command::new(program);
    cmd.args(&spec.argv[1..])
        .current_dir(&spec.cwd)
        .env("TERM", "xterm-256color")
        .env("COLORTERM", "truecolor")
        .stdin(Stdio::from(dup_file(slave)?))
        .stdout(Stdio::from(dup_file(slave)?))
        .stderr(Stdio::from(dup_file(slave)?));
    // SAFETY: runs in the child between fork and exec; only async-signal-safe calls. It gives the
    // program its own session with the pty as controlling terminal, which is what makes ^C work.
    unsafe {
        cmd.pre_exec(|| {
            // The host ignores SIGHUP for itself, and ignored signals survive exec: without this
            // the program could never be hung up.
            libc::signal(libc::SIGHUP, libc::SIG_DFL);
            libc::setsid();
            libc::ioctl(0, libc::TIOCSCTTY as _, 0);
            Ok(())
        });
    }
    let mut child = cmd.spawn()?;
    // SAFETY: the child holds its own copies; the host no longer needs the slave end.
    unsafe { libc::close(slave) };
    let child_pid = child.id() as i32;

    let shared = Arc::new(Mutex::new(Shared::default()));
    let mut reader = dup_file(master)?;
    let for_reader = Arc::clone(&shared);
    std::thread::spawn(move || {
        let mut buf = [0u8; 16 * 1024];
        while let Ok(n) = reader.read(&mut buf) {
            if n == 0 {
                break;
            }
            if let Ok(mut s) = for_reader.lock() {
                s.remember(&buf[..n]);
                s.broadcast(OUTPUT, &buf[..n]);
            }
        }
    });

    let _ = std::fs::remove_file(&spec.sock);
    if let Some(dir) = spec.sock.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let listener = UnixListener::bind(&spec.sock)?;
    // The socket accepts keystrokes for a terminal: only this user may connect.
    std::fs::set_permissions(&spec.sock, std::fs::Permissions::from_mode(0o600))?;

    let for_wait = Arc::clone(&shared);
    let sock = spec.sock.clone();
    std::thread::spawn(move || {
        let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
        if let Ok(mut s) = for_wait.lock() {
            s.exit = Some(code);
            s.broadcast(EXIT, &code.to_be_bytes());
        }
        std::thread::sleep(LINGER);
        let _ = std::fs::remove_file(&sock);
        std::process::exit(0);
    });

    for conn in listener.incoming().flatten() {
        let (shared, input) = (Arc::clone(&shared), dup_file(master)?);
        std::thread::spawn(move || serve(conn, shared, input, master, child_pid));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollback_keeps_only_the_newest_bytes() {
        let mut s = Shared::default();
        s.remember(&vec![b'a'; SCROLLBACK]);
        s.remember(b"tail");
        assert_eq!(s.scrollback.len(), SCROLLBACK);
        assert_eq!(s.scrollback.iter().rev().take(4).copied().collect::<Vec<_>>(), b"liat");
    }

    #[test]
    fn sizes_never_go_below_a_usable_minimum() {
        let ws = winsize(0, 0);
        assert_eq!((ws.ws_col, ws.ws_row), (MIN_COLS, MIN_ROWS));
    }
}
