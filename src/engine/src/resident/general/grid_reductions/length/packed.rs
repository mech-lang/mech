//! Count a clockwise square once at its bounding box's upper-left.
//! For span s and down d, its corners are (0,d), (d,s), (s-d,0), (s,s-d).
use super::super::AsciiGrid;
use crate::resident::{
    budget::{self, PreparedKernel, ResidentBudgetMeter},
    packed_text_rows::{pack_ascii_word, rotated_workspace_words},
};
use mech_core::ResidentKernelError;

pub(super) fn count(rows: &[Box<str>], needle: u8) -> Result<(u64, usize), ResidentKernelError> {
    let invalid = || ResidentKernelError::InvalidShape;
    let height = rows.len();
    let mut meter = ResidentBudgetMeter::default();
    meter.charge_compute_work(budget::checked_u64(height)?)?;
    let bytes = rows
        .iter()
        .try_fold(height, |n, line| n.checked_add(line.len()))
        .ok_or_else(invalid)?;
    meter.charge_compute_work(budget::checked_u64(
        bytes.checked_mul(8).ok_or_else(invalid)?,
    )?)?;
    let ascii = rows.iter().all(|row| row.is_ascii());
    let width = if ascii {
        rows.iter().map(|line| line.len()).max().unwrap_or(0)
    } else {
        // The maintained String selector and length use the same segmenter.
        // Measure and pack each row under a single admitted UTF-8 scan.
        meter.charge_compute_work(budget::checked_u64(
            bytes.checked_mul(128).ok_or_else(invalid)?,
        )?)?;
        rows.iter()
            .map(|line| grapheme::Graphemes::from_usvs(line).iter().count())
            .max()
            .unwrap_or(0)
    };
    let extent = height.min(width);
    if extent < 2 {
        return Ok((
            0,
            usize::try_from(meter.estimate().compute_work()).map_err(|_| invalid())?,
        ));
    }
    let words = rotated_workspace_words(height, width).ok_or_else(invalid)?;
    let workspace_bytes = words.checked_mul(size_of::<u64>()).ok_or_else(invalid)?;
    let tests = (1..extent)
        .try_fold(0_u64, |total, span| {
            total.checked_add(
                (span as u64)
                    .checked_mul((height - span) as u64)?
                    .checked_mul((width - span).div_ceil(64) as u64)?,
            )
        })
        .ok_or_else(invalid)?;
    let work = budget::checked_cost_sum(&[
        meter.estimate().compute_work(),
        budget::checked_u64(workspace_bytes)?
            .checked_mul(4)
            .ok_or_else(invalid)?,
        tests.checked_mul(16).ok_or_else(invalid)?,
    ])?;
    let short = width <= 64 && height <= 16;
    if ascii && !short {
        let scan_work = meter.estimate().compute_work();
        let temporary_limit = budget::ResidentExecutionLimits::current().temporary_bytes;
        // Compare a conservative cost for all coordinate pairs to the packed
        // word visits. Under a tight workspace cap, allow the smaller
        // coordinate list even when it has more comparisons.
        let limit = if budget::checked_u64(workspace_bytes)? > temporary_limit {
            temporary_limit / size_of::<u64>() as u64
        } else {
            ((work - scan_work) / 16).isqrt()
        };
        let limit = usize::try_from(limit).unwrap_or(usize::MAX);
        let marks = rows.iter().try_fold(0usize, |n, row| {
            let n = n.checked_add(row.bytes().filter(|&byte| byte == needle).count())?;
            (n <= limit).then_some(n)
        });
        if let Some(marks) = marks {
            return count_sparse(AsciiGrid { rows, needle }, marks, scan_work);
        }
    }
    let mut stack = [0_u64; 18];
    let temporary = if words <= stack.len() {
        0
    } else {
        workspace_bytes
    };
    PreparedKernel::new(
        (),
        budget::resident_cost! {
            compute_work: work,
            temporary_bytes: temporary,
            ..budget::KernelCostEstimate::default()
        },
    )
    .admit()?
    .into_plan();
    let mut heap = Vec::new();
    let storage = if words <= stack.len() {
        &mut stack[..words]
    } else {
        heap.try_reserve_exact(words).map_err(|_| invalid())?;
        if heap.capacity() != words {
            return Err(invalid());
        }
        heap.resize(words, 0);
        &mut heap
    };
    let storage = &mut storage[2..];
    pack_rows(rows, needle, ascii, storage);
    let count = if short {
        count_short(&storage[..height], width)
    } else {
        count_planes(storage, height, width)?
    };
    Ok((count, usize::try_from(work).map_err(|_| invalid())?))
}

fn count_sparse(
    grid: AsciiGrid<'_>,
    marks: usize,
    scan_work: u64,
) -> Result<(u64, usize), ResidentKernelError> {
    let invalid = || ResidentKernelError::InvalidShape;
    if marks < 4 {
        return Ok((0, usize::try_from(scan_work).map_err(|_| invalid())?));
    }
    let count = budget::checked_u64(marks)?;
    let pairs = count.checked_mul(count).ok_or_else(invalid)?;
    let bytes = count
        .checked_mul(size_of::<u64>() as u64)
        .ok_or_else(invalid)?;
    let work =
        budget::checked_cost_sum(&[scan_work, bytes, pairs.checked_mul(8).ok_or_else(invalid)?])?;
    PreparedKernel::new(
        (),
        budget::resident_cost! {
            compute_work: work,
            comparison_work: pairs.checked_add(1).ok_or_else(invalid)?,
            temporary_bytes: bytes,
            ..budget::KernelCostEstimate::default()
        },
    )
    .admit()?
    .into_plan();
    let mut coordinates = Vec::new();
    coordinates
        .try_reserve_exact(marks)
        .map_err(|_| invalid())?;
    if coordinates.capacity() != marks {
        return Err(invalid());
    }
    // Both passes use the same ASCII needle and traverse every row, so
    // precisely the admitted number of coordinates will be appended.
    coordinates.extend(grid.coordinates());
    let total = grid
        .rotated_counts(&coordinates)
        .try_fold(0u64, |total, count| {
            total.checked_add(count as u64).ok_or_else(invalid)
        })?;
    Ok((total, usize::try_from(work).map_err(|_| invalid())?))
}

