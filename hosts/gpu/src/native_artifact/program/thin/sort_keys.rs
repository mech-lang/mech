//! Remove redundant keys of a stable lexicographic sort. Keep all producers,
//! including the table's row-count checks and potentially failing gathers.
use super::{Arg, Helper, Step};
use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
enum Order {
    Unknown,
    Distinct,
    Increasing,
}

fn source(arg: Arg, facts: &[(usize, Order)]) -> Option<(usize, Order)> {
    let Arg::Register(i) = arg else { return None };
    facts.get(i).copied()
}

pub(super) fn simplify(steps: &mut [Step]) {
    use Order::*;
    if !steps.iter().any(|s| matches!(s, Step::Sort(..))) {
        return;
    }
    let mut facts = Vec::with_capacity(steps.len());
    for i in 0..steps.len() {
        let (prior, tail) = steps.split_at_mut(i);
        let get = |arg| source(arg, &facts).map_or(Unknown, |(_, order)| order);
        let order = match &mut tail[0] {
            Step::Alias(arg) => {
                let alias = source(*arg, &facts).unwrap_or((i, Unknown));
                facts.push(alias);
                continue;
            }
            // Both representations of an unsigned set enumerate in canonical
            // order. Successful inclusive ranges always advance by one.
            Step::Call(Helper::Unique | Helper::Range, _) | Step::U64Range(..) => Increasing,
            Step::Call(Helper::Gather, args) => match args.as_slice() {
                [values, positions] => match (get(*values), get(*positions)) {
                    (Increasing, Increasing) => Increasing,
                    (Unknown, _) | (_, Unknown) => Unknown,
                    _ => Distinct,
                },
                _ => Unknown,
            },
            Step::Sort(table, keys) => {
                if let Some((r, _)) = source(*table, &facts)
                    && let Step::Table(columns) = &prior[r]
                {
                    reduce(keys, columns, &facts);
                }
                // A sort permutation is injective. With no keys the stable
                // tie-breaker alone produces the identity permutation.
                if keys.is_empty() {
                    Increasing
                } else {
                    Distinct
                }
            }
            _ => Unknown,
        };
        facts.push((i, order));
    }
}

fn reduce(keys: &mut Vec<u64>, columns: &[Arg], facts: &[(usize, Order)]) {
    let resolve = |key: u64| source(*columns.get(usize::try_from(key >> 1).ok()?)?, facts);
    // Never hide a malformed key, even after a column that resolves all ties.
    if keys.iter().any(|&key| resolve(key).is_none()) {
        return;
    }
    let mut seen = BTreeSet::new();
    let mut tied = true;
    keys.retain(|&key| {
        if !tied {
            return false;
        }
        let (column, order) = resolve(key).unwrap();
        if !seen.insert(column) {
            return false;
        }
        // After an injective column there are no ties. If this column is
        // strictly increasing, stable input order already implements ASC.
        tied = order == Order::Unknown;
        order != Order::Increasing || key & 1 != 0
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use Arg::{Literal as L, Register as R};

    fn reduced(mut steps: Vec<Step>, columns: Vec<Arg>, keys: &[u64]) -> Vec<u64> {
        let table = steps.len();
        steps.push(Step::Table(columns));
        steps.push(Step::Alias(R(table)));
        steps.push(Step::Sort(R(table + 1), keys.to_vec()));
        simplify(&mut steps);
        let Some(Step::Sort(_, keys)) = steps.pop() else {
            panic!("missing sort")
        };
        keys
    }

    fn columns(keys: &[u64]) -> Vec<u64> {
        reduced(
            vec![
                Step::Call(Helper::Stdin, vec![]),
                Step::Call(Helper::Present, vec![R(0)]),
                Step::Call(Helper::Unique, vec![R(1)]),
                Step::Alias(R(1)),
                Step::Alias(R(2)),
            ],
            vec![R(1), R(4), R(3)],
            keys,
        )
    }

    #[test]
    fn ties_preserve_source_order_and_validate_every_key() {
        assert_eq!(columns(&[1, 2]), vec![1]);
        assert_eq!(columns(&[1, 3]), vec![1, 3]);
        assert_eq!(columns(&[2, 1]), Vec::<u64>::new());
        assert_eq!(columns(&[3, 1]), vec![3]);
        assert_eq!(columns(&[4, 1]), vec![4]);
        assert_eq!(columns(&[2, 6]), vec![2, 6]);
        assert_eq!(columns(&[0, u64::MAX]), vec![0, u64::MAX]);
    }

    #[test]
    fn a_permutation_is_distinct_but_need_not_be_increasing() {
        let reduce = |source, positions| {
            reduced(
                vec![
                    Step::Call(Helper::Stdin, vec![]),
                    Step::Call(Helper::Present, vec![R(0)]),
                    Step::U64Range(L(1), L(6)),
                    Step::Table(vec![R(1)]),
                    Step::Sort(R(3), vec![1]),
                    Step::Call(Helper::Gather, vec![source, positions]),
                ],
                vec![R(5), R(1)],
                &[0, 3],
            )
        };
        assert_eq!(reduce(R(2), R(2)), Vec::<u64>::new());
        assert_eq!(reduce(R(2), R(4)), vec![0]);
        assert_eq!(reduce(R(1), R(2)), vec![0, 3]);
        assert_eq!(reduce(R(2), R(1)), vec![0, 3]);
    }

    #[test]
    fn preserve_permutations_for_all_short_key_lists_and_tie_patterns() {
        let increasing = [1, 4, 7, 8, u64::MAX];
        let order = |values: &[u64; 5], keys: &[u64]| {
            let data = [values, &increasing, values];
            let mut rank = [0, 1, 2, 3, 4];
            rank.sort_by(|&a, &b| {
                for &key in keys {
                    let field = data[(key >> 1) as usize];
                    let cmp = field[a].cmp(&field[b]);
                    if !cmp.is_eq() {
                        return if key & 1 == 0 { cmp } else { cmp.reverse() };
                    }
                }
                std::cmp::Ordering::Equal
            });
            rank
        };
        for length in 0..=3 {
            for word in 0..6u64.pow(length) {
                let keys: Vec<_> = (0..length).map(|d| word / 6u64.pow(d) % 6).collect();
                let kept = columns(&keys);
                for pattern in 0..3u64.pow(5) {
                    let values = std::array::from_fn(|i| pattern / 3u64.pow(i as u32) % 3);
                    assert_eq!(order(&values, &keys), order(&values, &kept));
                }
            }
        }
    }
}
