//! Opt-in handling of comment-prefixed, line-oriented records. Blank lines
//! contribute no bytes to a concatenated body, including the LF of a CRLF.
use std::io::BufRead;

pub(super) fn validate(marker: &[u8], comment: &[u8]) -> Result<(), String> {
    if marker.starts_with(comment)
        || comment.starts_with(marker)
        || marker
            .iter()
            .chain(comment)
            .any(|b| matches!(b, b'\n' | b'\r'))
    {
        return Err("expected distinct, non-overlapping line prefixes".into());
    }
    Ok(())
}

/// Deliver lines by borrowing the input buffer whenever possible. Stop on
/// request *after* consuming the delimiter of the last delivered line.
fn lines(
    reader: &mut impl BufRead,
    mut visit: impl FnMut(&[u8]) -> Result<bool, String>,
) -> Result<(), String> {
    let mut partial = Vec::new();
    loop {
        let input = match reader.fill_buf() {
            Ok(input) => input,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        };
        if input.is_empty() {
            if !partial.is_empty() {
                visit(&partial)?;
            }
            return Ok(());
        }
        let mut pos = 0;
        while let Some(n) = memchr::memchr2(b'\r', b'\n', &input[pos..]) {
            let line = &input[pos..pos + n];
            pos += n + 1;
            let stop = if !partial.is_empty() {
                partial.extend_from_slice(line);
                let stop = visit(&partial)?;
                partial.clear();
                stop
            } else {
                !line.is_empty() && visit(line)?
            };
            if stop {
                reader.consume(pos);
                return Ok(());
            }
        }
        partial.extend_from_slice(&input[pos..]);
        let len = input.len();
        reader.consume(len);
    }
}

