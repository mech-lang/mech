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

ranges = (root / (fold / 'ranges.rs')).read_text()
advance_begin = ranges.index('        // Every interval is either')
advance_end = ranges.index('        let sums = match &packed', advance_begin)
advance = ranges[advance_begin:advance_end]
finish_begin = advance_end
finish_end = ranges.index('        // Replay checked scalar failures', finish_begin)
finish = ranges[finish_begin:finish_end]
edit(fold / 'ranges.rs',
    ('mod clipped;\n', 'mod clipped;\nmod schedule;\n'),
    ('    grid: Option<clipped::Grid>,\n', '    grid: Option<clipped::Grid>,\n    schedule: Option<schedule::Plan>,\n'),
    ('        Some(Self {\n            grid,',
     '''        let schedule = grid.as_ref().and_then(|grid| {
            schedule::Plan::prove(analysis, tail, grid, arrays, &tables)
        });
        Some(Self {
            grid,
            schedule,'''),
    ('''    let length = words.read(b, slot + 1);
    let bounded''',
     '''    let (data, length, valid) = stream_validation(b, words, slot);
    require(b, valid, ordinary);
    (data, length)
}

fn stream_validation(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    slot: usize,
) -> (Value, Value, Value) {
    let length = words.read(b, slot + 1);
    let bounded'''),
    ('''    require(b, valid, ordinary);
    (view.data, length)''', '''    (view.data, length, valid)'''),
    ('''    pub(super) fn emit(
        &self,''',
     '''    pub(super) fn admit_schedule(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        streams: &BTreeMap<u32, usize>,
        reads: &[Read],
    ) {
        if let Some(plan) = &mut self.schedule {
            let grid = self.grid.as_ref().expect("counted schedule");
            plan.admit(b, words, grid, &self.tables, streams, reads);
        }
    }

    pub(super) fn schedule_capacity(&self) -> Option<u32> {
        self.schedule.as_ref().map(schedule::Plan::capacity)
    }

    pub(super) fn emit(
        &self,'''),
    ('''        let flags = MemFlags::new();
        let ordinary''',
     '''        if let Some(plan) = &self.schedule {
            return plan.emit(self, fold, run, b, words);
        }
        let flags = MemFlags::new();
        let ordinary'''),
    (advance, '''        advance_coordinates(b, head, self.grid.as_ref(), &spans, coordinates, &sums);
'''),
    (finish, '''        self.publish(b, words, fold, run, &packed, sums, last);
        b.ins().jump(ordinary, &[]);
'''),
    ('''        b.seal_block(ordinary);
    }
}
''', '''        b.seal_block(ordinary);
    }

    fn publish(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        fold: &Kernel,
        run: &Run,
        packed: &Option<paired::PackedRange>,
        sums: Vec<Value>,
        last: Value,
    ) {
        let flags = MemFlags::new();
''' + finish.replace('match &packed', 'match packed').replace('        b.ins().jump(ordinary, &[]);\n', '') + '''    }
}

fn advance_coordinates(
    b: &mut FunctionBuilder<'_>,
    head: Block,
    grid: Option<&clipped::Grid>,
    spans: &[(Value, Value)],
    coordinates: &[Value],
    sums: &[Value],
) {
''' + '\n'.join(line[4:] for line in advance.replace('self.grid.as_ref().map_or', 'grid.map_or').splitlines()) + '''
}
'''))
edit(fold / 'ranges/clipped.rs',
    ('''        if let Some(proof) = &self.counted {
            let length = tables[&proof.table].1;''', '''        if let Some(valid) = self.counts_valid(b, tables, bound) {
            require(b, valid, ordinary);
        }
    }

    pub(super) fn counts_valid(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        bound: Value,
    ) -> Option<Value> {
        let proof = self.counted.as_ref()?;
        let length = tables[&proof.table].1;'''),
    ('''            let valid = b.ins().band(readable, starts);
            require(b, valid, ordinary);
        }
    }

    pub(super) fn produce(''',
     '''        Some(b.ins().band(readable, starts))
    }

    pub(super) fn schedule_capacity(&self) -> Option<u32> {
        self.counted.as_ref()?;
        let capacity = self.axes.iter().try_fold(1u64, |volume, axis| {
            volume.checked_mul(axis.width.min(axis.allowed.end - axis.allowed.start))
        })?;
        (capacity <= 32).then_some(capacity as u32)
    }

    pub(super) fn schedule_key(&self, params: &BTreeMap<u32, Value>) -> Vec<Value> {
        self.axes.iter().map(|axis| params[&axis.base]).collect()
    }

    pub(super) fn produce('''),
    ('''        let Some(proof) = &self.counted else {
            env.emit''','''        if self.counted.is_none() {
            env.emit'''),
    ('''        };
        // Each digit already includes its scale and has a zero origin.''',
     '''        }
        let (bounds, nonempty) = self.counted_range(b, &env.tables, coordinates, bound, ordinary);
        (bounds, Some(nonempty))
    }

    pub(super) fn counted_range(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        coordinates: &[Value],
        bound: Value,
        ordinary: Block,
    ) -> ([Value; 2], Value) {
        let proof = self.counted.as_ref().expect("counted schedule");
        // Each digit already includes its scale and has a zero origin.'''),
    ('        let ptr = env.tables[&proof.table].0;', '        let ptr = tables[&proof.table].0;'),
    ('        ([start, end], Some(nonempty))', '        ([start, end], nonempty)'))
