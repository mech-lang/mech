from pathlib import Path
import difflib

root = Path('./mech')
compact = Path('hosts/gpu/src/native_artifact/program/compact')
fold = compact / 'private_indexed_runs/ordered_float_fold'
changes = {}

def edit(path, *pairs):
    before = (root / path).read_text()
    after = before
    for old, new in pairs:
        assert after.count(old) == 1, (str(path), old[:80], after.count(old))
        after = after.replace(old, new)
    changes[path] = before, after

edit(fold / 'paired/conditional.rs',
    ('''        let guard = Guard::prove(fold)?;
        let unchanged''',
     '''        let guard = Self::independent(fold)?;
        Some(Self {
            guard,
            rows: OrderedRows::new(b),
            join: fold.comparison_join?,
        })
    }

    pub(in super::super) fn supports_rebased_cursor(fold: &'a Kernel) -> bool {
        Self::independent(fold).is_some()
    }

    fn independent(fold: &'a Kernel) -> Option<Guard<'a>> {
        let guard = Guard::prove(fold)?;
        let unchanged'''),
    ('''                    .any(|word| matches!(word, Word::Carrier(_)))''',
     '''                    .any(|word| matches!(word, Word::Carrier(_)))'''),
    ('''        Some(Self {
            guard,
            rows: OrderedRows::new(b),
            join: fold.comparison_join?,
        })
    }

    pub(in super::super) fn pack''',
     '''        Some(guard)
    }

    pub(in super::super) fn pack'''),
    ('''        Self::independent(fold).is_some()''',
     '''        Self::independent(fold).is_some() && fold.prefix.iter().all(|test| {
            test.inputs.iter().all(|word| {
                matches!(
                    word, Word::FoldCell(_) | Word::FoldExternal(_) | Word::Bits(_) | Word::FoldExpression(_)
                )
            })
        })'''))
edit(fold / 'ranges/clipped.rs',
    ('''    pub(super) fn schedule_key''',
     '''    pub(super) fn recorded_width(&self) -> Option<u64> {
        self.counted.as_ref().map(|range| range.width)
    }

    pub(super) fn schedule_key'''))
edit(fold / 'fixed_inputs.rs',
    ('''        if let Some(outer) = &mut self.outer {
            outer.admit_schedule(b, words, &self.streams, &self.reads);
        }''',
     '''        let rebase_cursor = super::paired::PackedRange::supports_rebased_cursor(self);
        if let Some(outer) = &mut self.outer {
            outer.admit_schedule(b, words, &self.streams, &self.reads, rebase_cursor);
        }'''))
edit(fold / 'ranges.rs',
    ('''        reads: &[Read],
    ) {
        if let Some(plan)''',
     '''        reads: &[Read],
        rebase_cursor: bool,
    ) {
        if let Some(plan)'''),
    ('''            plan.admit(b, words, grid, &self.tables, streams, reads);''',
     '''            plan.admit(b, words, grid, &self.tables, streams, reads, rebase_cursor);'''),
    ('''    pub(super) fn emit(
        &self,''',
     '''    pub(super) fn packed_span_bytes(&self) -> Option<u32> {
        self.schedule.as_ref()?.packed_span_bytes()
    }

    pub(super) fn emit(
        &self,'''))
edit(compact / 'private_indexed_runs/ordered_float_fold.rs',
    ('''    pub(super) fn outer_trip_limit(&self) -> Option<u64> {''',
     '''    pub(super) fn packed_span_bytes(&self) -> Option<u32> {
        self.outer.as_ref()?.packed_span_bytes()
    }

    pub(super) fn outer_trip_limit(&self) -> Option<u64> {'''))
edit(compact / 'private_indexed_runs.rs',
    ('''                    "ordered_range_schedule_capacity":fold.schedule_capacity(),''',
     '''                    "ordered_range_schedule_capacity":fold.schedule_capacity(),
                    "packed_neighbor_span_bytes":fold.packed_span_bytes(),'''))
