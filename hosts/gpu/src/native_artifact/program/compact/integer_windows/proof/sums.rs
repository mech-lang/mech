//! Schedule long packed integer dot products after the original range proof.
use super::{Cell, Expression, fits_signed_lanes};

impl Expression {
    pub(super) fn split_products(&self, magnitude: i64) -> Option<Self> {
        // A second multiply chain and a final vector add are worthwhile
        // only when each half can use several multiply-accumulates.
        let mut terms = Vec::new();
        let mut head = self.result;
        while let Cell::Add(left, right) = self.cells[head] {
            terms.push(right);
            head = left;
        }
        terms.push(head);
        if terms.len() < 6
            || !terms
                .iter()
                .all(|&i| matches!(self.cells[i], Cell::Mul(..)))
        {
            return None;
        }
        terms.reverse();

        // Preserve the load and product order. A partial sum feeding a
        // product would introduce a dependency between the two halves.
        let mut cells = Vec::with_capacity(self.cells.len());
        let mut index = vec![None; self.cells.len()];
        for (i, cell) in self.cells.iter().enumerate() {
            let next = match *cell {
                Cell::Add(..) => continue,
                Cell::Sub(..) => return None,
                Cell::Mul(a, b) => Cell::Mul(index[a]?, index[b]?),
                leaf => leaf,
            };
            index[i] = Some(cells.len());
            cells.push(next);
        }
        let mut sum = |terms: &[usize]| {
            let mut acc = index[terms[0]]?;
            for &i in &terms[1..] {
                cells.push(Cell::Add(acc, index[i]?));
                acc = cells.len() - 1;
            }
            Some(acc)
        };
        let (a, b) = terms.split_at(terms.len().div_ceil(2));
        let (a, b) = (sum(a)?, sum(b)?);
        cells.push(Cell::Add(a, b));
        // A negative prefix may have kept the original sum in range.
        // Check every new intermediate under the exact same input bound.
        fits_signed_lanes(&cells, magnitude).then(|| Self {
            result: cells.len() - 1,
            cells,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dot(coefficients: &[i64]) -> Expression {
        let mut cells = vec![Cell::Literal(1)];
        let mut result = 0;
        for &c in coefficients {
            let k = cells.len();
            cells.extend([Cell::Literal(c), Cell::Mul(0, k)]);
            if result != 0 {
                cells.push(Cell::Add(result, k + 1));
            }
            result = cells.len() - 1;
        }
        Expression { cells, result }
    }

    #[test]
    fn independent_integer_chains_keep_every_term() {
        fn eval(e: &Expression, i: usize) -> (i64, usize) {
            match e.cells[i] {
                Cell::Literal(c) => (c, 0),
                Cell::Mul(a, b) => (eval(e, a).0 * eval(e, b).0, 1),
                Cell::Add(a, b) => {
                    let (x, p) = eval(e, a);
                    let (y, q) = eval(e, b);
                    (x + y, 1 + p.max(q))
                }
                _ => unreachable!(),
            }
        }
        for n in 6..=16 {
            let coefficients: Vec<_> = (0..n).map(|i| (-2i64).pow(i)).collect();
            let e = dot(&coefficients);
            let split = e.split_products(1).unwrap();
            assert_eq!(e.cells.len(), split.cells.len());
            assert_eq!(
                eval(&split, split.result),
                (
                    coefficients.iter().sum(),
                    coefficients.len().div_ceil(2) + 1
                )
            );
        }
    }

    #[test]
    fn preserve_source_schedule_when_the_suffix_overflows_or_uses_a_prefix() {
        let e = dot(&[-100, 1, 1, i64::from(i32::MAX), 49, 48]);
        assert!(fits_signed_lanes(&e.cells, 1));
        assert!(e.split_products(1).is_none());
        let mut e = dot(&[3; 6]);
        let last_product = e.result - 1;
        e.cells[last_product] = Cell::Mul(0, last_product - 2);
        assert!(e.split_products(1).is_none());
        assert!(dot(&[3; 5]).split_products(1).is_none());
    }
}
