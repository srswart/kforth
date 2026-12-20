//! A lost frame boundary is fatal. Invalid JSON inside an intact frame is recoverable.
use serde_json::Value;
use std::io::{self, BufRead, Read, Write};

const HEADER: usize = 8192;
const BODY: usize = 8 << 20;

pub(super) fn read(input: &mut impl BufRead) -> io::Result<Option<Vec<u8>>> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid or oversized protocol frame",
        )
    };
    let mut length = None;
    let mut left = HEADER;
    let mut line = String::new();
    loop {
        line.clear();
        let n = input.take(left as u64).read_line(&mut line)?;
        if n == 0 && left == HEADER {
            return Ok(None);
        }
        left -= n;
        let header = line.strip_suffix("\r\n").ok_or_else(invalid)?;
        if header.is_empty() {
            break;
        }
        let (name, raw) = header.split_once(':').ok_or_else(invalid)?;
        if name.eq_ignore_ascii_case("Content-Length") {
            let raw = raw.trim();
            if length.is_some() || !raw.bytes().all(|c| c.is_ascii_digit()) {
                return Err(invalid());
            }
            length = Some(raw.parse::<usize>().map_err(|_| invalid())?);
        }
    }
    let mut body = vec![0; length.filter(|&n| n <= BODY).ok_or_else(invalid)?];
    input.read_exact(&mut body)?;
    Ok(Some(body))
}

pub(super) fn write(out: &mut impl Write, message: &Value) -> io::Result<()> {
    let bytes = serde_json::to_vec(message)?;
    write!(out, "Content-Length: {}\r\n\r\n", bytes.len())?;
    out.write_all(&bytes)?;
    out.flush()
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};
    #[test]
    fn fragmented_utf8_frame_and_following_message_stay_aligned() {
        let mut bytes =
            b"content-length: 6\r\nContent-Type: application/vscode-jsonrpc; charset=utf-8\r\n\r\n"
                .to_vec();
        bytes.extend_from_slice("\"🦀\"".as_bytes());
        write(&mut bytes, &Value::Null).unwrap();
        let mut input = BufReader::with_capacity(1, Cursor::new(bytes));
        assert_eq!(read(&mut input).unwrap().unwrap(), "\"🦀\"".as_bytes());
        assert_eq!(read(&mut input).unwrap().unwrap(), b"null");
        assert!(read(&mut input).unwrap().is_none());
    }
    #[test]
    fn require_a_length_and_bound_unterminated_headers() {
        assert!(read(&mut &b"Content-Type: application/json\r\n\r\n"[..]).is_err());
        let data = vec![b'a'; HEADER + 3];
        let mut stream = data.as_slice();
        assert!(read(&mut stream).is_err());
        assert_eq!(stream.len(), 3);
    }
}
