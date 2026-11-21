//! The wire format between a window and a terminal host: one kind byte, a four-byte big-endian
//! length, then the payload.

use std::io::{self, Read, Write};

/// Window to host: start receiving output, beginning with the recent scrollback.
pub const ATTACH: u8 = b'a';
/// Window to host: bytes typed, written to the terminal as they are.
pub const INPUT: u8 = b'i';
/// Window to host: new size, `cols` then `rows`, each a big-endian `u16`.
pub const RESIZE: u8 = b'r';
/// Window to host: end the program (SIGHUP to its process group).
pub const HANGUP: u8 = b'k';
/// Host to window: bytes the program printed.
pub const OUTPUT: u8 = b'o';
/// Host to window: the program ended; payload is its exit code as a big-endian `i32`.
pub const EXIT: u8 = b'x';

/// Bigger than any real frame; a length above it means the stream is not ours.
const MAX_PAYLOAD: usize = 8 * 1024 * 1024;

pub fn write_frame(w: &mut impl Write, kind: u8, payload: &[u8]) -> io::Result<()> {
    let mut buf = Vec::with_capacity(payload.len() + 5);
    buf.push(kind);
    buf.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    buf.extend_from_slice(payload);
    w.write_all(&buf)
}

/// The next frame, or `None` when the other side closed the connection.
pub fn read_frame(r: &mut impl Read) -> io::Result<Option<(u8, Vec<u8>)>> {
    let mut head = [0u8; 5];
    match r.read_exact(&mut head) {
        Ok(()) => {}
        Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        Err(e) => return Err(e),
    }
    let len = u32::from_be_bytes([head[1], head[2], head[3], head[4]]) as usize;
    if len > MAX_PAYLOAD {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "frame too large"));
    }
    let mut payload = vec![0u8; len];
    r.read_exact(&mut payload)?;
    Ok(Some((head[0], payload)))
}

pub fn size_payload(cols: u16, rows: u16) -> [u8; 4] {
    let (c, r) = (cols.to_be_bytes(), rows.to_be_bytes());
    [c[0], c[1], r[0], r[1]]
}

pub fn parse_size(payload: &[u8]) -> Option<(u16, u16)> {
    let p: [u8; 4] = payload.try_into().ok()?;
    Some((u16::from_be_bytes([p[0], p[1]]), u16::from_be_bytes([p[2], p[3]])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frames_roundtrip_back_to_back() {
        let mut wire = Vec::new();
        write_frame(&mut wire, OUTPUT, b"hello").unwrap();
        write_frame(&mut wire, RESIZE, &size_payload(120, 40)).unwrap();
        let mut r = wire.as_slice();
        assert_eq!(read_frame(&mut r).unwrap(), Some((OUTPUT, b"hello".to_vec())));
        let (kind, payload) = read_frame(&mut r).unwrap().unwrap();
        assert_eq!((kind, parse_size(&payload)), (RESIZE, Some((120, 40))));
        assert_eq!(read_frame(&mut r).unwrap(), None, "a clean close is not an error");
    }

    #[test]
    fn an_absurd_length_is_refused() {
        let wire = [OUTPUT, 0xff, 0xff, 0xff, 0xff];
        assert!(read_frame(&mut wire.as_slice()).is_err());
    }
}
