//! Reuse a compact ordered list of admitted ranges across nested folds.
mod origins;
mod packed;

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
    packed: Option<packed::Span>,
    origins: Option<origins::Memo>,
}

#[derive(Clone, Copy)]
struct Records {
    base: Value,
    count: Value,
    reused: Option<Value>,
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
        Some(Self {
            capacity,
            owner_slots,
            cache: None,
        })
    }

    pub(super) fn capacity(&self) -> u32 {
        self.capacity
    }

    pub(super) fn packed_span_bytes(&self) -> Option<u32> {
        self.cache
            .as_ref()?
            .packed
            .as_ref()
            .map(packed::Span::bytes)
    }

    pub(super) fn admit(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        grid: &clipped::Grid,
        tables: &BTreeMap<u32, usize>,
        streams: &BTreeMap<u32, usize>,
        reads: &[Read],
        rebase_cursor: bool,
        origins: Option<usize>,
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
        let bound = reads
            .iter()
            .filter(|read| read.address == Address::Cursor)
            .map(|read| streams[&read.source.get()].1)
            .reduce(|a, c| b.ins().umin(a, c))
            .expect("cursor stream");
        let counts = grid
            .counts_valid(b, &tables, bound)
            .expect("counted schedule");
        let valid = b.ins().band(valid, counts);
        let bytes = Cache::records_offset(grid.rank()) as u32 + 16 * self.capacity;
        let slot =
            b.create_sized_stack_slot(StackSlotData::new(StackSlotKind::ExplicitSlot, bytes, 3));
        let invalid = b.ins().iconst(types::I64, -1);
        b.ins().stack_store(invalid, slot, 0);
        let zero = b.ins().iconst(types::I64, 0);
        for axis in 0..grid.rank() {
            b.ins().stack_store(zero, slot, Cache::key_offset(axis));
        }
        let origins = origins
            .filter(|_| grid.supports_adjacent_origins())
            .map(|count| {
                // The origin proof gives every fixed read the same one-based
                // index. Intersect its stable descriptor bounds once.
                let fixed_bound = reads
                    .iter()
                    .filter(|read| read.fixed().is_some())
                    .map(|read| streams[&read.source.get()].1)
                    .reduce(|a, c| b.ins().umin(a, c))
                    .expect("paired fixed reads");
                origins::Memo::reserve(b, count, fixed_bound)
            });
        let packed = rebase_cursor
            .then(|| {
                let max_members = grid.packed_members(self.capacity)?;
                packed::Span::reserve(b, max_members, reads)
            })
            .flatten();
        self.cache = Some(Cache {
            slot,
            packed,
            reusable,
            valid,
            bound,
            streams,
            tables,
            origins,
        });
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

        let pointers = cache
            .streams
            .iter()
            .map(|(&source, &(data, _))| (source, data))
            .collect();
        let origins = cache.origins.as_ref().map(|memo| {
            let pair = paired::OriginPair::prove(fold).expect("proved adjacent origins");
            let origin = words.read(b, fold.captures[&pair.origin.get()]);
            memo.check_origin(b, origin, ordinary);
            (memo, pair, origin)
        });
        let fixed = fold
            .reads
            .iter()
            .map(|read| {
                let fixed = read.fixed()?;
                let (data, length) = cache.streams[&read.source.get()];
                let index = if let Some((_, _, origin)) = &origins {
                    *origin
                } else {
                    let index = fixed.emit(b, words, fold);
                    let at = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                    require(b, valid, ordinary);
                    index
                };
                Some(cell_pointer(b, data, index))
            })
            .collect::<Vec<_>>();
        let params = plan
            .captures
            .iter()
            .map(|(&v, &slot)| (v, words.read(b, slot)))
            .collect();
        let records = cache.prepare(b, grid, &params, first, ordinary);
        let flags = MemFlags::new();
        let seed = plan
            .lanes
            .iter()
            .map(|&slot| {
                let bits = words.read(b, fold.base + slot);
                b.ins().bitcast(types::F64, flags, bits)
            })
            .collect::<Vec<_>>();
        let paired = origins.map(|(memo, pair, origin)| {
            let single = b.create_block();
            let finish = b.create_block();
            for _ in &seed {
                b.append_block_param(finish, types::F64);
            }
            memo.emit(
                b, grid, cache, fold, &pair, origin, records, &seed, &pointers, single, finish,
            );
            b.switch_to_block(single);
            b.seal_block(single);
            finish
        });
        let (records, count, pointers) = match &cache.packed {
            Some(packed) => packed.choose(
                b,
                records.base,
                records.count,
                records.reused.expect("packed reuse"),
                pointers,
            ),
            None => (records.base, records.count, pointers),
        };
        let packed = paired::PackedRange::prove(b, fold);
        let seed = match &packed {
            Some(packed) => packed.pack(b, &seed),
            None => seed,
        };

        let sums = fold_records(
            b,
            records,
            count,
            seed,
            |b| {
                let stable = fixed
                    .into_iter()
                    .map(|address| address.map(|ptr| b.ins().load(types::I64, flags, ptr, 0)))
                    .collect();
                let external = fold
                    .captures
                    .iter()
                    .map(|(&v, &slot)| (v, words.read(b, slot)))
                    .collect();
                Inputs {
                    pointers,
                    stable,
                    external,
                    keys: None,
                    key_limit: None,
                }
            },
            |b, start, stop, carried, inputs| match &packed {
                Some(packed) => packed.reduce(fold, b, start..stop, carried, inputs),
                None => fold.reduce_range(b, start, stop, carried, inputs, ordinary),
            },
        );
        let (packed, sums) = if let Some(finish) = paired {
            let scalars = match &packed {
                Some(packed) => packed.unpack(b, &sums),
                None => sums,
            };
            let args = scalars.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
            b.ins().jump(finish, &args);
            b.switch_to_block(finish);
            b.seal_block(finish);
            (None, b.block_params(finish).to_vec())
        } else {
            (packed, sums)
        };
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
    ) -> Records {
        let count = b.ins().stack_load(types::I64, self.slot, 0);
        let known = b.ins().icmp_imm(IntCC::NotEqual, count, -1);
        let mut hit = b.ins().band(self.reusable, known);
        let key = grid.schedule_key(params);
        for (axis, &key) in key.iter().enumerate() {
            let prior = b
                .ins()
                .stack_load(types::I64, self.slot, Self::key_offset(axis));
            let same = b.ins().icmp(IntCC::Equal, key, prior);
            hit = b.ins().band(hit, same);
        }
        let records = b
            .ins()
            .stack_addr(types::I64, self.slot, Self::records_offset(grid.rank()));
        let build = b.create_block();
        let ready = b.create_block();
        b.append_block_param(ready, types::I64);
        let mut hit_args = vec![count.into()];
        if self.packed.is_some() {
            b.append_block_param(ready, types::I8);
            hit_args.push(b.ins().iconst(types::I8, 1).into());
        }
        b.ins().brif(hit, ready, &hit_args, build, &[]);
        b.switch_to_block(build);
        b.seal_block(build);
        // A failed rebuild leaves the source state and the cache invalid.
        let invalid = b.ins().iconst(types::I64, -1);
        b.ins().stack_store(invalid, self.slot, 0);
        if let Some(origins) = &self.origins {
            origins.invalidate(b);
        }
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
        let ([start, end], nonempty) =
            grid.counted_range(b, &self.tables, coordinates, self.bound, ordinary);
        let record = b.create_block();
        b.ins()
            .brif(nonempty, record, &[], advance, &[index.into()]);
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
        let mut build_args = vec![count.into()];
        if let Some(packed) = &self.packed {
            packed.reset(b);
            build_args.push(b.ins().iconst(types::I8, 0).into());
        }
        b.ins().jump(ready, &build_args);
        b.switch_to_block(ready);
        b.seal_block(ready);
        Records {
            base: records,
            count: b.block_params(ready)[0],
            reused: self.packed.as_ref().map(|_| b.block_params(ready)[1]),
        }
    }
}

