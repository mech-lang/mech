//! Stable counting sort for repeated short secondary keys with a constant
//! primary key. The result buffer holds both the group table and the output.
use super::{Direction, heap_sort};
use crate::intrinsics::short_string_key::pack;

const EMPTY: u64 = u64::MAX;
const KEY_BYTES: usize = 7;
const MAX_GROUP_SLOTS: usize = 512;
const PROBES: usize = 16;

/// A packed key has at most 63 bits. Mix both the leading bytes and the
/// trailing padding before choosing a slot. Full probe chains fall back to
/// the comparison sort, keeping discovery work bounded for every input.
#[inline]
fn slot(keys: &[u64], key: u64) -> Option<usize> {
    let mixed = (key ^ key.rotate_left(25)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut index = (((mixed >> 32) * keys.len() as u64) >> 32) as usize;
    for _ in 0..PROBES {
        if keys[index] == key || keys[index] == EMPTY {
            return Some(index);
        }
        index += 1;
        if index == keys.len() {
            index = 0;
        }
    }
    None
}

pub(super) fn sort<'a>(
    positions: &mut [u64],
    secondary: &impl Fn(usize) -> &'a str,
    order: Direction,
) -> Option<()> {
    let n = positions.len();
    // One-based ordinals fit two to a word. Small sorts cost less directly.
    if n < 512 || u32::try_from(n).is_err() {
        return None;
    }
    let (pairs, directory) = positions.split_at_mut(n.div_ceil(2));
    let slots = (directory.len() / 2).min(MAX_GROUP_SLOTS);
    let (keys, cursors) = directory[..slots * 2].split_at_mut(slots);
    keys.fill(EMPTY);
    let mut distinct = 0;
    for ordinal in 0..n {
        let key = pack(secondary(ordinal), KEY_BYTES)?;
        let group = slot(keys, key)?;
        if keys[group] == EMPTY {
            keys[group] = key;
            cursors[group] = 0;
            pairs[distinct] = group as u64;
            distinct += 1;
        }
        cursors[group] += 1;
    }

    // Only distinct keys need ordering. Convert their counts into offsets.
    let groups = &mut pairs[..distinct];
    heap_sort(groups, |a, b| {
        order.apply(keys[a as usize].cmp(&keys[b as usize]))
    });
    let mut offset = 0;
    for &group in groups.iter() {
        let count = &mut cursors[group as usize];
        let length = *count;
        *count = offset;
        offset += length;
    }

    // Visiting the source in order preserves stable ties in both directions.
    // Every pair receives both ordinals, except the last pair of an odd length.
    for ordinal in 0..n {
        let key = pack(secondary(ordinal), KEY_BYTES)?;
        let group = slot(keys, key)?;
        let position = cursors[group] as usize;
        cursors[group] += 1;
        let shift = (position % 2) * 32;
        let mask = u64::from(u32::MAX) << shift;
        let pair = &mut pairs[position / 2];
        *pair = (*pair & !mask) | (((ordinal + 1) as u64) << shift);
    }
    // Expand backwards so unread pairs survive until both ordinals are copied.
    for position in (0..n).rev() {
        let shift = (position % 2) * 32;
        positions[position] = (positions[position / 2] >> shift) & u64::from(u32::MAX);
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grouped_positions_match_stable_utf8_order_for_even_and_odd_populations() {
        let words = [
            "", "a", "a\0", "é", "e\u{301}", "0", "-9", "-10", "甲", "abc",
        ];
        for n in [512, 513, 1000, 65537] {
            for order in [Direction::Ascending, Direction::Descending] {
                let key = |i: usize| words[(i * 31 + i / 7) % words.len()];
                let mut result = vec![u64::MAX; n];
                assert!(sort(&mut result, &key, order).is_some());
                let mut expected: Vec<_> = (1..=n as u64).collect();
                expected
                    .sort_by(|a, b| order.apply(key(*a as usize - 1).cmp(key(*b as usize - 1))));
                assert_eq!(result, expected);
            }
        }
    }

    #[test]
    fn long_keys_and_crowded_tables_restore_the_general_sort() {
        for long in [false, true] {
            let words: Vec<_> = (0..1601)
                .map(|i| {
                    if long && i == 1500 {
                        "late long string".to_owned()
                    } else {
                        (if long { i % 12 } else { i }).to_string()
                    }
                })
                .collect();
            let key = |i: usize| words[i].as_str();
            let mut result = vec![0; words.len()];
            assert!(sort(&mut result, &key, Direction::Descending).is_none());
            super::super::sort_indices(
                &mut result,
                &vec![0; words.len()],
                Direction::Ascending,
                key,
                Direction::Descending,
            );
            let mut expected: Vec<_> = (1..=words.len() as u64).collect();
            expected.sort_by(|a, b| key(*b as usize - 1).cmp(key(*a as usize - 1)));
            assert_eq!(result, expected);
        }
    }
}
