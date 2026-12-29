from pathlib import Path
import shutil
import sys

root=Path(sys.argv[1])
data=Path(__file__).resolve().parent
base=root/'hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold'

def replace(path, before, after):
    text=path.read_text()
    assert text.count(before)==1,(path,before[:80])
    path.write_text(text.replace(before,after))

shutil.copyfile(data/'paired-neighbor-origins-kernel.rs',base/'paired/origins.rs')
shutil.copyfile(data/'paired-neighbor-origins-memo.rs',base/'ranges/schedule/origins.rs')
p=base/'paired.rs'
replace(p,'mod conditional;\npub(super) use conditional::PackedRange;', 'mod conditional;\nmod origins;\npub(super) use conditional::PackedRange;\npub(super) use origins::OriginPair;')
p=base/'paired/conditional.rs'
replace(p,"""struct Guard<'a> {
    plan: Plan<'a>,
    test: Op,
    cells: [usize; 2],
    take_if_true: bool,
}""","""pub(super) struct Guard<'a> {
    pub(super) plan: Plan<'a>,
    pub(super) test: Op,
    pub(super) cells: [usize; 2],
    pub(super) take_if_true: bool,
}""")
replace(p, "    fn independent(fold: &'a Kernel)", "    pub(super) fn independent(fold: &'a Kernel)")
p=base/'fixed_inputs.rs'
replace(p,'''        if let Some(outer) = &mut self.outer {
            outer.admit_schedule(b, words, &self.streams, &self.reads, rebase_cursor);
        }''','''        let origins = super::paired::OriginPair::prove(self).map(|_| self.accumulators.len());
        if let Some(outer) = &mut self.outer {
            outer.admit_schedule(b, words, &self.streams, &self.reads, rebase_cursor, origins);
        }''')
p=base/'ranges.rs'
replace(p,'''        rebase_cursor: bool,
    ) {
        if let Some(plan) = &mut self.schedule {
            let grid = self.grid.as_ref().expect("counted schedule");
            plan.admit(b, words, grid, &self.tables, streams, reads, rebase_cursor);
        }''','''        rebase_cursor: bool,
        origins: Option<usize>,
    ) {
        if let Some(plan) = &mut self.schedule {
            let grid = self.grid.as_ref().expect("counted schedule");
            plan.admit(b, words, grid, &self.tables, streams, reads, rebase_cursor, origins);
        }''')
p=base/'ranges/clipped.rs'
replace(p,'    pub(super) fn schedule_capacity(&self) -> Option<u32> {','''    pub(super) fn supports_adjacent_origins(&self) -> bool {
        self.counted.as_ref().is_some_and(|proof| proof.width >= 2)
    }

    pub(super) fn admit_adjacent_origin(
        &self,
        b: &mut FunctionBuilder<'_>,
        tables: &BTreeMap<u32, (Value, Value)>,
        origin: Value,
        single: Block,
    ) {
        let region = self.counted.as_ref().expect("counted schedule");
        let position = b.ins().iadd_imm(origin, -1);
        let ordinal = b.ins().udiv_imm(position, region.width as i64);
        let readable = b.ins().icmp_imm(
            IntCC::UnsignedLessThan, ordinal, region.max_index as i64,
        );
        require(b, readable, single);
        // The descriptor admission covers this count table. This test
        // predicts a useful adjacent origin inside the same active run.
        // Memo lookup also checks the entire clipped key at the actual use.
        let address = cell_pointer(b, tables[&region.table].0, b.ins().iadd_imm(ordinal, 1));
        let count = b.ins().load(types::I64, MemFlags::new().with_readonly(), address, 0);
        let first = b.ins().imul_imm(ordinal, region.width as i64);
        let offset = b.ins().isub(origin, first);
        let limit = b.ins().umin_imm(count, region.width as i64);
        let inside = b.ins().icmp(IntCC::UnsignedLessThan, offset, limit);
        require(b, inside, single);
    }

    pub(super) fn schedule_capacity(&self) -> Option<u32> {''')
p=base/'ranges/schedule.rs'
replace(p,'mod packed;','mod origins;\nmod packed;')
replace(p,'''    packed: Option<packed::Span>,
}''','''    packed: Option<packed::Span>,
    origins: Option<origins::Memo>,
}

#[derive(Clone, Copy)]
struct Records {
    base: Value,
    count: Value,
    reused: Option<Value>,
}''')
replace(p,'''        reads: &[Read],
        rebase_cursor: bool,
    ) {''','''        reads: &[Read],
        rebase_cursor: bool,
        origins: Option<usize>,
    ) {''')
replace(p,'''        let packed = rebase_cursor''','''        let origins = origins
            .filter(|_| grid.supports_adjacent_origins())
            .map(|count| origins::Memo::reserve(b, count));
        let packed = rebase_cursor''')
