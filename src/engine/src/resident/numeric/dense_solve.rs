//! Dense, column-major elimination shared by resident and native hosts.
extern crate alloc;

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SolveError {
    InvalidShape,
    Arithmetic,
}

pub(crate) trait ResidentSolveFloat:
    Copy
    + PartialEq
    + PartialOrd
    + core::ops::Sub<Output = Self>
    + core::ops::Mul<Output = Self>
    + core::ops::Div<Output = Self>
{
    fn zero() -> Self;
    fn abs(self) -> Self;
    fn is_finite(self) -> bool;
}

impl ResidentSolveFloat for f32 {
    fn zero() -> Self {
        0.0
    }

    fn abs(self) -> Self {
        self.abs()
    }

    fn is_finite(self) -> bool {
        self.is_finite()
    }
}

impl ResidentSolveFloat for f64 {
    fn zero() -> Self {
        0.0
    }

    fn abs(self) -> Self {
        self.abs()
    }

    fn is_finite(self) -> bool {
        self.is_finite()
    }
}

pub(crate) fn solve_dense<T: ResidentSolveFloat>(
    coefficients: Vec<T>,
    right: Vec<T>,
    rows: usize,
    right_columns: usize,
) -> Result<Vec<T>, SolveError> {
    solve_dense_with_factors(coefficients, right, rows, right_columns, Vec::new())
}

pub(crate) fn solve_dense_with_factors<T: ResidentSolveFloat>(
    mut coefficients: Vec<T>,
    mut right: Vec<T>,
    rows: usize,
    right_columns: usize,
    mut factors: Vec<(usize, T)>,
) -> Result<Vec<T>, SolveError> {
    if coefficients.len() != rows.checked_mul(rows).ok_or(SolveError::InvalidShape)?
        || right.len()
            != rows
                .checked_mul(right_columns)
                .ok_or(SolveError::InvalidShape)?
    {
        return Err(SolveError::InvalidShape);
    }
    for pivot_column in 0..rows {
        let mut pivot_row = pivot_column;
        let mut pivot_abs = coefficients[pivot_row + pivot_column * rows].abs();
        for row in pivot_column + 1..rows {
            let candidate = coefficients[row + pivot_column * rows].abs();
            if candidate > pivot_abs {
                pivot_row = row;
                pivot_abs = candidate;
            }
        }
        if pivot_abs == T::zero() || !pivot_abs.is_finite() {
            return Err(SolveError::Arithmetic);
        }
        if pivot_row != pivot_column {
            for column in 0..rows {
                coefficients.swap(pivot_row + column * rows, pivot_column + column * rows);
            }
            for column in 0..right_columns {
                right.swap(pivot_row + column * rows, pivot_column + column * rows);
            }
        }
        let pivot = coefficients[pivot_column + pivot_column * rows];
        for column in pivot_column..rows {
            let index = pivot_column + column * rows;
            coefficients[index] = coefficients[index] / pivot;
        }
        for column in 0..right_columns {
            let index = pivot_column + column * rows;
            right[index] = right[index] / pivot;
        }
        if factors.capacity() >= rows {
            eliminate_columns(&mut coefficients, &mut right, rows, pivot_column, &mut factors);
            continue;
        }
        for row in 0..rows {
            if row == pivot_column {
                continue;
            }
            let factor = coefficients[row + pivot_column * rows];
            if factor == T::zero() {
                continue;
            }
            for column in pivot_column..rows {
                let index = row + column * rows;
                let pivot_index = pivot_column + column * rows;
                coefficients[index] = coefficients[index] - factor * coefficients[pivot_index];
            }
            for column in 0..right_columns {
                let index = row + column * rows;
                let pivot_index = pivot_column + column * rows;
                right[index] = right[index] - factor * right[pivot_index];
            }
        }
    }
    if right.iter().any(|value| !value.is_finite()) {
        return Err(SolveError::Arithmetic);
    }
    Ok(right)
}

/// The caller has reserved room for one column's active factors. Column
/// updates keep the same pivot and per-entry arithmetic as row updates.
fn eliminate_columns<T: ResidentSolveFloat>(
    coefficients: &mut [T],
    right: &mut [T],
    rows: usize,
    pivot: usize,
    factors: &mut Vec<(usize, T)>,
) {
    factors.clear();
    let start = pivot * rows;
    let mut finite = true;
    for (row, &factor) in coefficients[start..start + rows].iter().enumerate() {
        if row != pivot && factor != T::zero() {
            factors.push((row, factor));
            finite &= factor.is_finite();
        }
    }
    for column in coefficients[start..].chunks_exact_mut(rows) {
        let value = column[pivot];
        // The signs of zero coefficients do not change pivot selection or
        // the RHS. Nonfinite factors still need the full arithmetic.
        if finite && value == T::zero() {
            continue;
        }
        for &(row, factor) in factors.iter() {
            column[row] = column[row] - factor * value;
        }
    }
    for column in right.chunks_exact_mut(rows) {
        let value = column[pivot];
        for &(row, factor) in factors.iter() {
            column[row] = column[row] - factor * value;
        }
    }
}