edit(fold / 'ranges/schedule.rs',
    ('''//! Reuse a compact ordered list of admitted ranges across nested folds.
use super::*;''',
     '''//! Reuse a compact ordered list of admitted ranges across nested folds.
mod packed;

use super::*;'''),
    ('''    tables: BTreeMap<u32, (Value, Value)>,
}''',
     '''    tables: BTreeMap<u32, (Value, Value)>,
    packed: Option<packed::Span>,
}'''),
    ('''    pub(super) fn admit(''',
     '''    pub(super) fn packed_span_bytes(&self) -> Option<u32> {
        self.cache.as_ref()?.packed.as_ref().map(packed::Span::bytes)
    }

    pub(super) fn admit('''),
    ('''        reads: &[Read],
    ) {''',
     '''        reads: &[Read],
        rebase_cursor: bool,
    ) {'''),
    ('''        self.cache = Some(Cache {
            slot,''',
     '''        let packed = rebase_cursor.then(|| {
            let max_members = grid.recorded_width()?.checked_mul(u64::from(self.capacity))?;
            packed::Span::reserve(b, max_members, reads)
        }).flatten();
        self.cache = Some(Cache {
            slot,
            packed,'''),
    ('''        let pointers = cache
            .streams''',
     '''        let pointers = cache
            .streams'''),
    ('''        let (records, count) = cache.prepare(b, grid, &params, first, ordinary);''',
     '''        let (records, count, pointers) = cache.prepare(b, grid, &params, first, ordinary, pointers);'''),
    ('''        ordinary: Block,
    ) -> (Value, Value) {
        let count''',
     '''        ordinary: Block,
        pointers: BTreeMap<u32, Value>,
    ) -> (Value, Value, BTreeMap<u32, Value>) {
        let count'''),
    ('''        b.append_block_param(ready, types::I64);
        b.ins().brif(hit, ready, &[count.into()], build, &[]);''',
     '''        b.append_block_param(ready, types::I64);
        let mut hit_args = vec![count.into()];
        if self.packed.is_some() {
            b.append_block_param(ready, types::I8);
            hit_args.push(b.ins().iconst(types::I8, 1).into());
        }
        b.ins().brif(hit, ready, &hit_args, build, &[]);'''),
    ('''        b.ins().stack_store(count, self.slot, 0);
        b.ins().jump(ready, &[count.into()]);
        b.switch_to_block(ready);
        b.seal_block(ready);
        (records, b.block_params(ready)[0])''',
     '''        b.ins().stack_store(count, self.slot, 0);
        let mut build_args = vec![count.into()];
        if let Some(packed) = &self.packed {
            packed.reset(b);
            build_args.push(b.ins().iconst(types::I8, 0).into());
        }
        b.ins().jump(ready, &build_args);
        b.switch_to_block(ready);
        b.seal_block(ready);
        let count = b.block_params(ready)[0];
        if let Some(packed) = &self.packed {
            let reused = b.block_params(ready)[1];
            return packed.choose(b, records, count, reused, pointers);
        }
        (records, count, pointers)'''))

