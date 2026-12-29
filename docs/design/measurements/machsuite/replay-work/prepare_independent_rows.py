from pathlib import Path
from sys import argv
import difflib

root = Path(argv[1])
base = Path('hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold')

def replace(source, old, new):
    assert source.count(old) == 1, old[:100]
    return source.replace(old, new)

def save(name, prior, source):
    Path('independent-'+name).write_text(source)

old = (root / base / 'paired.rs').read_text()
s = old
s = replace(s, '''    fn accumulate(
        &self,''', '''    // Each lane is a separate row. Compute two terms per trip, checking
    // all four initialized keys before the first gather. The terms still
    // enter each row's accumulator one at a time in source order.
    pub(super) fn reduce_rows(
        &self,
        k: &Kernel,
        b: &mut FunctionBuilder<'_>,
        terms: u64,
        row_stride_bytes: i64,
        seeds: &[Value],
        inputs: &Inputs,
        retry: Block,
    ) -> Vec<Value> {
        debug_assert!(terms >= 2 && terms.is_multiple_of(2));
        let first = b.ins().iconst(types::I64, 0);
        let body = b.create_block();
        let done = b.create_block();
        let at = b.append_block_param(body, types::I64);
        let mut sums = seeds
            .iter()
            .map(|_| b.append_block_param(body, types::F64X2))
            .collect::<Vec<_>>();
        let initial = std::iter::once(first.into())
            .chain(seeds.iter().map(|&seed| BlockArg::Value(b.ins().splat(types::F64X2, seed))))
            .collect::<Vec<_>>();
        b.ins().jump(body, &initial);
        b.switch_to_block(body);
        let flags = MemFlags::new();
        let offset = b.ins().ishl_imm(at, 3);
        let keys = b.ins().iadd(inputs.keys.expect("proved first row"), offset);
        let across = b.ins().iadd_imm(keys, row_stride_bytes);
        let pairs = [keys, across].map(|address| load_key_pair(b, address, 0));
        guard_keys(b, &pairs, inputs.key_limit.expect("proved key limit"), retry);

        for term in 0..2 {
            let mut cells = Vec::with_capacity(k.reads.len());
            for (read, &fixed) in k.reads.iter().zip(&inputs.stable) {
                let base = inputs.pointers[&read.source.get()];
                let value = match read.address {
                    Address::Indirect => {
                        let [a, c] = pairs.map(|pair| {
                            let bytes = b.ins().ishl_imm(pair[term], 3);
                            let ptr = b.ins().iadd(base, bytes);
                            b.ins().load(types::F64, flags, ptr, 0)
                        });
                        let low = b.ins().scalar_to_vector(types::F64X2, a);
                        b.ins().insertlane(low, c, 1)
                    }
                    Address::Cursor => {
                        let address = b.ins().iadd(base, offset);
                        let item = b.ins().load(types::F64, flags, address, (term * 8) as i32);
                        b.ins().splat(types::F64X2, item)
                    }
                    Address::Fixed(_) => fixed.expect("proved fixed row values"),
                };
                cells.push(value);
            }
            let values = self.evaluate(b, k, inputs, &cells);
            for (sum, &(op, term)) in sums.iter_mut().zip(&self.reductions) {
                *sum = f64_arithmetic(b, op, *sum, values[term].expect("packed contribution"));
            }
        }
        let next = b.ins().iadd_imm(at, 2);
        let more = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, terms as i64);
        let advance = std::iter::once(next.into())
            .chain(sums.iter().copied().map(BlockArg::Value))
            .collect::<Vec<_>>();
        b.ins().brif(more, body, &advance, done, &[]);
        b.seal_block(body);
        b.switch_to_block(done);
        b.seal_block(done);
        sums
    }

    fn evaluate(
        &self,
        b: &mut FunctionBuilder<'_>,
        k: &Kernel,
        inputs: &Inputs,
        cells: &[Value],
    ) -> Vec<Option<Value>> {
        let mut values = vec![None; self.arm.ops.len()];
        for (i, op) in self.arm.ops.iter().enumerate() {
            if self.is_update[i] {
                continue;
            }
            let [left, right] = [op.inputs[0], op.inputs[1]].map(|word| match word {
                Word::FoldCell(read) => {
                    cells[k
                        .reads
                        .iter()
                        .position(|&r| r == read)
                        .expect("proved read")]
                }
                Word::Bits(bits) => {
                    let raw = b.ins().iconst(types::I64, bits as i64);
                    splat(b, raw)
                }
                Word::FoldExternal(v) => splat(b, inputs.external[&v.get()]),
                Word::FoldExpression(j) => values[j - self.prefix].expect("independent term"),
                _ => unreachable!("checked packed operand"),
            });
            values[i] = Some(f64_arithmetic(b, op.op, left, right));
        }
        values
    }

    fn accumulate(
        &self,''')
