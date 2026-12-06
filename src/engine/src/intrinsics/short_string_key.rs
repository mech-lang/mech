//! Order-preserving integer keys for short UTF-8 strings. Each byte occupies
//! nine bits so zero can mark the end even when the string contains a NUL.

#[inline]
pub(crate) fn pack(text: &str, width: usize) -> Option<u64> {
    if text.len() > width || width > (u64::BITS / 9) as usize {
        return None;
    }
    let mut bits = 0;
    for &byte in text.as_bytes() {
        bits = (bits << 9) | (u64::from(byte) + 1);
    }
    Some(bits << (9 * (width - text.len())))
}
