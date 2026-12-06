//! Input geometry and ASCII packing shared by resident and native grids.
fn pack_ascii_byte(cells: [u8; 8], repeated_needle: u64) -> u8 {
    const LOW_SEVEN: u64 = 0x7f7f_7f7f_7f7f_7f7f;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    const GATHER: u64 = 0x0102_0408_1020_4080;
    let difference = u64::from_le_bytes(cells) ^ repeated_needle;
    // Adding 127 to each ASCII difference raises the high bit just for
    // unequal bytes. No carry can cross a byte. Gather equal bits in order.
    let equal = (!(difference + LOW_SEVEN) & HIGH_BITS) >> 7;
    (equal.wrapping_mul(GATHER) >> 56) as u8
}

pub fn pack_ascii_word(chunk: &[u8], repeated_needle: u64) -> u64 {
    let (groups, tail) = chunk.as_chunks::<8>();
    if let Ok(full) = <&[[u8; 8]; 8]>::try_from(groups) {
        return u64::from_le_bytes(full.map(|cells| pack_ascii_byte(cells, repeated_needle)));
    }
    let mut word = 0;
    for (group, cells) in groups.iter().enumerate() {
        word |= u64::from(pack_ascii_byte(*cells, repeated_needle)) << (8 * group);
    }
    for (i, &cell) in tail.iter().enumerate() {
        word |= u64::from(cell == repeated_needle as u8) << (8 * groups.len() + i);
    }
    word
}

/// Two header words, the base plane and one carry word per row. The
/// rotation kernel fills the reserved alignments and column-offset table.
pub fn rotated_workspace_words(height: usize, width: usize) -> Option<usize> {
    let extent = height.min(width);
    let words = if extent < 2 {
        0
    } else if width <= 64 && height <= 16 {
        height
    } else {
        height
            .checked_mul(width.div_ceil(64) + 1)?
            .checked_mul(extent.min(64))?
            .checked_add(extent)?
    };
    words.checked_add(2)
}