changes[fold / 'ranges/schedule/packed.rs'] = '', '''//! Stage the initialized neighbor members of a reused schedule in order.
use super::*;
use std::collections::BTreeSet;

// Keep this optional work within a small invocation stack footprint. The
// record footprint derives from the counted range width and clipped volume.
const MAX_STACK_BYTES: u32 = 8 * 1024;
const HEADER_BYTES: u32 = 16;

pub(super) struct Span {
    slot: StackSlot,
    sources: Vec<u32>,
    stream_bytes: u32,
}

impl Span {
    pub(super) fn reserve(
        b: &mut FunctionBuilder<'_>,
        max_members: u64,
        reads: &[Read],
    ) -> Option<Self> {
        let stream_bytes = u32::try_from(max_members.checked_mul(8)?).ok()?;
        let sources = reads
            .iter()
            .filter(|read| read.address == Address::Cursor)
            .map(|read| read.source.get())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let bytes = stream_bytes.checked_mul(sources.len() as u32)?.checked_add(HEADER_BYTES)?;
        let reserved = b.func.sized_stack_slots.values().try_fold(bytes, |total, slot| {
            total.checked_add(slot.size)
        })?;
        if reserved > MAX_STACK_BYTES {
            return None;
        }
        let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
        let span = Self { slot, sources, stream_bytes };
        let start = b.ins().iconst(types::I64, 1);
        b.ins().stack_store(start, slot, 0);
        span.reset(b);
        Some(span)
    }

    pub(super) fn bytes(&self) -> u32 {
        HEADER_BYTES + self.stream_bytes * self.sources.len() as u32
    }

    pub(super) fn reset(&self, b: &mut FunctionBuilder<'_>) {
        let pending = b.ins().iconst(types::I64, 0);
        b.ins().stack_store(pending, self.slot, 8);
    }

    pub(super) fn choose(
        &self,
        b: &mut FunctionBuilder<'_>,
        records: Value,
        count: Value,
        reused: Value,
        mut pointers: BTreeMap<u32, Value>,
    ) -> (Value, Value, BTreeMap<u32, Value>) {
        let probe = b.create_block();
        let check = b.create_block();
        let build = b.create_block();
        let use_pack = b.create_block();
        let plain = b.create_block();
        let ready = b.create_block();
        for _ in 0..2 + self.sources.len() {
            b.append_block_param(ready, types::I64);
        }

        let multiple = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, count, 1);
        let eligible = b.ins().band(reused, multiple);
        b.ins().brif(eligible, probe, &[], plain, &[]);
        b.switch_to_block(probe);
        b.seal_block(probe);
        let state = b.ins().stack_load(types::I64, self.slot, 8);
        let pending = b.ins().icmp_imm(IntCC::Equal, state, 0);
        b.ins().brif(pending, build, &[], check, &[]);
        b.switch_to_block(check);
        b.seal_block(check);
        let complete = b.ins().icmp_imm(IntCC::NotEqual, state, -1);
        b.ins().brif(complete, use_pack, &[], plain, &[]);

        b.switch_to_block(build);
        b.seal_block(build);
        let spans = self.sources.iter().enumerate().map(|(i, source)| {
            let input = pointers[source];
            let offset = HEADER_BYTES + i as u32 * self.stream_bytes;
            let output = b.ins().stack_addr(types::I64, self.slot, offset as i32);
            (input, output)
        }).collect::<Vec<_>>();
        self.build(b, records, count, &spans, plain);
        b.ins().jump(use_pack, &[]);

        b.switch_to_block(use_pack);
        b.seal_block(use_pack);
        let base = b.ins().stack_addr(types::I64, self.slot, 0);
        let one = b.ins().iconst(types::I64, 1);
        let mut selected = vec![base.into(), one.into()];
        selected.extend(self.sources.iter().enumerate().map(|(i, _)| {
            let offset = HEADER_BYTES + i as u32 * self.stream_bytes;
            b.ins().stack_addr(types::I64, self.slot, offset as i32).into()
        }));
        b.ins().jump(ready, &selected);

        b.switch_to_block(plain);
        b.seal_block(plain);
        let mut original = vec![records.into(), count.into()];
        original.extend(self.sources.iter().map(|source| BlockArg::Value(pointers[source])));
        b.ins().jump(ready, &original);
        b.switch_to_block(ready);
        b.seal_block(ready);
        let values = b.block_params(ready);
        for (&source, &value) in self.sources.iter().zip(&values[2..]) {
            pointers.insert(source, value);
        }
        (values[0], values[1], pointers)
    }

    fn build(
        &self,
        b: &mut FunctionBuilder<'_>,
        records: Value,
        count: Value,
        streams: &[(Value, Value)],
        too_wide: Block,
    ) {
        // Decline this schedule once if it exceeds scratch capacity. The
        // original records and source inputs remain available for every visit.
        let invalid = b.ins().iconst(types::I64, -1);
        b.ins().stack_store(invalid, self.slot, 8);
        let bytes = b.ins().ishl_imm(count, 4);
        let end = b.ins().iadd(records, bytes);
        let head = b.create_block();
        let record = b.append_block_param(head, types::I64);
        let initialized = b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(head, &[records.into(), zero.into()]);
        b.switch_to_block(head);
        let flags = MemFlags::new();
        let start = b.ins().load(types::I64, flags, record, 0);
        let stop = b.ins().load(types::I64, flags, record, 8);
        let members = b.ins().isub(stop, start);
        let length = b.ins().ishl_imm(members, 3);
        // A checked source span is at most isize::MAX bytes. Adding a
        // bounded stack offset cannot wrap the unsigned byte count.
        let total = b.ins().iadd(initialized, length);
        let fits = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, total, i64::from(self.stream_bytes));
        require(b, fits, too_wide);
        let start = b.ins().iadd_imm(start, -1);
        let byte = b.ins().ishl_imm(start, 3);
        copy(b, streams, byte, initialized, length);
        let next = b.ins().iadd_imm(record, 16);
        let more = b.ins().icmp(IntCC::NotEqual, next, end);
        let done = b.create_block();
        b.ins().brif(more, head, &[next.into(), total.into()], done, &[]);
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        let members = b.ins().ushr_imm(total, 3);
        let stop = b.ins().iadd_imm(members, 1);
        b.ins().stack_store(stop, self.slot, 8);
    }
}

fn copy(
    b: &mut FunctionBuilder<'_>,
    streams: &[(Value, Value)],
    source: Value,
    destination: Value,
    length: Value,
) {
    let paired = b.create_block();
    let tail = b.create_block();
    let done = b.create_block();
    let at = b.append_block_param(paired, types::I64);
    let last = b.append_block_param(tail, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    let rounded = b.ins().band_imm(length, -16);
    b.ins().brif(rounded, paired, &[zero.into()], tail, &[zero.into()]);
    b.switch_to_block(paired);
    let flags = MemFlags::new();
    for &(from, into) in streams {
        let from = b.ins().iadd(from, source);
        let from = b.ins().iadd(from, at);
        let to = b.ins().iadd(into, destination);
        let to = b.ins().iadd(to, at);
        let bits = b.ins().load(types::I8X16, flags, from, 0);
        b.ins().store(flags, bits, to, 0);
    }
    let next = b.ins().iadd_imm(at, 16);
    let more = b.ins().icmp(IntCC::NotEqual, next, rounded);
    b.ins().brif(more, paired, &[next.into()], tail, &[next.into()]);
    b.seal_block(paired);
    b.switch_to_block(tail);
    b.seal_block(tail);
    let final_cell = b.create_block();
    let odd = b.ins().icmp(IntCC::NotEqual, last, length);
    b.ins().brif(odd, final_cell, &[], done, &[]);
    b.switch_to_block(final_cell);
    b.seal_block(final_cell);
    for &(from, into) in streams {
        let from = b.ins().iadd(from, source);
        let from = b.ins().iadd(from, last);
        let to = b.ins().iadd(into, destination);
        let to = b.ins().iadd(to, last);
        let bits = b.ins().load(types::I64, flags, from, 0);
        b.ins().store(flags, bits, to, 0);
    }
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.seal_block(done);
}
'''

patch = []
for path, (old, new) in changes.items():
    if not old:
        patch += [f'diff --git a/{path} b/{path}\n', 'new file mode 100644\n']
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True),
                                     f'a/{path}' if old else '/dev/null', f'b/{path}'))
Path('packed-neighbor-spans-unformatted.patch').write_text(''.join(patch))
