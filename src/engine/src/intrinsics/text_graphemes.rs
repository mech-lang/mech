//! Shared text length semantics for maintained leaves and compiled generators.
//!
//! In ASCII the only multi-byte grapheme is CRLF. Use byte scans for that
//! representation; retain the canonical Unicode segmenter for every other
//! input. No alphabet, program identity, or cached owner assumption is involved.

#[path = "text_ascii.rs"]
mod ascii;
#[cfg(feature = "resident-artifact")]
pub(crate) use ascii::joined_ascii_length;
pub use ascii::{has_crlf, is_ascii_without_crlf};

/// A short ordered list of single-byte probes, followed by a fallback.
/// Exclude LF and CR so their presence is invariant under the line join.
pub fn joined_position_probes(order: &str) -> Option<&[u8]> {
    let (_, probes) = order.as_bytes().split_last()?;
    (order.len() <= 8
        && order.bytes().all(|byte| byte.is_ascii() && !matches!(byte, b'\r' | b'\n')))
    .then_some(probes)
}

/// Count extended graphemes without constructing an index or allocating.
/// Callers still admit the complete linear scan before invoking this function.
pub fn count(text: &str) -> usize {
    let flags = ascii::flags(text);
    if flags & ascii::NON_ASCII == 0 {
        if flags & ascii::CARRIAGE_RETURN == 0 {
            return text.len();
        }
        text.len()
            - text
                .as_bytes()
                .windows(2)
                .filter(|pair| *pair == b"\r\n")
                .count()
    } else {
        grapheme::Graphemes::from_usvs(text).iter().count()
    }
}