a = s.index('        let mut values = vec![None;', s.index('    fn accumulate('))
e = s.index('        let mut terms = self', a)
s = s[:a] + '        let values = self.evaluate(b, k, inputs, cells);\n' + s[e:]
a = s.index('    let flags = MemFlags::new();', s.index('fn checked_pairs('))
e = s.index('    let admitted = b.create_block();', a)
s = s[:a]+'''    let pairs = (0..(width * 8) as i32)
        .step_by(16)
        .map(|displacement| (displacement, load_key_pair(b, addr, displacement)))
        .collect::<Vec<_>>();
    let keys = pairs.iter().map(|&(_, pair)| pair).collect::<Vec<_>>();
    guard_keys(b, &keys, limit, ordinary);
    pairs
}

fn load_key_pair(b: &mut FunctionBuilder<'_>, base: Value, displacement: i32) -> [Value; 2] {
    let raw = b.ins().load(types::I128, MemFlags::new(), base, displacement);
    let (low, high) = b.ins().isplit(raw);
    [low, high]
}

fn guard_keys(b: &mut FunctionBuilder<'_>, pairs: &[[Value; 2]], limit: Value, ordinary: Block) {
    // Admission and divisibility guarantee every key in the group
    // is initialized. A failed check resumes the untouched carrier
    // before any indirect access, preserving the first error.
    let valid = if let [[low, high]] = pairs {
        let largest = b.ins().umax(*low, *high);
        b.ins().icmp(IntCC::UnsignedLessThan, largest, limit)
    } else {
        let mut valid = b.ins().iconst(types::I8, 1);
        for &key in pairs.iter().flatten() {
            let ok = b.ins().icmp(IntCC::UnsignedLessThan, key, limit);
            valid = b.ins().band(valid, ok);
        }
        valid
    };
'''+s[e:]
s = replace(s,'''    b.seal_block(admitted);
    pairs
}

fn splat''','''    b.seal_block(admitted);
}

fn splat''')
save('paired.rs',old,s)

old=(root / base / 'gather_cycle.rs').read_text()
s=old
s=replace(s, 'use super::super::{ARRAY_OWNER, ARRAY_WORDS, guard_sole_owner};',
            'use super::super::{ARRAY_OWNER, ARRAY_WORDS, Span, guard_sole_owner};\nuse cranelift_codegen::ir::Block;')
s=replace(s, '''    pub(super) fn emit(
        &self,''','''    fn emit_pairs(
        &self,
        k: &Kernel,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        first: Value,
        seeds: &[Value],
        outputs: &[(Span, usize)],
        pointers: &BTreeMap<u32, Value>,
        external: &BTreeMap<u32, Value>,
        limit: Value,
        finished: Block,
    ) -> Value {
        let gather = k.gather.expect("proved gather");
        let stride_bytes = (gather.stride * 8) as i64;
        let flags = MemFlags::new();
        let body = b.create_block();
        let row = b.append_block_param(body, types::I64);
        let tail = b.create_block();
        let next_single = b.append_block_param(tail, types::I64);
        let pair_guard = |b: &mut FunctionBuilder<'_>, row| {
            b.ins().icmp_imm(IntCC::UnsignedLessThan, row, (self.last - 1) as i64)
        };

        let fits = pair_guard(b, first);
        b.ins().brif(fits, body, &[first.into()], tail, &[first.into()]);
        b.switch_to_block(body);
        let ordinal = b.ins().iadd_imm(row, -1);
        let offset = b.ins().imul_imm(ordinal, stride_bytes);
        let keys = b.ins().iadd(pointers[&gather.table.get()], offset);
        let stable = k
            .reads
            .iter()
            .map(|read| {
                read.fixed().map(|index| {
                    let base = pointers[&read.source.get()];
                    if index == gather.row {
                        let ptr = cell_pointer(b, base, row);
                        // Both rows fit every admitted immutable span.
                        b.ins().load(types::F64X2, flags, ptr, 0)
                    } else {
                        let cell = index.emit(b, words, k);
                        let ptr = cell_pointer(b, base, cell);
                        let fixed = b.ins().load(types::F64, flags, ptr, 0);
                        b.ins().splat(types::F64X2, fixed)
                    }
                })
            })
            .collect();
        let inputs = Inputs {
            pointers: pointers.clone(),
            external: external.clone(),
            keys: Some(keys),
            key_limit: Some(limit),
            stable,
        };
        let retry = b.create_block();
        let sums = paired::Plan::prove(k)
            .expect("proved ordered reductions")
            .reduce_rows(k, b, self.end - 1, stride_bytes, seeds, &inputs, retry);
        // Neither row publishes until all its terms and the adjacent row
        // have succeeded. On a miss, ordinary replay starts at this pair's
        // first row, with the original seeds and the previous pairs intact.
        for (view, index) in outputs {
            let out = cell_pointer(b, view.data, row);
            b.ins().store(flags, sums[*index], out, 0);
        }
        let next = b.ins().iadd_imm(row, 2);
        let fits = pair_guard(b, next);
        b.ins().brif(fits, body, &[next.into()], tail, &[next.into()]);
        b.seal_block(body);
        b.switch_to_block(retry);
        b.seal_block(retry);
        b.ins().jump(finished, &[row.into()]);
        b.switch_to_block(tail);
        b.seal_block(tail);
        next_single
    }

    pub(super) fn emit(
        &self,''')
s=replace(s,'''        b.ins().jump(body, &[first.into()]);
        b.switch_to_block(body);
        let ordinal''','''        if self.last > 2 && self.end >= 5 && self.seeds.len() > 1 {
            let next = self.emit_pairs(
                k, b, words, first, &seeds, &outputs, &pointers, &external, limit, finished,
            );
            let more = valid_row(b, next);
            b.ins().brif(more, body, &[next.into()], finished, &[next.into()]);
        } else {
            b.ins().jump(body, &[first.into()]);
        }
        b.switch_to_block(body);
        let ordinal''')
save('gather_cycle.rs',old,s)
