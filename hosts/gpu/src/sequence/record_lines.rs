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

trait LineVisitor {
    fn line(&mut self, line: &[u8]) -> Result<bool, String>;
    fn body_rows(&mut self, _: &[u8]) -> usize {
        0
    }
}
impl<F: FnMut(&[u8]) -> Result<bool, String>> LineVisitor for F {
    fn line(&mut self, line: &[u8]) -> Result<bool, String> {
        self(line)
    }
}

/// Deliver lines by borrowing the input buffer whenever possible. Stop on
/// request *after* consuming the delimiter of the last delivered line.
fn lines(reader: &mut impl BufRead, visit: &mut impl LineVisitor) -> Result<(), String> {
    let mut partial = Vec::new();
    loop {
        let input = match reader.fill_buf() {
            Ok(input) => input,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e.to_string()),
        };
        if input.is_empty() {
            if !partial.is_empty() {
                visit.line(&partial)?;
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
                let stop = visit.line(&partial)?;
                partial.clear();
                stop
            } else {
                !line.is_empty() && visit.line(line)?
            };
            if stop {
                reader.consume(pos);
                return Ok(());
            }
            if first {
                first = false;
                pos += visit.body_rows(&input[pos..]);
                if let Some((stride, bytes)) = uniform_rows(&input[pos..]) {
                    for row in input[pos..pos + bytes].chunks_exact(stride) {
                        pos += stride;
                        if visit.line(&row[..stride - 1])? {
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

/// Batch only actual LF rows whose payload cannot contain either prefix or
/// either line delimiter. A failed check leaves that row for the ordinary
/// visitor. The distinguishing bits are derived from the supplied prefixes.
#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn append_body_rows(input: &[u8], marker: u8, comment: u8, body: &mut Vec<u8>) -> usize {
    let mask = !(marker | comment | b'\r' | b'\n');
    if input.len() < 512 || mask == 0 || input[0] & mask == 0 {
        return 0;
    }
    let Some(width) = memchr::memchr(b'\n', input) else {
        return 0;
    };
    if !(16..=256).contains(&width) {
        return 0;
    }
    let stride = width + 1;
    let rows = input.len() / stride;
    body.reserve(rows * width);
    let copied = match width.div_ceil(16) {
        1 => copy_body_rows::<1>(input, width, mask, body),
        2 => copy_body_rows::<2>(input, width, mask, body),
        3 => copy_body_rows::<3>(input, width, mask, body),
        4 => copy_body_rows::<4>(input, width, mask, body),
        5 => copy_body_rows::<5>(input, width, mask, body),
        6 => copy_body_rows::<6>(input, width, mask, body),
        7 => copy_body_rows::<7>(input, width, mask, body),
        8 => copy_body_rows::<8>(input, width, mask, body),
        9 => copy_body_rows::<9>(input, width, mask, body),
        10 => copy_body_rows::<10>(input, width, mask, body),
        11 => copy_body_rows::<11>(input, width, mask, body),
        12 => copy_body_rows::<12>(input, width, mask, body),
        13 => copy_body_rows::<13>(input, width, mask, body),
        14 => copy_body_rows::<14>(input, width, mask, body),
        15 => copy_body_rows::<15>(input, width, mask, body),
        16 => copy_body_rows::<16>(input, width, mask, body),
        _ => unreachable!(),
    };
    copied * stride
}

#[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
fn append_body_rows(_: &[u8], _: u8, _: u8, _: &mut Vec<u8>) -> usize {
    0
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn copy_body_rows<const N: usize>(
    input: &[u8],
    width: usize,
    mask: u8,
    body: &mut Vec<u8>,
) -> usize {
    use core::arch::aarch64::*;
    let start = body.len();
    let stride = width + 1;
    let rows = input.len() / stride;
    let mut copied = 0;
    // SAFETY: N is ceil(width/16), width >= 16, and every input row includes
    // its terminator. Earlier vectors and the overlapping last vector cover
    // exactly the payload. Output has reserved rows*width bytes. Failed rows
    // stay outside Vec's initialized length and are handled by the visitor.
    unsafe {
        let wanted = vdupq_n_u8(mask);
        let destination = body.as_mut_ptr().add(start);
        for row in 0..rows {
            let source = input.as_ptr().add(row * stride);
            if *source.add(width) != b'\n' {
                break;
            }
            let out = destination.add(row * width);
            let mut common = vdupq_n_u8(255);
            for column in 0..N - 1 {
                let value = vld1q_u8(source.add(column * 16));
                vst1q_u8(out.add(column * 16), value);
                common = vandq_u8(common, value);
            }
            let value = vld1q_u8(source.add(width - 16));
            vst1q_u8(out.add(width - 16), value);
            common = vandq_u8(common, value);
            if vminvq_u8(vandq_u8(common, wanted)) == 0 {
                break;
            }
            copied += 1;
        }
        body.set_len(start + copied * width);
    }
    copied
}

struct BodyLines<'a> {
    marker: u8,
    comment: u8,
    header: Option<Vec<u8>>,
    pending: &'a mut Option<Vec<u8>>,
    body: &'a mut Vec<u8>,
}
impl LineVisitor for BodyLines<'_> {
    fn line(&mut self, line: &[u8]) -> Result<bool, String> {
        if line[0] == self.marker {
            if self.header.is_some() {
                *self.pending = Some(line.to_vec());
                return Ok(true);
            }
            self.header = Some(line.to_vec());
        } else if self.header.is_some() && line[0] != self.comment {
            self.body.extend_from_slice(line);
        }
        Ok(false)
    }
    fn body_rows(&mut self, input: &[u8]) -> usize {
        if self.header.is_some() {
            append_body_rows(input, self.marker, self.comment, self.body)
        } else {
            0
        }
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
    lines(&mut reader, &mut |line: &[u8]| {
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
        ([m], [c]) => {
            let mut visitor = BodyLines {
                marker: *m,
                comment: *c,
                header: pending.take(),
                pending,
                body,
            };
            lines(reader, &mut visitor)?;
            Ok(visitor.header)
        }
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
    lines(reader, &mut |line: &[u8]| {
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

    fn collected(
        input: &[u8],
        capacity: usize,
        marker: u8,
        comment: u8,
        fast: bool,
    ) -> Vec<(Vec<u8>, Vec<u8>)> {
        let mut reader = BufReader::with_capacity(capacity, Cursor::new(input));
        let mut pending = None;
        let mut result = Vec::new();
        loop {
            let mut body = Vec::new();
            let header = if fast {
                next(&mut reader, &[marker], &[comment], &mut pending, &mut body)
            } else {
                read_body(
                    &mut reader,
                    &mut pending,
                    &mut body,
                    |line| line[0] == marker,
                    |line| line[0] == comment,
                )
            }
            .unwrap();
            let Some(header) = header else {
                break;
            };
            result.push((header, body));
            assert!(result.len() <= input.len() + 1);
        }
        result
    }

    #[test]
    fn batched_rows_match_general_framing_at_vector_and_buffer_boundaries() {
        for (marker, comment) in [(b'>', b';'), (b'!', b'?'), (0x80, 0x81)] {
            for width in [
                16, 17, 31, 32, 33, 47, 48, 49, 60, 63, 64, 65, 127, 128, 129, 255, 256, 257,
            ] {
                let mut input = vec![marker, b'f', b'\r', b'\n'];
                for row in 0..83 {
                    let mut payload: Vec<_> = (0..width).map(|i| b'A' + (i % 26) as u8).collect();
                    if row == 11 {
                        payload[0] = comment;
                    }
                    if row == 55 {
                        payload[0] = marker;
                    }
                    input.extend(payload);
                    input.push(b'\n');
                }
                input.extend_from_slice(b"last\r\n\n");
                for capacity in [1, 2, 15, 61, 511, 512, 517, 4096, 65536] {
                    assert_eq!(
                        collected(&input, capacity, marker, comment, true),
                        collected(&input, capacity, marker, comment, false),
                        "width={width} capacity={capacity} marker={marker}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_payload_byte_preserves_headers_comments_and_line_terminators() {
        let row = [vec![b'A'; 60], vec![b'\n']].concat();
        let ordinary = [
            b">first\n".to_vec(),
            row.repeat(30),
            b">last\r\nend".to_vec(),
        ]
        .concat();
        for byte in 0..=255u8 {
            for offset in [0, 15, 31, 59] {
                let mut input = ordinary.clone();
                input[7 + 10 * row.len() + offset] = byte;
                for capacity in [1, 17, 512, 65536] {
                    assert_eq!(
                        collected(&input, capacity, b'>', b';', true),
                        collected(&input, capacity, b'>', b';', false),
                        "byte={byte} offset={offset} capacity={capacity}"
                    );
                }
            }
        }
    }

    #[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
    #[test]
    fn checked_batch_stops_before_the_first_unproved_row() {
        for width in [16, 17, 31, 32, 33, 60, 63, 64, 65, 255, 256] {
            let payload: Vec<_> = (0..width).map(|i| b'A' + (i % 26) as u8).collect();
            let row = [payload.clone(), vec![b'\n']].concat();
            let mut input = row.repeat(41);
            let mut body = vec![7, 8, 9];
            assert_eq!(append_body_rows(&input, b'>', b';', &mut body), input.len());
            assert_eq!(body, [vec![7, 8, 9], payload.repeat(41)].concat());
            input[5 * row.len() + width / 2] = b'\r';
            let mut body = vec![7, 8, 9];
            assert_eq!(
                append_body_rows(&input, b'>', b';', &mut body),
                5 * row.len()
            );
            assert_eq!(body, [vec![7, 8, 9], payload.repeat(5)].concat());
        }
    }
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
