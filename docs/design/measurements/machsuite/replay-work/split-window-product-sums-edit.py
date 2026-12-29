"""Form two independent integer sums where the existing magnitude admits both."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/proof.rs")
src = path.read_text()
anchor = """pub(super) struct Expression {
    pub cells: Vec<Cell>,
    pub result: usize,
}
"""
assert src.count(anchor) == 1
addition = """
impl Expression {
    fn split_product_chain(&self, magnitude: i64) -> Option<Self> {
        let zero = |index| self.cells[index] == Cell::Literal(0);
        let leaf = |index| matches!(self.cells[index], Cell::Literal(_) | Cell::Load(..));
        let mut pending = vec![(self.result, 1)];
        let mut terms = Vec::new();
        let mut seen = BTreeSet::new();
        let mut longest = 0;
        while let Some((index, depth)) = pending.pop() {
            if zero(index) {
                continue;
            }
            // Shared arithmetic would inhibit accumulating instruction selection.
            if !seen.insert(index) {
                return None;
            }
            match self.cells[index] {
                Cell::Add(a, b) => {
                    pending.push((b, depth + usize::from(!zero(a))));
                    pending.push((a, depth + usize::from(!zero(b))));
                }
                Cell::Mul(a, b) if leaf(a) && leaf(b) => {
                    terms.push(index);
                    longest = longest.max(depth);
                }
                _ => return None,
            }
        }
        let first = terms.len().div_ceil(2);
        // Pay for one extra vector addition only if we cut at least two
        // dependent operations from a multiply/accumulate path.
        if first < 2 || longest < first + 3 {
            return None;
        }

        let mut cells = Vec::with_capacity(self.cells.len());
        let mut indices = vec![None; self.cells.len()];
        for (index, &cell) in self.cells.iter().enumerate() {
            let cell = match cell {
                Cell::Literal(_) | Cell::Load(..) => cell,
                Cell::Mul(a, b) if seen.contains(&index) => Cell::Mul(indices[a]?, indices[b]?),
                Cell::Add(..) if seen.contains(&index) => continue,
                _ => return None,
            };
            indices[index] = Some(cells.len());
            cells.push(cell);
        }
        let mut sum = |group: &[usize]| -> Option<usize> {
            let (&first, rest) = group.split_first()?;
            let mut total = indices[first]?;
            for &term in rest {
                let next = cells.len();
                cells.push(Cell::Add(total, indices[term]?));
                total = next;
            }
            Some(total)
        };
        let left = sum(&terms[..first])?;
        let right = sum(&terms[first..])?;
        let result = cells.len();
        cells.push(Cell::Add(left, right));

        // The unchanged guards already prove all original source operations.
        // Verify the regrouped intermediates over the very same domain.
        fits_signed_lanes(&cells, magnitude).then_some(Self { cells, result })
    }
}
"""
src = src.replace(anchor, anchor + addition)
before = """        Some(Self {
            collection: cursor.collection(),
            first,
            count,
            packing: Packing::plan(count, &axes, packed_bytes, lane),
            lane,
            axes,
            inputs,
            interior: interior.expression,
"""
after = """        let expression = interior.expression;
        let expression = if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            expression.split_product_chain(magnitude).unwrap_or(expression)
        } else {
            expression
        };
        Some(Self {
            collection: cursor.collection(),
            first,
            count,
            packing: Packing::plan(count, &axes, packed_bytes, lane),
            lane,
            axes,
            inputs,
            interior: expression,
"""
assert src.count(before) == 1
src = src.replace(before, after)
pos = src.index("#[test]\nfn packed_banks_fit_only_above_every_unfinished_row")
src = src[:pos] + """#[test]
fn split_product_sums_require_safe_new_intermediates() {
    let chain = |terms: [i64; 8]| {
        let mut cells = vec![Cell::Literal(0), Cell::Literal(1)];
        let mut result = 0;
        for term in terms {
            let factor = cells.len();
            cells.push(Cell::Literal(term));
            let product = cells.len();
            cells.push(Cell::Mul(factor, 1));
            let next = cells.len();
            cells.push(Cell::Add(result, product));
            result = next;
        }
        Expression { cells, result }
    };
    assert!(chain([1, 2, 3, 4, 5, 6, 7, 8]).split_product_chain(1).is_some());
    let cancellation = chain([-1_500_000_000, 1, 1, 1, 1_200_000_000, 1_200_000_000, 1, 1]);
    assert!(fits_signed_lanes(&cancellation.cells, 1));
    assert!(cancellation.split_product_chain(1).is_none());
}

""" + src[pos:]
path.write_text(src)
