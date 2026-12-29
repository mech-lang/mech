"""Derive a full signed row when its edge is a current stencil operand."""
from pathlib import Path
src=Path('./mech/hosts/gpu/src/native_artifact/program/compact/integer_windows')
p=(src/'proof.rs').read_text()
i=p.index('pub(super) struct HalfwordSums {')
p=p[:i]+'''// An edge copy already present among the shifted operands can use
// the exact sign-extended lane from the same packed load as the interior.
// The extra arithmetic lanes are private and their values are discarded.
pub(super) struct FullRow {
    pub edge_cell: usize,
    left: u64,
    right: u64,
    pub output_offset: Option<u64>,
}

impl FullRow {
    pub(super) fn expanded(&self, scan: &Range<u64>, end: u64) -> Option<Range<u64>> {
        let from = scan.start.checked_sub(self.left)?;
        let to = scan.end.checked_add(self.right)?;
        // Stay within the already admitted input and the individual
        // four-byte bank, including when multiple inputs share storage.
        if to > end || to - from > (scan.end - scan.start).checked_mul(2)? {
            return None;
        }
        Some(from..to)
    }
}

'''+p[i:]
p=p.replace('    pub additions: Vec<bool>,','    pub additions: Vec<bool>,\n    pub full_row: Option<FullRow>,',1)
p=p.replace('            magnitude,\n            additions,','            magnitude,\n            additions,\n            full_row: None,',1)
a=p.index('    pub(super) fn halfword_sums(&self)')
p=p[:a]+'''    fn full_row(&self) -> Option<FullRow> {
        let columns = self.axes.first()?;
        let left = columns.valid.start;
        let right = columns.size.checked_sub(columns.valid.end)?;
        // No additional vector groups. Blend the boundary into lanes
        // which otherwise overlap the previous group or require a tail.
        if !columns.size.is_multiple_of(8)
            || !(1..8).contains(&left.checked_add(right)?)
            || !matches!(self.edge, Cell::Load(_, Index::Offset(_)))
        {
            return None;
        }
        let mut row = FullRow {
            edge_cell: self.interior.cells.iter().position(|&cell| cell == self.edge)?,
            left,
            right,
            output_offset: None,
        };
        let mut bytes = 0;
        for input in &self.inputs {
            if let Some(offset) = input.packed_offset {
                let span = row.expanded(input.scan.as_ref()?, input.end)?;
                let used = (span.end - span.start).checked_mul(2)?.checked_next_multiple_of(16)?;
                bytes = bytes.max(offset.checked_add(used)?);
            }
        }
        if matches!(self.packing, Packing::Output { .. }) {
            // The first packed load is now at the start of the row.
            // Re-prove that even its last row survives earlier stores.
            row.output_offset = Some(output_offset(self.count, &self.axes, bytes, Lane::I16)?);
        }
        Some(row)
    }

'''+p[a:]
s=p.index('        // Keep the same independently allocated scratch')
e=p.index('        let cells = &self.interior.cells;',s)
p=p[:s]+'''        // A failed narrow scan must still have the original word
        // schedule and its full private reservation available.
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || self.lane != Lane::I32
            || self.axes.len() < 3
            || self.packing == Packing::None
        {
            return None;
        }
'''+p[e:]
p=p.replace('        HalfwordSums::prove(cells, self.magnitude)\n','''        let mut sums = HalfwordSums::prove(cells, self.magnitude)?;
        sums.full_row = self.full_row();
        if sums.full_row.is_none()
            && (self.axes[0].valid.end - self.axes[0].valid.start < 8
                || matches!(self.packing, Packing::Output { .. }))
        {
            return None;
        }
        Some(sums)
''',1)
p+='''
#[test]
fn whole_row_lanes_cannot_overrun_inputs_or_the_reserved_bank() {
    let row = FullRow { edge_cell: 0, left: 1, right: 2, output_offset: None };
    assert_eq!(row.expanded(&(1..4), 6), Some(0..6));
    assert_eq!(row.expanded(&(1..4), 5), None);
    assert_eq!(row.expanded(&(0..4), 6), None);
    assert_eq!(row.expanded(&(1..3), 5), None);
    assert_eq!(row.expanded(&(1..u64::MAX), u64::MAX), None);
    let axes = [
        Extent { stride: 1, size: 8, valid: 1..7 },
        Extent { stride: 8, size: 7, valid: 1..6 },
        Extent { stride: 56, size: 5, valid: 1..4 },
    ];
    assert_eq!(output_offset(280, &axes, 1056, Lane::I16), None);
    assert_eq!(output_offset(280, &axes, 528, Lane::I16), Some(1712));
}
'''
Path('masked-window-edges-proof.rs').write_text(p)
p=(src/'kernel.rs').read_text()
i=p.index('    fn row(&self, b:')
p=p[:i]+'''    fn blended_group(
        &self,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        first_column: u64,
        valid: &Range<u64>,
        edge_cell: usize,
    ) {
        use cranelift_codegen::ir::ConstantData;
        let values = self.evaluate::<2>(b, at, false, None);
        let mut output = values[self.expression.result];
        for (half, value) in output.iter_mut().enumerate() {
            let start = first_column + half as u64 * 4;
            let keep = [0, 1, 2, 3].map(|i| valid.contains(&(start + i)));
            if keep.iter().all(|&yes| yes) {
                continue;
            }
            let bytes = keep.into_iter()
                .flat_map(|yes| if yes { [0xff; 4] } else { [0; 4] })
                .collect::<Vec<u8>>();
            let mask = b.func.dfg.constants.insert(ConstantData::from(bytes));
            let mask = b.ins().vconst(types::I32X4, mask);
            *value = b.ins().bitselect(mask, *value, values[edge_cell][half]);
        }
        let destination = address(b, self.output, at);
        self.store_pair(b, destination, output);
    }

'''+p[i:]
a=p.index('        self.edge(b, start, columns.valid.start);',p.index('    fn row(&self, b:'))
p=p[:a]+'''        if let Some(row) = self.halfword_sums.and_then(|sums| sums.full_row.as_ref()) {
            self.blended_group(b, start, 0, &columns.valid, row.edge_cell);
            if columns.size > 8 {
                let second = b.ins().iadd_imm(start, 8);
                let last = chunks(b, second, columns.size - 16, 8, |b, at| {
                    self.group::<2>(b, at, None, false);
                });
                self.blended_group(b, last, columns.size - 8, &columns.valid, row.edge_cell);
            }
            return;
        }
'''+p[a:]
a=p.index('    let mut packed = BTreeMap::new();',p.index('fn emit_window('))
p=p[:a]+'''    let full_row = halfword_sums.and_then(|sums| sums.full_row.as_ref());
    let scratch = match full_row.and_then(|row| row.output_offset) {
        Some(offset) => Some(b.ins().iadd_imm(output, offset as i64)),
        None => scratch,
    };
'''+p[a:]
a=p.index('            let id = input.value.get();',p.index('fn emit_window('))
p=p[:a]+'''            let span = match (full_row, input.packed_offset) {
                (Some(row), Some(_)) => row.expanded(span, input.end).expect("proved complete row"),
                _ => span.clone(),
            };
'''+p[a:]
p=p.replace('scan(b, pointers[&id], span.clone(), magnitude, destination, lane)', 'scan(b, pointers[&id], span, magnitude, destination, lane)')
Path('masked-window-edges-kernel.rs').write_text(p)
