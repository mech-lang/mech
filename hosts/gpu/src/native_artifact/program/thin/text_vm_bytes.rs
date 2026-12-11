//! Packed integer operations used by the interpreted native control instructions.

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
mod implementation {
    use core::arch::aarch64::*;

    // Both types hold the same 16 lanes on the little-endian text interpreter.
    #[inline]
    fn lanes(word: u128) -> uint8x16_t {
        unsafe { core::mem::transmute::<u128, uint8x16_t>(word) }
    }

    #[inline]
    fn word(lanes: uint8x16_t) -> u128 {
        unsafe { core::mem::transmute::<uint8x16_t, u128>(lanes) }
    }

    #[inline]
    pub(in super::super) fn add(left: u128, right: u128) -> u128 {
        // SAFETY: this implementation is compiled only with NEON support.
        unsafe { word(vaddq_u8(lanes(left), lanes(right))) }
    }

    #[inline]
    pub(in super::super) fn add_pairs(left: u128, right: u128) -> u128 {
        // SAFETY: this implementation is compiled only with NEON support.
        unsafe { word(vpaddq_u8(lanes(left), lanes(right))) }
    }

    #[inline]
    pub(in super::super) fn equal(left: u128, right: u128) -> u128 {
        // SAFETY: this implementation is compiled only with NEON support.
        unsafe { word(vceqq_u8(lanes(left), lanes(right))) }
    }

    #[inline]
    pub(in super::super) fn swizzle(left: u128, right: u128) -> u128 {
        // SAFETY: this implementation is compiled only with NEON support.
        unsafe { word(vqtbl1q_u8(lanes(left), lanes(right))) }
    }

    #[inline]
    pub(in super::super) fn add_words(left: u128, right: u128) -> u128 {
        // SAFETY: the target has NEON, and the register stores four packed u32 lanes.
        unsafe {
            core::mem::transmute::<uint32x4_t, u128>(vaddq_u32(
                core::mem::transmute::<u128, uint32x4_t>(left),
                core::mem::transmute::<u128, uint32x4_t>(right),
            ))
        }
    }

    #[inline]
    pub(in super::super) fn multiply_words(left: u128, right: u128) -> u128 {
        // SAFETY: the target has NEON, and the register stores four packed u32 lanes.
        unsafe {
            core::mem::transmute::<uint32x4_t, u128>(vmulq_u32(
                core::mem::transmute::<u128, uint32x4_t>(left),
                core::mem::transmute::<u128, uint32x4_t>(right),
            ))
        }
    }
}

#[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
mod implementation {
    #[inline]
    pub(in super::super) fn add(left: u128, right: u128) -> u128 {
        let low_bits = u128::from_le_bytes([0x7f; 16]);
        ((left & low_bits) + (right & low_bits)) ^ ((left ^ right) & !low_bits)
    }

    #[inline]
    pub(in super::super) fn add_pairs(left: u128, right: u128) -> u128 {
        let mut output = [0; 16];
        for (half, input) in output.chunks_exact_mut(8).zip([left, right]) {
            for (out, pair) in half.iter_mut().zip(input.to_le_bytes().chunks_exact(2)) {
                *out = pair[0].wrapping_add(pair[1]);
            }
        }
        u128::from_le_bytes(output)
    }

    #[inline]
    pub(in super::super) fn equal(left: u128, right: u128) -> u128 {
        u128::from_le_bytes((left ^ right).to_le_bytes().map(
            |byte| {
                if byte == 0 { u8::MAX } else { 0 }
            },
        ))
    }

    #[inline]
    pub(in super::super) fn swizzle(left: u128, right: u128) -> u128 {
        let source = left.to_le_bytes();
        u128::from_le_bytes(
            right
                .to_le_bytes()
                .map(|index| source.get(index as usize).copied().unwrap_or(0)),
        )
    }

    #[inline]
    fn zip_words(left: u128, right: u128, op: impl Fn(u32, u32) -> u32) -> u128 {
        let mut result = 0;
        for offset in [0, 32, 64, 96] {
            let lane = op((left >> offset) as u32, (right >> offset) as u32);
            result |= u128::from(lane) << offset;
        }
        result
    }

    #[inline]
    pub(in super::super) fn add_words(left: u128, right: u128) -> u128 {
        zip_words(left, right, u32::wrapping_add)
    }

    #[inline]
    pub(in super::super) fn multiply_words(left: u128, right: u128) -> u128 {
        zip_words(left, right, u32::wrapping_mul)
    }
}

pub(super) use implementation::{add, add_pairs, add_words, equal, multiply_words, swizzle};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packed_word_arithmetic_wraps_each_lane() {
        let pack = |words: [u32; 4]| {
            words.into_iter().enumerate().fold(0u128, |bits, (lane, word)| {
                bits | (u128::from(word) << (lane * 32))
            })
        };
        let left = pack([u32::MAX, 200, 1 << 31, 9]);
        let right = pack([2, 13, 2, 4]);
        assert_eq!(add_words(left, right), pack([1, 213, (1 << 31) + 2, 13]));
        assert_eq!(multiply_words(left, right), pack([u32::MAX - 1, 2600, 0, 36]));
    }

    #[test]
    fn packed_byte_operations_keep_lane_boundaries() {
        let left =
            u128::from_le_bytes([255, 1, 128, 255, 8, 32, 16, 64, 0, 42, 50, 50, 1, 2, 3, 4]);
        let right = u128::from_le_bytes([1, 255, 128, 2, 8, 32, 32, 32, 0, 42, 50, 40, 1, 2, 3, 4]);
        assert_eq!(
            add(left, right).to_le_bytes(),
            [0, 0, 0, 1, 16, 64, 48, 96, 0, 84, 100, 90, 2, 4, 6, 8]
        );
        assert_eq!(
            add_pairs(left, right).to_le_bytes(),
            [0, 127, 40, 80, 42, 100, 3, 7, 0, 130, 40, 64, 42, 90, 3, 7]
        );
        assert_eq!(
            equal(left, right).to_le_bytes(),
            [
                0, 0, 255, 0, 255, 255, 0, 0, 255, 255, 255, 0, 255, 255, 255, 255
            ]
        );
        let order = u128::from_le_bytes([15, 0, 7, 255, 16, 14, 1, 4, 5, 6, 11, 10, 9, 8, 3, 2]);
        assert_eq!(
            swizzle(left, order).to_le_bytes(),
            [4, 255, 64, 0, 0, 3, 1, 8, 32, 16, 50, 50, 42, 0, 255, 128]
        );
    }
}