replace(p,'''            streams,
            tables,
        });''','''            streams,
            tables,
            origins,
        });''')
replace(p,'''        let mut pointers''','''        let mut pointers''') if False else None
# Preserve the original block order when this optimization is unavailable.
p0=p.read_text()
a=p0.index('        let (records, count, pointers) = cache.prepare')
c=p0.index('        let last = b.ins().iconst(types::I64, plan.end as i64);',a)
s='''        let records = cache.prepare(b, grid, &params, first, ordinary);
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
            memo.emit(b, grid, cache, fold, &pair, words, records, &seed, &pointers, single, finish);
            b.switch_to_block(single);
            b.seal_block(single);
            finish
        });
        let (records, count, pointers) = match &cache.packed {
            Some(packed) => packed.choose(
                b, records.base, records.count, records.reused.expect("packed reuse"), pointers,
            ),
            None => (records.base, records.count, pointers),
        };
        let packed = paired::PackedRange::prove(b, fold);
        let seed = match &packed {
            Some(packed) => packed.pack(b, &seed),
            None => seed,
        };

        let sums = fold_records(b, records, count, seed, |b, start, stop, carried| {
            let stable = fixed
                .iter()
                .map(|address| address.map(|ptr| b.ins().load(types::I64, flags, ptr, 0)))
                .collect();
            let external = fold
                .captures
                .iter()
                .map(|(&v, &slot)| (v, words.read(b, slot)))
                .collect();
            let inputs = Inputs {
                pointers: pointers.clone(),
                stable,
                external,
                keys: None,
                key_limit: None,
            };
            match &packed {
                Some(packed) => packed.reduce(fold, b, start..stop, carried, &inputs),
                None => fold.reduce_range(b, start, stop, carried, &inputs, ordinary),
            }
        });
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
'''
p.write_text(p0[:a]+s+p0[c:])
replace(p,'''        ordinary: Block,
        pointers: BTreeMap<u32, Value>,
    ) -> (Value, Value, BTreeMap<u32, Value>) {''','''        ordinary: Block,
    ) -> Records {''')
replace(p,'''        b.ins().stack_store(invalid, self.slot, 0);
        let spans''','''        b.ins().stack_store(invalid, self.slot, 0);
        if let Some(origins) = &self.origins {
            origins.invalidate(b);
        }
        let spans''')
replace(p,'''        let count = b.block_params(ready)[0];
        if let Some(packed) = &self.packed {
            let reused = b.block_params(ready)[1];
            return packed.choose(b, records, count, reused, pointers);
        }
        (records, count, pointers)
    }
}''','''        Records {
            base: records,
            count: b.block_params(ready)[0],
            reused: self.packed.as_ref().map(|_| b.block_params(ready)[1]),
        }
    }
}''')
# Share the outer traversal while keeping producer-specific invariants out of its body.
p.write_text(p.read_text()+'''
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
''')
p0=p.read_text()
a=p0.index('        let sums = fold_records(b, records, count, seed, |b, start, stop, carried| {')
c=p0.index('        let (packed, sums) = if let Some(finish)',a)
p.write_text(p0[:a]+'''        let sums = fold_records(
            b, records, count, seed,
            |b| {
                let stable = fixed.into_iter()
                    .map(|address| address.map(|ptr| b.ins().load(types::I64, flags, ptr, 0)))
                    .collect();
                let external = fold.captures.iter()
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
            |b, start, stop, carried, inputs| {
                match &packed {
                    Some(packed) => packed.reduce(fold, b, start..stop, carried, inputs),
                    None => fold.reduce_range(b, start, stop, carried, inputs, ordinary),
                }
            },
        );
'''+p0[c:])
p=base/'ranges/schedule/origins.rs'
replace(p,'''        let sums = fold_records(b, records.base, records.count, packed, |b, start, stop, carried| {
            pair.reduce(fold, b, start..stop, carried, &inputs)
        });''','''        let sums = fold_records(
            b, records.base, records.count, packed,
            |_| inputs,
            |b, start, stop, carried, inputs| pair.reduce(fold, b, start..stop, carried, inputs),
        );''')
# Prefer existing immediates and helpers with a single mutable builder borrow.
p=base/'ranges/clipped.rs'
replace(p,'''        let address = cell_pointer(b, tables[&region.table].0, b.ins().iadd_imm(ordinal, 1));''',
           '''        let index = b.ins().iadd_imm(ordinal, 1);
        let address = cell_pointer(b, tables[&region.table].0, index);''')
replace(p,'''        let limit = b.ins().umin_imm(count, region.width as i64);''',
           '''        let width = b.ins().iconst(types::I64, region.width as i64);
        let limit = b.ins().umin(count, width);''')