edit(fold / 'fixed_inputs.rs', (
    '''        let Some((last_ordinal, extents)) = self.fixed_rows(plan, flow) else {''',
    '''        if let Some(outer) = &mut self.outer {
            outer.admit_schedule(b, words, &self.streams, &self.reads);
        }
        let Some((last_ordinal, extents)) = self.fixed_rows(plan, flow) else {'''))
edit(compact / 'private_indexed_runs/ordered_float_fold.rs', (
    '''    pub(super) fn outer_trip_limit(&self) -> Option<u64> {''',
    '''    pub(super) fn schedule_capacity(&self) -> Option<u32> {
        self.outer.as_ref().and_then(|outer| outer.schedule_capacity())
    }

    pub(super) fn outer_trip_limit(&self) -> Option<u64> {'''))
edit(compact / 'private_indexed_runs.rs', (
    '''                    "clipped_rank":fold.clipped_rank(),
                    "direct_comparisons"''',
    '''                    "clipped_rank":fold.clipped_rank(),
                    "ordered_range_schedule_capacity":fold.schedule_capacity(),
                    "direct_comparisons"'''))

changes[fold / 'ranges/schedule.rs'] = '', '''//! Reuse a compact ordered list of admitted ranges across nested folds.
use super::*;
use cranelift_codegen::ir::{StackSlot, StackSlotData, StackSlotKind};

pub(super) struct Plan {
    capacity: u32,
    owner_slots: Vec<usize>,
    cache: Option<Cache>,
}

struct Cache {
    slot: StackSlot,
    reusable: Value,
    valid: Value,
    bound: Value,
    streams: BTreeMap<u32, (Value, Value)>,
    tables: BTreeMap<u32, (Value, Value)>,
}

impl Plan {
    pub(super) fn prove(
        analysis: &Analysis<'_>,
        tail: &Tail,
        grid: &clipped::Grid,
        arrays: &[SourceValue],
        tables: &[SourceValue],
    ) -> Option<Self> {
        tail.parent()?;
        let capacity = grid.schedule_capacity()?;
        // Direct input descriptors are unchanged along every source edge,
        // including paths that resume checked execution.
        for value in arrays.iter().chain(tables) {
            let value = value.get();
            if !analysis.flow.inputs.contains(&value)
                || analysis.flow.defs.iter().any(|defs| defs.contains(&value))
            {
                return None;
            }
        }
        let mut owner_slots = Vec::new();
        for &value in &analysis.flow.inputs {
            let base = analysis.layout.slot(value);
            owner_slots.extend(analysis.layout.ty(value).owners.iter().map(|i| base + i));
        }
        Some(Self { capacity, owner_slots, cache: None })
    }

    pub(super) fn capacity(&self) -> u32 {
        self.capacity
    }

    pub(super) fn admit(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        grid: &clipped::Grid,
        tables: &BTreeMap<u32, usize>,
        streams: &BTreeMap<u32, usize>,
        reads: &[Read],
    ) {
        // Reuse payload-derived bounds only for all-borrowed calls. A
        // borrowed backing remains read-only even through an aliased input.
        let mut owner = b.ins().iconst(types::I64, 0);
        for &slot in &self.owner_slots {
            let input = words.read(b, slot);
            owner = b.ins().bor(owner, input);
        }
        let reusable = b.ins().icmp_imm(IntCC::Equal, owner, 0);
        let mut valid = b.ins().iconst(types::I8, 1);
        let mut stream = |(&source, &slot)| {
            let (data, length, check) = stream_validation(b, words, slot);
            valid = b.ins().band(valid, check);
            (source, (data, length))
        };
        let tables: BTreeMap<_, _> = tables.iter().map(&mut stream).collect();
        let streams: BTreeMap<_, _> = streams.iter().map(stream).collect();
        let bound = reads.iter()
            .filter(|read| read.address == Address::Cursor)
            .map(|read| streams[&read.source.get()].1)
            .reduce(|a, c| b.ins().umin(a, c))
            .expect("cursor stream");
        let counts = grid.counts_valid(b, &tables, bound).expect("counted schedule");
        let valid = b.ins().band(valid, counts);
        let bytes = Cache::records_offset(grid.rank()) as u32 + 16 * self.capacity;
        let slot = b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
        let invalid = b.ins().iconst(types::I64, -1);
        b.ins().stack_store(invalid, slot, 0);
        let zero = b.ins().iconst(types::I64, 0);
        for axis in 0..grid.rank() {
            b.ins().stack_store(zero, slot, Cache::key_offset(axis));
        }
        self.cache = Some(Cache { slot, reusable, valid, bound, streams, tables });
    }

    pub(super) fn emit(
        &self,
        plan: &super::Plan,
        fold: &Kernel,
        run: &Run,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
    ) {
        let cache = self.cache.as_ref().expect("prepared schedule");
        let grid = plan.grid.as_ref().expect("counted schedule");
        let ordinary = b.create_block();
        let first = words.read(b, run.cursor);
        let tag = words.read(b, fold.base);
        let matching = b.ins().icmp_imm(IntCC::Equal, tag, plan.tag as i64);
        let at_start = b.ins().icmp_imm(IntCC::Equal, first, 0);
        let starting = b.ins().band(matching, at_start);
        let valid = b.ins().band(starting, cache.valid);
        require(b, valid, ordinary);

        let pointers = cache.streams.iter().map(|(&source, &(data, _))| (source, data)).collect();
        let fixed = fold.reads.iter().map(|read| {
            let index = read.fixed()?.emit(b, words, fold);
            let (data, length) = cache.streams[&read.source.get()];
            let at = b.ins().iadd_imm(index, -1);
            let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
            require(b, valid, ordinary);
            Some(cell_pointer(b, data, index))
        }).collect::<Vec<_>>();
        let params = plan.captures.iter().map(|(&v, &slot)| (v, words.read(b, slot))).collect();
        let (records, count) = cache.prepare(b, grid, &params, first, ordinary);
        let packed = paired::PackedRange::prove(b, fold);
        let flags = MemFlags::new();
        let seed = plan.lanes.iter().map(|&slot| {
            let bits = words.read(b, fold.base + slot);
            b.ins().bitcast(types::F64, flags, bits)
        }).collect::<Vec<_>>();
        let seed = match &packed {
            Some(packed) => packed.pack(b, &seed),
            None => seed,
        };

        let start = b.create_block();
        let head = b.create_block();
        let done = b.create_block();
        b.append_block_param(head, types::I64);
        for &value in &seed {
            let ty = b.func.dfg.value_type(value);
            b.append_block_param(head, ty);
            b.append_block_param(done, ty);
        }
        let args = seed.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        b.ins().brif(nonempty, start, &[], done, &args);
        b.switch_to_block(start);
        b.seal_block(start);
        let stable = fixed.into_iter().map(|address| {
            address.map(|ptr| b.ins().load(types::I64, flags, ptr, 0))
        }).collect();
        let external = fold.captures.iter().map(|(&v, &slot)| (v, words.read(b, slot))).collect();
        let inputs = Inputs { pointers, stable, external, keys: None, key_limit: None };
        let end = b.ins().ishl_imm(count, 4);
        let end = b.ins().iadd(records, end);
        let mut initial = vec![records.into()];
        initial.extend(args);
        b.ins().jump(head, &initial);

        b.switch_to_block(head);
        let args = b.block_params(head).to_vec();
        let (record, carried) = (args[0], &args[1..]);
        let start = b.ins().load(types::I64, flags, record, 0);
        let stop = b.ins().load(types::I64, flags, record, 8);
        let sums = match &packed {
            Some(packed) => packed.reduce(fold, b, start..stop, carried, &inputs),
            None => fold.reduce_range(b, start, stop, carried, &inputs, ordinary),
        };
        let next = b.ins().iadd_imm(record, 16);
        let more = b.ins().icmp(IntCC::NotEqual, next, end);
        let sums = sums.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
        let mut advanced = vec![next.into()];
        advanced.extend_from_slice(&sums);
        b.ins().brif(more, head, &advanced, done, &sums);
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        let sums = b.block_params(done).to_vec();
        let last = b.ins().iconst(types::I64, plan.end as i64);
        plan.publish(b, words, fold, run, &packed, sums, last);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

impl Cache {
    fn key_offset(axis: usize) -> i32 {
        (1 + axis as i32) * 8
    }

    fn records_offset(rank: usize) -> i32 {
        Self::key_offset(rank)
    }

    fn prepare(
        &self,
        b: &mut FunctionBuilder<'_>,
        grid: &clipped::Grid,
        params: &BTreeMap<u32, Value>,
        first: Value,
        ordinary: Block,
    ) -> (Value, Value) {
        let count = b.ins().stack_load(types::I64, self.slot, 0);
        let known = b.ins().icmp_imm(IntCC::NotEqual, count, -1);
        let mut hit = b.ins().band(self.reusable, known);
        let key = grid.schedule_key(params);
        for (axis, &key) in key.iter().enumerate() {
            let prior = b.ins().stack_load(types::I64, self.slot, Self::key_offset(axis));
            let same = b.ins().icmp(IntCC::Equal, key, prior);
            hit = b.ins().band(hit, same);
        }
        let records = b.ins().stack_addr(types::I64, self.slot, Self::records_offset(grid.rank()));
        let build = b.create_block();
        let ready = b.create_block();
        b.append_block_param(ready, types::I64);
        b.ins().brif(hit, ready, &[count.into()], build, &[]);
        b.switch_to_block(build);
        b.seal_block(build);
        // A failed rebuild leaves the source state and the cache invalid.
        let invalid = b.ins().iconst(types::I64, -1);
        b.ins().stack_store(invalid, self.slot, 0);
        let spans = grid.intervals(b, params, first, ordinary);
        let head = b.create_block();
        let advance = b.create_block();
        let mut seed = Vec::new();
        for &(start, _) in &spans {
            seed.push(BlockArg::Value(start));
            b.append_block_param(head, types::I64);
        }
        b.append_block_param(head, types::I64);
        b.append_block_param(advance, types::I64);
        seed.push(b.ins().iconst(types::I64, 0).into());
        b.ins().jump(head, &seed);
        b.switch_to_block(head);
        let args = b.block_params(head).to_vec();
        let (coordinates, index) = args.split_at(spans.len());
        let index = index[0];
        let ([start, end], nonempty) = grid.counted_range(b, &self.tables, coordinates, self.bound, ordinary);
        let record = b.create_block();
        b.ins().brif(nonempty, record, &[], advance, &[index.into()]);
        b.switch_to_block(record);
        b.seal_block(record);
        // The clipped products bound all records and visit in source order.
        let offset = b.ins().ishl_imm(index, 4);
        let address = b.ins().iadd(records, offset);
        b.ins().store(MemFlags::new(), start, address, 0);
        b.ins().store(MemFlags::new(), end, address, 8);
        let next = b.ins().iadd_imm(index, 1);
        b.ins().jump(advance, &[next.into()]);
        b.switch_to_block(advance);
        b.seal_block(advance);
        let count = b.block_params(advance)[0];
        advance_coordinates(b, head, Some(grid), &spans, coordinates, &[count]);
        for (axis, key) in key.into_iter().enumerate() {
            b.ins().stack_store(key, self.slot, Self::key_offset(axis));
        }
        b.ins().stack_store(count, self.slot, 0);
        b.ins().jump(ready, &[count.into()]);
        b.switch_to_block(ready);
        b.seal_block(ready);
        (records, b.block_params(ready)[0])
    }
}
'''

patch = []
for path, (old, new) in changes.items():
    if not old:
        patch += [f'diff --git a/{path} b/{path}\n', 'new file mode 100644\n']
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True),
        new.splitlines(keepends=True), f'a/{path}' if old else '/dev/null', f'b/{path}'))
Path('clipped-range-schedule-unformatted.patch').write_text(''.join(patch))
