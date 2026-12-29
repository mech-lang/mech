from pathlib import Path
import difflib

root = Path('./mech')
base = Path('hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')
edits = {}

def edit(path, *replacements):
    old = (root / path).read_text()
    new = old
    for before, after in replacements:
        assert new.count(before) == 1, (path, before[:100], new.count(before))
        new = new.replace(before, after)
    edits[path] = old, new

p = base / 'paired/conditional.rs'
edit(p,
    ('''    fold.reads
        .iter()
        .zip(fixed)
        .map(|(read, fixed)| match read.address {
            Address::Cursor => {
                let source = inputs.pointers[&read.source.get()];
                let pointer = b.ins().iadd(source, offset);
                b.ins().load(ty, MemFlags::new(), pointer, 0)
            }
            Address::Fixed(_) => {
                let value = fixed.expect("validated invariant");
                if b.func.dfg.value_type(value) == ty {
                    value
                } else if ty == types::F64 {
                    b.ins().bitcast(ty, MemFlags::new(), value)
                } else {
                    splat(b, value)
                }
            }
            Address::Indirect => unreachable!("contiguous range"),
        })
        .collect()
}''', '''    (0..fold.reads.len())
        .map(|i| cell_at(fold, b, inputs, fixed, i, offset, ty))
        .collect()
}

fn cell_at(
    fold: &Kernel,
    b: &mut FunctionBuilder<'_>,
    inputs: &Inputs,
    fixed: &[Option<Value>],
    index: usize,
    offset: Value,
    ty: cranelift_codegen::ir::Type,
) -> Value {
    let read = fold.reads[index];
    match read.address {
        Address::Cursor => {
            let source = inputs.pointers[&read.source.get()];
            let pointer = b.ins().iadd(source, offset);
            b.ins().load(ty, MemFlags::new(), pointer, 0)
        }
        Address::Fixed(_) => {
            let value = fixed[index].expect("validated invariant");
            if b.func.dfg.value_type(value) == ty {
                value
            } else if ty == types::F64 {
                b.ins().bitcast(ty, MemFlags::new(), value)
            } else {
                splat(b, value)
            }
        }
        Address::Indirect => unreachable!("contiguous range"),
    }
}

fn broadcast_fixed(b: &mut FunctionBuilder<'_>, inputs: &Inputs) -> Vec<Option<Value>> {
    inputs
        .stable
        .iter()
        .map(|&value| {
            value.map(|bits| {
                let broadcast = splat(b, bits);
                b.func.preserve_value_placement(broadcast);
                broadcast
            })
        })
        .collect()
}'''),
    ('''    pub(in super::super) fn reduce(
        &self,''', '''    pub(in super::super) fn reduce_batches(
        &self,
        fold: &Kernel,
        b: &mut FunctionBuilder<'_>,
        span: Range<Value>,
        seeds: &[Value],
        inputs: &Inputs,
    ) -> Vec<Value> {
        const PAIRS: usize = 4;
        const MEMBERS: i64 = 2 * PAIRS as i64;

        let head = b.create_block();
        let test = b.create_block();
        let update = b.create_block();
        let remainder = b.create_block();
        let replay = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(head, types::I64);
        let until = b.append_block_param(replay, types::I64);
        for &seed in seeds {
            b.append_block_param(head, b.func.dfg.value_type(seed));
        }
        let args = |index, sums: &[Value]| {
            std::iter::once(index)
                .chain(sums.iter().copied())
                .map(BlockArg::Value)
                .collect::<Vec<_>>()
        };
        let fixed = broadcast_fixed(b, inputs);
        b.ins().jump(head, &args(span.start, seeds));
        b.switch_to_block(head);
        let carried = b.block_params(head)[1..].to_vec();
        // Range admission bounds the initialized byte extent. This test
        // covers every member before any of the vector loads below.
        let batch_end = b.ins().iadd_imm(at, MEMBERS);
        let fits = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, batch_end, span.end);
        b.ins().brif(fits, test, &[], remainder, &[]);
        b.switch_to_block(test);
        b.seal_block(test);
        let start = b.ins().iadd_imm(at, -1);
        let start = b.ins().ishl_imm(start, 3);
        let pairs = std::array::from_fn::<_, PAIRS, _>(|i| {
            let offset = b.ins().iadd_imm(start, (i * 16) as i64);
            let cells = self.guard.cells.map(|index| {
                cell_at(fold, b, inputs, &fixed, index, offset, types::F64X2)
            });
            let [left, right] = cells;
            let mask = f64_comparison(b, self.guard.test, left, right);
            (offset, cells, mask)
        });
        let mask = pairs
            .iter()
            .map(|&(_, _, mask)| mask)
            .reduce(|a, c| {
                if self.guard.take_if_true {
                    b.ins().band(a, c)
                } else {
                    b.ins().bor(a, c)
                }
            })
            .expect("batch comparisons");
        // A decisive comparison for every member selects the same
        // contribution. Any undecided batch starts checked replay with
        // the original cursor and sums, before emitting arithmetic.
        if self.guard.take_if_true {
            let all = b.ins().vall_true(mask);
            b.ins().brif(all, update, &[], replay, &[batch_end.into()]);
        } else {
            let any = b.ins().vany_true(mask);
            b.ins().brif(any, replay, &[batch_end.into()], update, &[]);
        }
        b.switch_to_block(update);
        b.seal_block(update);
        let mut sums = carried.clone();
        for (offset, checked, _) in pairs {
            let cells = (0..fold.reads.len())
                .map(|index| match self.guard.cells.iter().position(|&cell| cell == index) {
                    Some(i) => checked[i],
                    None => cell_at(fold, b, inputs, &fixed, index, offset, types::F64X2),
                })
                .collect::<Vec<_>>();
            self.guard.plan.accumulate(b, fold, inputs, &cells, &mut sums, Some(&self.rows));
        }
        b.ins().jump(head, &args(batch_end, &sums));

        b.switch_to_block(remainder);
        b.seal_block(remainder);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, at, span.end);
        b.ins().brif(more, replay, &[span.end.into()], done, &[]);

        b.switch_to_block(replay);
        b.seal_block(replay);
        let sums = self.reduce(fold, b, at..until, &carried, inputs);
        b.ins().jump(head, &args(until, &sums));
        b.seal_block(head);
        b.switch_to_block(done);
        b.seal_block(done);
        carried
    }

    pub(in super::super) fn reduce(
        &self,'''),
    ('''        let fixed = inputs
            .stable
            .iter()
            .map(|&value| {
                value.map(|bits| {
                    let broadcast = splat(b, bits);
                    b.func.preserve_value_placement(broadcast);
                    broadcast
                })
            })
            .collect::<Vec<_>>();''', '''        let fixed = broadcast_fixed(b, inputs);'''))
edit(base / 'ranges/schedule.rs',
     ('''            Some(packed) => packed.reduce(fold, b, start..stop, carried, &inputs),''',
      '''            Some(packed) if cache.packed.is_some() => {
                packed.reduce_batches(fold, b, start..stop, carried, &inputs)
            }
            Some(packed) => packed.reduce(fold, b, start..stop, carried, &inputs),'''))
patch = []
for path, (old, new) in edits.items():
    patch.extend(difflib.unified_diff(old.splitlines(keepends=True), new.splitlines(keepends=True),
                                    f'a/{path}', f'b/{path}'))
Path('batched-range-predicates-unformatted.patch').write_text(''.join(patch))
