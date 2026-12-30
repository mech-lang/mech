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

// The schedule bound is the minimum length of precisely the cursor
// streams. The one-based fixed reads have exactly the same admission
// predicate only when they use one index and cover that same set.
fn shared_fixed_index(reads: impl IntoIterator<Item = (u32, Address)>) -> Option<Limit> {
    let mut streams = BTreeSet::new();
    let mut fixed = BTreeSet::new();
    let mut index = None;
    for (source, address) in reads {
        match address {
            Address::Cursor => {
                streams.insert(source);
            }
            Address::Fixed(at) => {
                if index.is_some_and(|old| old != at) {
                    return None;
                }
                fixed.insert(source);
                index = Some(at);
            }
            Address::Indirect => return None,
        }
    }
    index.filter(|_| fixed.len() > 1 && fixed == streams)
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
        origins: Option<(usize, bool)>,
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
        // These facts depend only on immutable input descriptors. Keep
        // them at call entry when rebuilding expressions, even if their
        // first use is deep in an outer loop. No payload access or failure
        // moves here. Each reached fold still tests the original predicates.
        for fact in [bound, valid, reusable] {
            b.func.preserve_value_placement(fact);
        }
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
            .map(|(count, wide)| {
                origins::Memo::reserve(b, count, wide && grid.supports_four_origins())
            });
        // Paired origins already share the input loads and reduce from
        // the original records. A schedule hit then need not mean a
        // second single-origin traversal: a lone tail may be the only
        // consumer of a copy. Keep those tails on the admitted records.
        let packed = (rebase_cursor && origins.is_none())
            .then(|| {
                let max_members = grid.subspan_members(self.capacity)?;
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
        let mut valid = b.ins().band(starting, cache.valid);
        let common = shared_fixed_index(fold.reads.iter().map(|r| (r.source.get(), r.address)))
            .map(|limit| limit.emit(b, words, fold));
        if let Some(index) = common {
            let at = b.ins().iadd_imm(index, -1);
            let inside = b.ins().icmp(IntCC::UnsignedLessThan, at, cache.bound);
            valid = b.ins().band(valid, inside);
        }
        require(b, valid, ordinary);

        let pointers = cache
            .streams
            .iter()
            .map(|(&source, &(data, _))| (source, data))
            .collect();
        let fixed = fold
            .reads
            .iter()
            .map(|read| {
                let limit = read.fixed()?;
                let (data, length) = cache.streams[&read.source.get()];
                let index = common.unwrap_or_else(|| {
                    let index = limit.emit(b, words, fold);
                    let at = b.ins().iadd_imm(index, -1);
                    let valid = b.ins().icmp(IntCC::UnsignedLessThan, at, length);
                    require(b, valid, ordinary);
                    index
                });
                Some(cell_pointer(b, data, index))
            })
            .collect::<Vec<_>>();
        let params = plan
            .captures
            .iter()
            .map(|(&v, &slot)| (v, words.read(b, slot)))
            .collect();
        let records = cache.prepare(b, grid, &params, first, ordinary, plan.subspan_schedule());
        let flags = MemFlags::new();
        let seed = plan
            .lanes
            .iter()
            .map(|&slot| {
                let bits = words.read(b, fold.base + slot);
                b.ins().bitcast(types::F64, flags, bits)
            })
            .collect::<Vec<_>>();
        let paired = cache.origins.as_ref().map(|memo| {
            let pair = paired::OriginPair::prove(fold).expect("proved adjacent origins");
            let single = b.create_block();
            let finish = b.create_block();
            for _ in &seed {
                b.append_block_param(finish, types::F64);
            }
            memo.emit(
                b, grid, cache, fold, &pair, words, records, &seed, &pointers, single, finish,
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
        local_bounds: bool,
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
        let spans = grid.intervals(b, params, first, ordinary, local_bounds);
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

#[test]
fn fixed_index_requires_the_complete_cursor_set() {
    use Address::{Cursor, Fixed, Indirect};
    let at = Limit::Carried(1);
    let reads = [(7, Cursor), (5, Fixed(at)), (5, Cursor), (7, Fixed(at))];
    assert_eq!(shared_fixed_index(reads), Some(at));
    let more = |r| shared_fixed_index(reads.into_iter().chain([r]));
    assert_eq!(more((7, Fixed(at))), Some(at));
    assert_eq!(more((7, Fixed(Limit::Constant(1)))), None);
    assert_eq!(more((5, Fixed(Limit::Carried(0)))), None);
    assert_eq!(more((3, Fixed(at))), None);
    assert_eq!(more((3, Cursor)), None);
    assert_eq!(more((7, Indirect)), None);
    assert_eq!(shared_fixed_index([(5, Fixed(at)), (5, Cursor)]), None);
    assert_eq!(shared_fixed_index([]), None);
}