fn pack_rows(rows: &[Box<str>], needle: u8, ascii: bool, storage: &mut [u64]) {
    let height = rows.len();
    let repeated = u64::from_le_bytes([needle; 8]);
    for (row, line) in rows.iter().enumerate() {
        if ascii {
            for (plane, chunk) in line.as_bytes().chunks(64).enumerate() {
                storage[plane * height + row] = pack_ascii_word(chunk, repeated);
            }
        } else {
            for (column, item) in grapheme::Graphemes::from_usvs(line).iter().enumerate() {
                storage[(column / 64) * height + row] |=
                    u64::from(item.as_str().as_bytes() == [needle]) << (column % 64);
            }
        }
    }
}

fn count_short(base: &[u64], width: usize) -> u64 {
    let height = base.len();
    let mut total = 0;
    for span in 1..height.min(width) {
        for down in 0..span {
            let across = span - down;
            for y in 0..height - span {
                let a = base[y] >> down;
                let b = base[y + down] >> span;
                let c = base[y + across];
                let d = base[y + span] >> across;
                total += u64::from((a & b & c & d).count_ones());
            }
        }
    }
    total
}

fn count_planes(
    storage: &mut [u64],
    height: usize,
    width: usize,
) -> Result<u64, ResidentKernelError> {
    let extent = height.min(width);
    let stride = height * (width.div_ceil(64) + 1);
    // The zero carry plane at the end of each alignment prevents a read
    // from crossing the grid boundary on the last shifted word.
    let (data, offsets) = storage.split_at_mut(stride * extent.min(64));
    for shift in 1..extent.min(64) {
        let (base_and_previous, dst) = data.split_at_mut(shift * stride);
        let base = &base_and_previous[..stride];
        for (i, word) in dst[..stride - height].iter_mut().enumerate() {
            *word = (base[i] >> shift) | (base[i + height] << (64 - shift));
        }
    }
    for (column, offset) in offsets.iter_mut().enumerate() {
        *offset = ((column % 64) * stride + (column / 64) * height) as u64;
    }
    let mut total = 0u64;
    for span in 1..extent {
        let rows = height - span;
        let planes = (width - span).div_ceil(64);
        for residue in 0..span.min(64) {
            for plane in 0..planes {
                let base = plane * height;
                for down in (residue..span).step_by(64) {
                    let across = span - down;
                    let a = base + offsets[down] as usize;
                    let b = base + offsets[span] as usize + down;
                    let c = base + across;
                    let d = base + offsets[across] as usize + span;
                    let count = population(
                        &data[a..a + rows],
                        &data[b..b + rows],
                        &data[c..c + rows],
                        &data[d..d + rows],
                    );
                    total = total
                        .checked_add(count)
                        .ok_or(ResidentKernelError::InvalidShape)?;
                }
            }
        }
    }
    Ok(total)
}

#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]
fn population(a: &[u64], b: &[u64], c: &[u64], d: &[u64]) -> u64 {
    use core::arch::aarch64::*;
    let mut total = 0;
    for (((a, b), c), d) in a
        .chunks(4096)
        .zip(b.chunks(4096))
        .zip(c.chunks(4096))
        .zip(d.chunks(4096))
    {
        // A folded pair of bytes contributes at most 16 per vector. This
        // bound keeps each u16 lane exact before the horizontal sum.
        // SAFETY: this implementation is built only for targets with NEON.
        let mut sum = unsafe { vdupq_n_u16(0) };
        for (((a, b), c), d) in a
            .chunks_exact(2)
            .zip(b.chunks_exact(2))
            .zip(c.chunks_exact(2))
            .zip(d.chunks_exact(2))
        {
            // SAFETY: all four chunks contain two initialized u64s. Cross-
            // row overlap is read-only and NEON permits unaligned loads.
            sum = unsafe {
                let ab = vandq_u64(vld1q_u64(a.as_ptr()), vld1q_u64(b.as_ptr()));
                let cd = vandq_u64(vld1q_u64(c.as_ptr()), vld1q_u64(d.as_ptr()));
                vpadalq_u8(sum, vcntq_u8(vreinterpretq_u8_u64(vandq_u64(ab, cd))))
            };
        }
        // SAFETY: this implementation is built only for targets with NEON.
        total += u64::from(unsafe { vaddlvq_u16(sum) });
        if a.len() % 2 != 0 {
            let i = a.len() - 1;
            total += u64::from((a[i] & b[i] & c[i] & d[i]).count_ones());
        }
    }
    total
}

#[cfg(not(all(target_arch = "aarch64", target_feature = "neon")))]
fn population(a: &[u64], b: &[u64], c: &[u64], d: &[u64]) -> u64 {
    a.iter()
        .zip(b)
        .zip(c)
        .zip(d)
        .map(|(((&a, &b), &c), &d)| u64::from((a & b & c & d).count_ones()))
        .sum()
}
