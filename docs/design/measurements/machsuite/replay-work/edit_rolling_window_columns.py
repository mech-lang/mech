"""Carry packed horizontal window vectors across adjacent output groups."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/integer_windows/kernel.rs")
source = path.read_text()


def replace(old, new):
    global source
    assert source.count(old) == 1, old
    source = source.replace(old, new)


replace(
    "    AbiParam, Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC,",
    "    AbiParam, Block, ConstantData, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value,\n"
    "    condcodes::IntCC,",
)
replace("struct Bank<'a> {", """struct ColumnCarry {
    input: u32,
    anchors: Vec<i64>,
    taps: BTreeMap<i64, (usize, u8)>,
}

impl ColumnCarry {
    fn derive(bank: &Bank<'_>, batch: &RowBatch) -> Option<Self> {
        if bank.lane != Lane::I16
            || bank.halfword_sums.is_some()
            || !cfg!(all(target_arch = "aarch64", target_endian = "little"))
        {
            return None;
        }
        let taps = bank
            .expression
            .cells
            .iter()
            .filter_map(|cell| match *cell {
                Cell::Load(input, Index::Offset(delta)) => Some((input.get(), delta)),
                _ => None,
            })
            .collect::<Vec<_>>();
        let &(input, first) = taps.iter().min_by_key(|(_, delta)| delta)?;
        if !bank.packed.contains_key(&input) {
            return None;
        }
        let mut anchors = BTreeMap::new();
        let mut reads = BTreeMap::new();
        for (id, delta) in taps {
            if id != input {
                return None;
            }
            let shift = delta.checked_sub(first)?.rem_euclid(batch.stride);
            if shift >= bank.lane.group() as i64 {
                return None;
            }
            for row in 0..batch.rows as i64 {
                let delta = delta.checked_add(row.checked_mul(batch.stride)?)?;
                let anchor = delta.checked_sub(shift)?;
                let next = anchors.len();
                let index = *anchors.entry(anchor).or_insert(next);
                reads.insert(delta, (index, shift as u8));
            }
        }
        // Each anchor is a real tap. A full group of outputs therefore
        // proves the corresponding anchor vector initialized in the bank.
        if !anchors.keys().all(|offset| reads.contains_key(offset)) {
            return None;
        }
        let mut ordered = vec![0; anchors.len()];
        for (anchor, index) in anchors {
            ordered[index] = anchor;
        }
        Some(Self {
            input,
            anchors: ordered,
            taps: reads,
        })
    }
}

struct Bank<'a> {""")
replace(
    "        previous: Option<(&RowBatch, &[[Value; N]])>,\n",
    "        previous: Option<(&RowBatch, &[[Value; N]])>,\n"
    "        columns: Option<(&BTreeMap<i64, Value>, i64)>,\n",
)
replace(
    """                    Some(self.narrow(b, input.get(), index, at, two_columns, &mut origins))""",
    """                    Some(match columns {
                        Some((vectors, row)) => {
                            let Index::Offset(delta) = index else { unreachable!() };
                            vectors[&(row + delta)]
                        }
                        None => self.narrow(b, input.get(), index, at, two_columns, &mut origins),
                    })""",
)
replace(
    """        batch: Option<&RowBatch>,
        two_columns: bool,
    ) {
        debug_assert!(!two_columns || self.lane == Lane::I32);""",
    """        batch: Option<&RowBatch>,
        two_columns: bool,
        columns: Option<&BTreeMap<i64, Value>>,
    ) {
        debug_assert!(!two_columns || self.lane == Lane::I32);""",
)
replace(
    "            let next = self.evaluate::<N>(b, row_at, two_columns, batch.zip(values.as_deref()));",
    """            let next = self.evaluate::<N>(
                b,
                row_at,
                two_columns,
                batch.zip(values.as_deref()),
                columns.zip(batch.map(|batch| row as i64 * batch.stride)),
            );""",
)
replace("    fn interior(\n", """    fn rolling_columns(
        &self,
        b: &mut FunctionBuilder<'_>,
        start: Value,
        count: u64,
        batch: &RowBatch,
        plan: &ColumnCarry,
    ) -> Value {
        let lanes = self.lane.group();
        let load = |b: &mut FunctionBuilder<'_>, at| {
            let mut origins = BTreeMap::new();
            plan.anchors
                .iter()
                .map(|&delta| {
                    self.narrow(
                        b,
                        plan.input,
                        Index::Offset(delta),
                        at,
                        false,
                        &mut origins,
                    )
                })
                .collect::<Vec<_>>()
        };
        let first = load(b, start);
        let head = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(head, types::I64);
        let prior = (0..first.len())
            .map(|_| b.append_block_param(head, types::I16X8))
            .collect::<Vec<_>>();
        let args = |at, vectors: Vec<Value>| {
            std::iter::once(at).chain(vectors).map(Into::into).collect::<Vec<_>>()
        };
        let end = b.ins().iadd_imm(start, count as i64);
        b.ins().jump(head, &args(start, first));
        b.switch_to_block(head);
        let next = b.ins().iadd_imm(at, lanes as i64);
        let following = load(b, next);
        let flags = MemFlags::new().with_endianness(cranelift_codegen::ir::Endianness::Little);
        let mut columns = BTreeMap::new();
        for (&delta, &(anchor, shift)) in &plan.taps {
            let first = prior[anchor];
            let value = if shift == 0 {
                first
            } else {
                let second = following[anchor];
                let first = b.ins().bitcast(types::I8X16, flags, first);
                let second = b.ins().bitcast(types::I8X16, flags, second);
                let bytes = std::array::from_fn::<_, 16, _>(|i| i as u8 + shift * 2);
                let mask = b.func.dfg.immediates.push(ConstantData::from(&bytes[..]));
                let shifted = b.ins().shuffle(first, second, mask);
                b.ins().bitcast(types::I16X8, flags, shifted)
            };
            columns.insert(delta, value);
        }
        self.group::<2>(b, at, Some(batch), false, Some(&columns));
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(more, head, &args(next, following), done, &[]);
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        end
    }

    fn interior(
""")
replace(
    """        let lanes = self.lane.group();
        let group = |b: &mut FunctionBuilder<'_>, at| match self.lane {
            Lane::I16 => self.group::<2>(b, at, batch, false),
            Lane::I32 => self.group::<1>(b, at, batch, false),
        };""",
    """        let lanes = self.lane.group();
        // Every continuing group may read the following full group
        // proved by its anchor taps. Keep the last full group and any
        // partial tail on the ordinary path.
        let (start, count) = if count >= 3 * lanes
            && let Some(batch) = batch
            && let Some(plan) = ColumnCarry::derive(self, batch)
        {
            let advance = count / lanes * lanes - lanes;
            (self.rolling_columns(b, start, advance, batch, &plan), count - advance)
        } else {
            (start, count)
        };
        let group = |b: &mut FunctionBuilder<'_>, at| match self.lane {
            Lane::I16 => self.group::<2>(b, at, batch, false, None),
            Lane::I32 => self.group::<1>(b, at, batch, false, None),
        };""",
)
replace("            self.group::<1>(b, tail, batch, true);", "            self.group::<1>(b, tail, batch, true, None);")
path.write_text(source)
