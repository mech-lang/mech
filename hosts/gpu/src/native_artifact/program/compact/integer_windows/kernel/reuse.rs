//! Reuse packed input rows across complete window updates.
use super::{Bank, Cell, Extent, Index, Window};
use cranelift_codegen::ir::{
    BlockArg, ConstantData, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::FunctionBuilder;
use std::collections::BTreeMap;

struct Strip {
    input: u32,
    center: i64,
    groups: usize,
    // The first lane relative to the beginning of the preceding row.
    starts: Vec<Option<usize>>,
}

impl Strip {
    fn plan(width: u64, input: u32, center: i64, reads: &[Option<(u32, i64)>]) -> Option<Self> {
        let groups = usize::try_from(width / 8).ok()?;
        // Allow three adjacent rows and nearby taps to use at most twenty
        // SIMD registers. Leave the remainder for masks and intermediate sums.
        if groups == 0 || !width.is_multiple_of(8) || groups > 20 / 3 {
            return None;
        }
        let stride = width as i64;
        center.checked_add(2 * stride - 8)?;
        center.checked_sub(stride)?;
        let starts: Vec<_> = reads
            .iter()
            .map(|&read| {
                let (key, at) = read?;
                let shift = at.checked_sub(center)?;
                (key == input && (-stride..=stride).contains(&shift))
                    .then(|| (shift + stride) as usize)
            })
            .collect();
        let n = width as usize;
        // Each staged row must already be an admitted full-vector load.
        // No halo beyond those rows is touched. A shifted vector can span
        // two staged registers, including at the ends of the current row.
        if ![0, n, 2 * n].iter().all(|&at| starts.contains(&Some(at)))
            || 3 * groups
                + reads
                    .iter()
                    .zip(&starts)
                    .filter(|(r, s)| r.is_some() && s.is_none())
                    .count()
                > 20
        {
            return None;
        }
        Some(Self {
            input,
            center,
            groups,
            starts,
        })
    }

    fn read_row(
        &self,
        bank: &Bank<'_>,
        b: &mut FunctionBuilder<'_>,
        at: Value,
        row: i64,
    ) -> Vec<Value> {
        let mut origins = BTreeMap::new();
        (0..self.groups)
            .map(|i| {
                let offset = self.center + (row * self.groups as i64 + i as i64) * 8;
                bank.narrow(
                    b,
                    self.input,
                    Index::Offset(offset),
                    at,
                    false,
                    &mut origins,
                )
            })
            .collect()
    }

    fn extract(b: &mut FunctionBuilder<'_>, vectors: &[Value], first: usize) -> Value {
        let index = first / 8;
        let bytes = (first % 8) * 2;
        if bytes == 0 {
            return vectors[index];
        }
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let a = b.ins().bitcast(types::I8X16, flags, vectors[index]);
        let c = b.ins().bitcast(types::I8X16, flags, vectors[index + 1]);
        let mask = std::array::from_fn::<_, 16, _>(|i| (bytes + i) as u8);
        let mask = b.func.dfg.immediates.push(ConstantData::from(&mask[..]));
        let value = b.ins().shuffle(a, c, mask);
        b.ins().bitcast(types::I16X8, flags, value)
    }
}

impl Bank<'_> {
    pub(super) fn carried_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        window: &Window,
        rows: &Extent,
        start: Value,
    ) -> Option<Value> {
        let full = self.halfword_sums?.full_row.as_ref()?;
        let columns = &window.axes[0];
        let height = rows.valid.end - rows.valid.start;
        if rows.stride != columns.size || height < 3 {
            return None;
        }
        let Cell::Load(source, Index::Offset(delta)) = self.edge else {
            return None;
        };
        let offsets = self
            .expression
            .cells
            .iter()
            .map(|cell| match *cell {
                Cell::Load(input, Index::Offset(offset)) => Some((input.get(), offset)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let strip = Strip::plan(columns.size, source.get(), delta, &offsets)?;
        // The complete row is emitted straight-line, unlike a long interior.
        // Limit duplication and keep space for the invariant coefficients.
        if self.expression.cells.len() * strip.groups > 128
            || 3 * strip.groups + self.invariants.iter().flatten().count() > 20
        {
            return None;
        }
        let width = columns.size as i64;
        // The first two rows are taps of the first output. A later load
        // has only moved earlier, before more private output stores.
        let above = strip.read_row(self, b, start, -1);
        let current = strip.read_row(self, b, start, 0);
        let head = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(head, types::I64);
        for _ in 0..2 * strip.groups {
            b.append_block_param(head, types::I16X8);
        }
        let args = |at, rows: &[Value]| {
            std::iter::once(at)
                .chain(rows.iter().copied())
                .map(BlockArg::Value)
                .collect::<Vec<_>>()
        };
        let end = b.ins().iadd_imm(start, (height * columns.size) as i64);
        b.ins().jump(head, &args(start, &[above, current].concat()));
        b.switch_to_block(head);
        let mut vectors = b.block_params(head)[1..].to_vec();
        vectors.extend(strip.read_row(self, b, at, 1));
        for group in 0..strip.groups {
            let first = group * 8;
            let position = b.ins().iadd_imm(at, first as i64);
            let loads = strip
                .starts
                .iter()
                .map(|shift| shift.map(|index| Strip::extract(b, &vectors, first + index)))
                .collect::<Vec<_>>();
            self.blended_group(
                b,
                position,
                first as u64,
                &columns.valid,
                full.edge_cell,
                &loads,
            );
        }
        let next = b.ins().iadd_imm(at, width);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins()
            .brif(more, head, &args(next, &vectors[strip.groups..]), done, &[]);
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        Some(end)
    }
}

#[test]
fn complete_row_reuse_proves_every_staged_input_and_shift() {
    for groups in 1..=5 {
        let width = groups * 8i64;
        let center = -43;
        let offsets = [
            -width,
            0,
            width,
            -1,
            1,
            1 - width,
            width - 1,
            -width - 1,
            width + 1,
        ];
        let mut reads = offsets.map(|delta| Some((2, center + delta)));
        let plan = Strip::plan(width as u64, 2, center, &reads).unwrap();
        for (i, &delta) in offsets.iter().enumerate() {
            if delta.abs() > width {
                assert_eq!(plan.starts[i], None);
                continue;
            }
            let start = plan.starts[i].unwrap();
            for lane in 0..width {
                let index = start + lane as usize;
                assert_eq!(index as i64 - width, delta + lane);
                assert!(index < plan.groups * 24);
            }
        }
        for i in 0..3 {
            let old = reads[i].unwrap();
            reads[i] = Some((3, old.1));
            assert!(Strip::plan(width as u64, 2, center, &reads).is_none());
            reads[i] = Some(old);
        }
    }
    assert!(Strip::plan(7, 1, 0, &[Some((1, -7)), Some((1, 0)), Some((1, 7))]).is_none());
    assert!(Strip::plan(64, 1, 0, &[Some((1, -64)), Some((1, 0)), Some((1, 64))]).is_none());
}
