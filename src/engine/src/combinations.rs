//! Cardinality shared by type resolution, admission and resident evaluation.

pub(crate) fn checked_combination_count(n: usize, k: usize) -> Option<usize> {
    if k > n {
        return None;
    }
    let k = k.min(n - k);
    let mut result = 1_u128;
    for divisor in 1..=k {
        result = result
            .checked_mul((n - k + divisor) as u128)?
            .checked_div(divisor as u128)?;
    }
    usize::try_from(result).ok()
}
