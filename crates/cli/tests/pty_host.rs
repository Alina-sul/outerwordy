//! End to end: the real `ow pty-host` process, a real pseudo-terminal, a real shell.

use std::path::Path;
use std::time::{Duration, Instant};

use ow_pty::{alive, send_input, spawn_host, Conn, Event, Spec};

const OW: &str = env!("CARGO_BIN_EXE_ow");
const PATIENCE: Duration = Duration::from_secs(10);

fn spec(dir: &Path, script: &str) -> Spec {
    Spec { sock: dir.join("t.sock"), cwd: dir.to_path_buf(), cols: 80, rows: 24, argv: vec!["/bin/sh".into(), "-c".into(), script.into()] }
}

/// Reads until the collected output contains `needle`, or an exit arrives.
fn read_until(conn: &mut Conn, needle: &str) -> (String, Option<i32>) {
    // A broken host must fail the test, not hang it.
    conn.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut seen = String::new();
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        match conn.read() {
            Some(Event::Output(bytes)) => {
                seen.push_str(&String::from_utf8_lossy(&bytes));
                if seen.contains(needle) {
                    return (seen, None);
                }
            }
            Some(Event::Exit(code)) => return (seen, Some(code)),
            None => break,
        }
    }
    (seen, None)
}

#[test]
fn a_session_echoes_typing_survives_reattach_and_reports_its_exit() {
    let tmp = tempfile::tempdir().unwrap();
    let spec = spec(tmp.path(), "echo ready; read line; echo got:$line; read again; exit 7");
    spawn_host(Path::new(OW), &spec).unwrap();
    assert!(alive(&spec.sock));

    let mut first = Conn::attach(&spec.sock).unwrap();
    assert!(read_until(&mut first, "ready").0.contains("ready"));
    first.input(b"hello\n").unwrap();
    assert!(read_until(&mut first, "got:hello").0.contains("got:hello"));
    first.close();

    // A window that attaches later gets what it missed, which is what reopening the app relies on.
    let mut second = Conn::attach(&spec.sock).unwrap();
    let (replayed, _) = read_until(&mut second, "got:hello");
    assert!(replayed.contains("ready") && replayed.contains("got:hello"), "{replayed:?}");

    // Typing without attaching is how a button sends a command to a session that is off screen.
    send_input(&spec.sock, b"\n").unwrap();
    assert_eq!(read_until(&mut second, "\u{0}never").1, Some(7));
}

#[test]
fn hangup_ends_the_program_and_the_host_cleans_up() {
    let tmp = tempfile::tempdir().unwrap();
    let spec = spec(tmp.path(), "echo up; sleep 600");
    spawn_host(Path::new(OW), &spec).unwrap();
    let mut conn = Conn::attach(&spec.sock).unwrap();
    read_until(&mut conn, "up");
    conn.hangup().unwrap();
    assert!(read_until(&mut conn, "\u{0}never").1.is_some(), "an exit is reported");
    let started = Instant::now();
    while alive(&spec.sock) && started.elapsed() < PATIENCE {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert!(!spec.sock.exists(), "the socket is removed once the program is gone");
}
