//! Allocation-free unsigned integer formatting shared by the engine and thin host.
pub(crate) fn digits(
    mut value: u64,
    radix: u64,
    bytes: &mut [u8; 64],
) -> Option<&str> {
    const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    if !(2..=36).contains(&radix) {
        return None;
    }

    let mut cursor = bytes.len();
    loop {
        cursor -= 1;
        bytes[cursor] = DIGITS[(value % radix) as usize];
        value /= radix;
        if value == 0 {
            return core::str::from_utf8(&bytes[cursor..]).ok();
        }
    }
}
