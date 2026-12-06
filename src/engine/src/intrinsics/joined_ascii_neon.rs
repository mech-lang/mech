//! Count the bytes retained by an empty-separator line join over ASCII.
//! A high byte declines the ASCII proof before any result is published.

pub(super) const BATCH_VECTORS: usize = 127;
const NON_ASCII: u8 = 0x80;

#[inline(never)]
pub(super) fn count(bytes: &[u8]) -> Option<usize> {
    use core::arch::aarch64::*;

    let (vectors, tail) = bytes.as_chunks::<16>();
    // SAFETY: AdvSIMD is enabled for this build. Every load reads one
    // in-bounds byte array and requires no stronger alignment than u8.
    let (mut removed, mut previous_cr) = unsafe {
        let cr = vdupq_n_u8(b'\r');
        let lf = vdupq_n_u8(b'\n');
        let mut prefix_vectors = 0;
        // A batch with neither LF nor non-ASCII contributes no removed
        // bytes. Use the combined mask until a batch needs the line scan.
        // At 64 KiB, retrying the first 2 KiB batch is a small cost.
        if vectors.len() >= 4_096 {
            for batch in vectors.chunks(BATCH_VECTORS) {
                let (groups, leftovers) = batch.as_chunks::<4>();
                let mut masks = [vdupq_n_u8(0); 4];
                for group in groups {
                    let loaded = group.each_ref().map(|bytes| vld1q_u8(bytes.as_ptr()));
                    for (mask, bytes) in masks.iter_mut().zip(loaded) {
                        *mask = vorrq_u8(*mask, vorrq_u8(bytes, vceqq_u8(bytes, lf)));
                    }
                }
                let [first, second, third, fourth] = masks;
                let mut mask = vorrq_u8(vorrq_u8(first, second), vorrq_u8(third, fourth));
                for bytes in leftovers {
                    let bytes = vld1q_u8(bytes.as_ptr());
                    mask = vorrq_u8(mask, vorrq_u8(bytes, vceqq_u8(bytes, lf)));
                }
                if vmaxvq_u8(mask) & NON_ASCII != 0 {
                    break;
                }
                prefix_vectors += batch.len();
            }
        }
        let ends_with_cr = prefix_vectors > 0 && vectors[prefix_vectors - 1][15] == b'\r';
        let mut previous = vdupq_n_u8(if ends_with_cr { u8::MAX } else { 0 });
        let mut removed = 0;
        // Each vector can add two removed bytes per lane. Widen the sum
        // before a lane can exceed 254.
        for batch in vectors[prefix_vectors..].chunks(BATCH_VECTORS) {
            let mut raw = vdupq_n_u8(0);
            let mut counts = vdupq_n_u8(0);
            for bytes in batch {
                let bytes = vld1q_u8(bytes.as_ptr());
                raw = vorrq_u8(raw, bytes);
                let lfs = vceqq_u8(bytes, lf);
                let crs = vceqq_u8(bytes, cr);
                // The preceding CR may be at the end of the previous vector
                // or batch. A matching comparison mask is 255, so subtraction
                // adds one byte to the lane.
                let pairs = vandq_u8(vextq_u8::<15>(previous, crs), lfs);
                counts = vsubq_u8(vsubq_u8(counts, lfs), pairs);
                previous = crs;
            }
            // Stop scanning after the first batch that needs grapheme handling.
            if vmaxvq_u8(raw) & NON_ASCII != 0 {
                return None;
            }
            removed += vaddlvq_u8(counts) as usize;
        }
        (removed, vgetq_lane_u8::<15>(previous) != 0)
    };
    for &byte in tail {
        if !byte.is_ascii() {
            return None;
        }
        if byte == b'\n' {
            removed += 1 + usize::from(previous_cr);
        }
        previous_cr = byte == b'\r';
    }
    Some(bytes.len() - removed)
}
