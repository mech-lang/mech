from pathlib import Path

p = Path('hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs')
s = p.read_text()

def replace(a,b):
    global s
    if s.count(a)!=1:
        raise SystemExit(f'expected one edit anchor for {a!r}, found {s.count(a)}')
    s=s.replace(a,b,1)

replace('use std::collections::BTreeMap;', 'use std::collections::{BTreeMap, BTreeSet};')
replace("""    fn plan(stride: i64, offsets: &[Option<(u32, i64)>], invariants: usize) -> Option<Self> {""", """    fn plan(
        stride: i64,
        offsets: &[Option<(u32, i64)>],
        invariants: usize,
        row_limit: usize,
    ) -> Option<Self> {""")
replace("""        if shared < 2 || shared * 2 < reads.len() || 2 * reads.len() - shared + invariants > 24 {
            return None;
        }
        // Each extra row brings only the previously unseen offsets. Keep
        // the same vector budget and limit duplication of the expression.
        let rows = if 3 * reads.len() - 2 * shared + invariants <= 24 {
            3
        } else {
            2
        };
        Some(Self {
            stride,
            rows,
            from_previous,
        })""", """        if shared < 2 || shared * 2 < reads.len() {
            return None;
        }
        // Each additional row brings only offsets that cannot be shared.
        // Stop at the largest group that fits the same register budget.
        let rows = (2..=row_limit).rev().find(|&rows| {
            reads.len() + (rows - 1) * (reads.len() - shared) + invariants <= 24
        })?;
        Some(Self {
            stride,
            rows: rows as u64,
            from_previous,
        })""")
replace("""        let invariants = self
            .invariants
            .iter()
            .zip(used)
            .filter(|(value, live)| value.is_some() && *live)
            .count();
        let mut batch = RowBatch::plan(rows.stride as i64, &offsets, invariants)?;
        if batch.bulk_rows(rows.valid.end - rows.valid.start, window.packing) == 0 {
            batch.rows = 2;
        }
        Some(batch)""", """        let mut coefficient_vectors = BTreeSet::new();
        let mut broadcasts = 0;
        for (invariant, live) in self.invariants.iter().zip(used) {
            if !live {
                continue;
            }
            match invariant {
                Some(Invariant::Indexed { vector, .. }) => {
                    coefficient_vectors.insert(*vector);
                }
                Some(Invariant::Broadcast(_)) => broadcasts += 1,
                None => {}
            }
        }
        // Use the freed registers for more shared rows, with a code-size
        // cap on the unrolled body. The published-buffer packing proof
        // reserves rows - 2 trailing rows for each proposed batch.
        let cap = if coefficient_vectors.is_empty() { 3 } else { 5 };
        let height = rows.valid.end - rows.valid.start;
        let fit = match window.packing {
            Packing::Output { .. } => height.saturating_add(2) / 2,
            _ => height,
        };
        RowBatch::plan(
            rows.stride as i64,
            &offsets,
            broadcasts + coefficient_vectors.len(),
            cap.min(fit) as usize,
        )""")
replace("""    if window.lane == Lane::I16 {
        let coefficients""", """    if window.lane == Lane::I16
        && module.isa().flags().regalloc_algorithm()
            == cranelift_codegen::settings::RegallocAlgorithm::Backtracking
    {
        let coefficients""")
for a in ('11, &offsets, 4', '11, &offsets, 13', '12, &offsets, 4', '11, &offsets, 16', '11, &at_limit, 4'):
    replace(f'RowBatch::plan({a})', f'RowBatch::plan({a}, 3)')
replace("""    for height in 2..=64 {
        let bulk = batch.bulk_rows(height, Packing::Output { offset: 0 });
        let base = height + 2;
        for row in (0..bulk).step_by(batch.rows as usize) {
            assert!(2 * (row + batch.rows) <= base + row);
        }
        for row in bulk..height {
            assert!(2 * (row + 1) <= base + row);
        }
    }""", """    for group in 2..=5 {
        let batch = RowBatch::plan(11, &offsets, 2, group).unwrap();
        assert_eq!(batch.rows, group as u64);
        for height in 2..=64 {
            let bulk = batch.bulk_rows(height, Packing::Output { offset: 0 });
            let base = height + 2;
            for row in (0..bulk).step_by(batch.rows as usize) {
                assert!(2 * (row + batch.rows) <= base + row);
            }
            for row in bulk..height {
                assert!(2 * (row + 1) <= base + row);
            }
        }
    }""")
p.write_text(s)
