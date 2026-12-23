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

/// Find a run of equally spaced LF terminators in a borrowed input block.
/// The first line can be a fragment, so the caller handles it separately.
/// Counting terminators also excludes any unexpected LF inside a row.
/// A partial last row stays on the ordinary scanner, including over CRLF.
fn uniform_rows(bytes: &[u8]) -> Option<(usize, usize)> {
    if bytes.len() < 512 {
        return None;
    }
    let stride = memchr::memchr(b'\n', bytes)? + 1;
    let count = bytes.len() / stride;
    if count < 4 || stride <= 1 {
        return None;
    }
    let rows = &bytes[..count * stride];
    if memchr::memchr(b'\r', rows).is_some()
        || memchr::memchr_iter(b'\n', rows).count() != count
        || !rows
            .chunks_exact(stride)
            .all(|row| row[stride - 1] == b'\n')
    {
        return None;
    }
    Some((stride, rows.len()))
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
        // Try once per fill. Only previously checked delimiters can bypass
        // the search. All lines still go through the same prefix checks.
        let mut first = true;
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
            if first {
                first = false;
                if let Some((stride, bytes)) = uniform_rows(&input[pos..]) {
                    for row in input[pos..pos + bytes].chunks_exact(stride) {
                        pos += stride;
                        if visit(&row[..stride - 1])? {
                            reader.consume(pos);
                            return Ok(());
                        }
                    }
                }
            }
        }
        partial.extend_from_slice(&input[pos..]);
        let len = input.len();
        reader.consume(len);
    }
}

/// The same checked ASCII projection as the thin file reader, with its
/// lookup table prepared once for all the physical lines in a record.
struct ByteProjection<'a> {
    table: &'a [u16; 256],
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    ascii: [u8; 128],
}

impl<'a> ByteProjection<'a> {
    fn new(table: &'a [u16; 256]) -> Self {
        Self {
            table,
            #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
            ascii: std::array::from_fn(|i| u8::try_from(table[i]).unwrap_or(u8::MAX)),
        }
    }

    fn extend(&self, body: &mut Vec<u8>, line: &[u8]) -> Result<(), u8> {
        body.reserve(line.len());
        #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
        let line = &line[self.append_ascii(body, line)..];
        for &byte in line {
            let value = self.table[byte as usize];
            if value == u16::MAX {
                return Err(byte);
            }
            body.push(value as u8);
        }
        Ok(())
    }

    /// Any non-ASCII byte, missing code or valid 255 result re-enters the
    /// checked scalar loop at the first uncommitted byte. The final vector
    /// overlaps the previous one only on an already validated prefix.
    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    fn append_ascii(&self, body: &mut Vec<u8>, line: &[u8]) -> usize {
        use core::arch::aarch64::*;
        if line.len() < 16 {
            return 0;
        }
        let start = body.len();
        let dst = body.spare_capacity_mut();
        assert!(dst.len() >= line.len());
        let mut written = 0;
        // SAFETY: two 64-byte tables span ascii. Each load and store covers
        // 16 bytes within the input and reserved output, respectively. No
        // vector leaves a gap and only initialized bytes become visible.
        unsafe {
            let lo = vld1q_u8_x4(self.ascii.as_ptr());
            let hi = vld1q_u8_x4(self.ascii.as_ptr().add(64));
            while written < line.len() {
                let at = written.min(line.len() - 16);
                let key = vld1q_u8(line.as_ptr().add(at));
                let low = vqtbx4q_u8(vdupq_n_u8(u8::MAX), lo, key);
                let values = vqtbx4q_u8(low, hi, vsubq_u8(key, vdupq_n_u8(64)));
                if vmaxvq_u8(values) == u8::MAX {
                    break;
                }
                vst1q_u8(dst.as_mut_ptr().add(at).cast(), values);
                written = at + 16;
            }
            body.set_len(start + written);
        }
        written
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
    let encoding = encoding.map(ByteProjection::new);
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
            if let Some(projection) = &encoding {
                if let Err(byte) = projection.extend(&mut body, line) {
                    invalid = Some(byte);
                    finished = true;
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
    fn uniform_rows_verify_delimiters_and_keep_prefix_semantics() {
        let row = b"abcdefghijk\n";
        let mut input = row.repeat(83);
        input.extend_from_slice(b"end");
        assert_eq!(uniform_rows(&input), Some((row.len(), 83 * row.len())));
        for (at, byte) in [(301, b'\n'), (500, b'\r'), (731, b'q')] {
            let mut changed = input.clone();
            changed[at] = byte;
            assert_eq!(uniform_rows(&changed), None);
        }
        for (at, line) in [(11, b";ignore-row\n"), (73, b">second-tag\n")] {
            input[at * row.len()..(at + 1) * row.len()].copy_from_slice(line);
        }
        let data = [b">first\n".as_slice(), &input].concat();
        for cap in [1, 13, 255, 512, 517, 675, 902, 4096] {
            let mut reader = BufReader::with_capacity(cap, Cursor::new(&data));
            let mut pending = None;
            for (head, expected) in [
                (b">first".as_slice(), b"abcdefghijk".repeat(72)),
                (
                    b">second-tag".as_slice(),
                    [b"abcdefghijk".repeat(9), b"end".to_vec()].concat(),
                ),
            ] {
                let mut body = Vec::new();
                let header = next(&mut reader, b">", b";", &mut pending, &mut body)
                    .unwrap()
                    .unwrap();
                assert_eq!(header, head);
                assert_eq!(body, expected, "capacity {cap}");
            }
            assert!(
                next(&mut reader, b">", b";", &mut pending, &mut vec![])
                    .unwrap()
                    .is_none()
            );
        }
    }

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
    #[test]
    fn byte_projection_preserves_all_codes_invalid_prefixes_and_tails() {
        let mut table = std::array::from_fn(|i| (255 - i) as u16);
        table[127] = u16::MAX;
        let projection = ByteProjection::new(&table);
        for len in 0..=96 {
            let line: Vec<u8> = (0..len).map(|i| 1 + (i * 11 % 126) as u8).collect();
            let mut mapped = vec![77];
            projection.extend(&mut mapped, &line).unwrap();
            assert_eq!(
                &mapped[1..],
                line.iter().map(|v| 255 - v).collect::<Vec<_>>()
            );
        }
        for pos in 0..65 {
            for byte in [0, 1, 126, 127, 128, 255] {
                let mut line = [71; 65];
                line[pos] = byte;
                let mut actual = vec![99];
                let status = projection.extend(&mut actual, &line);
                let count = if byte == 127 { pos } else { line.len() };
                assert_eq!(status, if byte == 127 { Err(byte) } else { Ok(()) });
                assert_eq!(actual[0], 99);
                assert_eq!(
                    &actual[1..],
                    line[..count].iter().map(|n| 255 - n).collect::<Vec<_>>()
                );
            }
        }
    }
}