/// Return the first matching record. A key ends at a space, horizontal tab,
/// or the end of a header. Absent keys yield an empty body. Always drain the
/// input, including after the selected record, to preserve read semantics.
pub(super) fn by_key(
    mut reader: impl BufRead,
    marker: &[u8],
    key: &[u8],
    comment: &[u8],
    encoding: Option<&[u16; 256]>,
) -> Result<Vec<u8>, String> {
    validate(marker, comment)?;
    if key.is_empty()
        || key
            .iter()
            .any(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n'))
    {
        return Err("expected a nonempty record key without separators".into());
    }
    let mut body = Vec::new();
    let mut found = false;
    let mut finished = false;
    let mut invalid = None;
    lines(&mut reader, |line| {
        if finished || line.starts_with(comment) {
            return Ok(false);
        }
        if let Some(header) = line.strip_prefix(marker) {
            if found {
                finished = true;
            } else {
                found = header
                    .strip_prefix(key)
                    .is_some_and(|rest| matches!(rest.first(), None | Some(b' ' | b'\t')));
            }
        } else if found {
            if let Some(table) = encoding {
                body.reserve(line.len());
                for &byte in line {
                    let value = table[byte as usize];
                    if value == u16::MAX {
                        invalid = Some(byte);
                        finished = true;
                        break;
                    }
                    body.push(value as u8);
                }
            } else {
                body.extend_from_slice(line);
            }
        }
        Ok(false)
    })?;
    if let Some(byte) = invalid {
        return Err(format!("byte {byte} is not in the alphabet"));
    }
    Ok(body)
}

/// Read one record, carrying the following header across calls. Ignore lines
/// before the first header and comments only at physical line starts.
pub(super) fn next(
    reader: &mut impl BufRead,
    marker: &[u8],
    comment: &[u8],
    pending: &mut Option<Vec<u8>>,
    body: &mut Vec<u8>,
) -> Result<Option<Vec<u8>>, String> {
    // lines only delivers nonempty slices. Specialize the two prefix
    // predicates outside the per-line loop without changing framing.
    match (marker, comment) {
        ([m], [c]) => read_body(
            reader,
            pending,
            body,
            |line| line[0] == *m,
            |line| line[0] == *c,
        ),
        _ => read_body(
            reader,
            pending,
            body,
            |line| line.starts_with(marker),
            |line| line.starts_with(comment),
        ),
    }
}

fn read_body(
    reader: &mut impl BufRead,
    pending: &mut Option<Vec<u8>>,
    body: &mut Vec<u8>,
    is_marker: impl Fn(&[u8]) -> bool,
    is_comment: impl Fn(&[u8]) -> bool,
) -> Result<Option<Vec<u8>>, String> {
    let mut header = pending.take();
    lines(reader, |line| {
        if is_marker(line) {
            if header.is_some() {
                *pending = Some(line.to_vec());
                return Ok(true);
            }
            header = Some(line.to_vec());
        } else if header.is_some() && !is_comment(line) {
            body.extend_from_slice(line);
        }
        Ok(false)
    })?;
    Ok(header)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};
    #[test]
    fn records_are_independent_of_buffer_size() {
        let data = b"pre\r\n@one\ta\rA//B\n// ignore\r\nC\r@two\n@three\n\nX\rY\n@four";
        for cap in 1..=data.len() + 1 {
            let mut reader = BufReader::with_capacity(cap, Cursor::new(data));
            let mut pending = None;
            for (head, value) in [
                ("@one\ta", "A//BC"),
                ("@two", ""),
                ("@three", "XY"),
                ("@four", ""),
            ] {
                let mut body = vec![];
                let header = next(&mut reader, b"@", b"//", &mut pending, &mut body)
                    .unwrap()
                    .unwrap();
                assert_eq!(header, head.as_bytes());
                assert_eq!(body, value.as_bytes());
            }
            assert!(
                next(&mut reader, b"@", b"//", &mut pending, &mut vec![])
                    .unwrap()
                    .is_none()
            );
        }
    }
    #[test]
    fn single_byte_prefixes_match_the_slice_path_at_all_boundaries() {
        let input = b"\r\n;skip\rpre\n@a\rA;B\n\nC@D\r\n;skip\r@b\n@c\r\nZ";
        for cap in 1..=input.len() + 1 {
            let mut fast = BufReader::with_capacity(cap, Cursor::new(input));
            let mut general = BufReader::with_capacity(cap, Cursor::new(input));
            let (mut a, mut b) = (None, None);
            for (header, expected) in [
                (Some("@a"), "A;BC@D"),
                (Some("@b"), ""),
                (Some("@c"), "Z"),
                (None, ""),
            ] {
                let mut actual = Vec::new();
                let mut reference = Vec::new();
                let got = next(&mut fast, b"@", b";", &mut a, &mut actual).unwrap();
                let slow = read_body(
                    &mut general,
                    &mut b,
                    &mut reference,
                    |line| line.starts_with(b"@"),
                    |line| line.starts_with(b";"),
                )
                .unwrap();
                assert_eq!(got.as_deref(), header.map(str::as_bytes));
                assert_eq!(actual, expected.as_bytes());
                assert_eq!((got, actual), (slow, reference));
                assert_eq!(a, b);
            }
        }
    }
    #[test]
    fn select_exact_key_only_once_and_drain_after_it() {
        let data = b"@dupX\rA\n@dup\x0Bwrong\rB\r@dup\tx\rC\r\n#D\nE\n@dup\nF";
        for size in 1..=data.len() {
            let mut r = BufReader::with_capacity(size, Cursor::new(data));
            assert_eq!(by_key(&mut r, b"@", b"dup", b"#", None).unwrap(), b"CE");
            assert!(r.fill_buf().unwrap().is_empty());
        }
        assert!(
            by_key(&data[..], b"@", b"missing", b"#", None)
                .unwrap()
                .is_empty()
        );
        assert!(validate(b"", b"#").is_err());
        assert!(validate(b"@", b"@@").is_err());
        assert!(validate(b"@", b"\n").is_err());
    }
    #[test]
    fn encoding_only_checks_selected_body_and_preserves_read_order() {
        let mut table = [u16::MAX; 256];
        table[b'Z' as usize] = 7;
        let mut input = &b"::a\ninvalid\n::b text\rZ\r\n;ignored\nZ\n::c\ninvalid"[..];
        assert_eq!(
            by_key(&mut input, b"::", b"b", b";", Some(&table)).unwrap(),
            [7, 7]
        );
        assert!(input.is_empty());
        let mut input = &b"::b\nZ?\n::c\nZ"[..];
        assert!(by_key(&mut input, b"::", b"b", b";", Some(&table)).is_err());
        assert!(input.is_empty());
    }
}