fn fold_records(
    b: &mut FunctionBuilder<'_>,
    records: Value,
    count: Value,
    seed: Vec<Value>,
    inputs: impl FnOnce(&mut FunctionBuilder<'_>) -> Inputs,
    reduce: impl FnOnce(&mut FunctionBuilder<'_>, Value, Value, &[Value], &Inputs) -> Vec<Value>,
) -> Vec<Value> {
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
    let inputs = inputs(b);
    let end = b.ins().ishl_imm(count, 4);
    let end = b.ins().iadd(records, end);
    let mut initial = vec![records.into()];
    initial.extend(args);
    b.ins().jump(head, &initial);

    b.switch_to_block(head);
    let args = b.block_params(head).to_vec();
    let (record, carried) = (args[0], &args[1..]);
    let flags = MemFlags::new();
    let start = b.ins().load(types::I64, flags, record, 0);
    let stop = b.ins().load(types::I64, flags, record, 8);
    let sums = reduce(b, start, stop, carried, &inputs);
    let next = b.ins().iadd_imm(record, 16);
    let more = b.ins().icmp(IntCC::NotEqual, next, end);
    let sums = sums.into_iter().map(BlockArg::Value).collect::<Vec<_>>();
    let mut advanced = vec![next.into()];
    advanced.extend_from_slice(&sums);
    b.ins().brif(more, head, &advanced, done, &sums);
    b.seal_block(head);
    b.switch_to_block(done);
    b.seal_block(done);
    b.block_params(done).to_vec()
}
