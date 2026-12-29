from difflib import unified_diff
from pathlib import Path
import sys

root = Path(sys.argv[1])
fold = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold")

def transform(file, edits):
    path = fold / file
    before = (root / path).read_text()
    after = before
    for search, replacement in edits:
        assert after.count(search) == 1, (file, search[:90], after.count(search))
        after = after.replace(search, replacement)
    emit(before, after, path)

def emit(before, after, path):
    sys.stdout.writelines(unified_diff(
        before.splitlines(True), after.splitlines(True),
        "a/" + str(path) if before else "/dev/null", "b/" + str(path),
    ))


transform("paired.rs", [
    ("mod conditional;\n", "mod conditional;\npub(super) use conditional::PackedRange;\n"),
    ("Block, BlockArg, InstBuilder, MemFlags, Value, condcodes::IntCC, types,",
     "Block, BlockArg, InstBuilder, MemFlags, Type, Value, condcodes::IntCC, types,"),
    ("let values = self.evaluate(b, k, inputs, &cells);",
     "let values = self.evaluate(b, k, inputs, &cells, types::F64X2);"),
    ("        cells: &[Value],\n    ) -> Vec<Option<Value>> {",
     "        cells: &[Value],\n        ty: Type,\n    ) -> Vec<Option<Value>> {"),
    ("""        let mut values = vec![None; self.arm.ops.len()];""",
     """        let from_bits = |b: &mut FunctionBuilder<'_>, bits| {
            if ty == types::F64 {
                b.ins().bitcast(types::F64, MemFlags::new(), bits)
            } else {
                splat(b, bits)
            }
        };
        let mut values = vec![None; self.arm.ops.len()];"""),
    ("""                    splat(b, raw)
                }
                Word::FoldExternal(v) => splat(b, inputs.external[&v.get()]),""",
     """                    from_bits(b, raw)
                }
                Word::FoldExternal(v) => from_bits(b, inputs.external[&v.get()]),"""),
    ("let values = self.evaluate(b, k, inputs, cells);",
     "let values = self.evaluate(b, k, inputs, cells, types::F64X2);"),
    ("""        debug_assert!(terms.next().is_none());
    }
}

fn group_seeds(""", """        debug_assert!(terms.next().is_none());
    }

    fn accumulate_one(
        &self,
        b: &mut FunctionBuilder<'_>,
        k: &Kernel,
        inputs: &Inputs,
        cells: &[Value],
        sums: &mut [Value],
    ) {
        let values = self.evaluate(b, k, inputs, cells, types::F64);
        let mut terms = self.reductions.iter().map(|&(op, term)| {
            (op, values[term].expect("checked independent contribution"))
        });
        for sum in sums {
            let (op, mut term) = terms.next().expect("proved accumulator");
            if b.func.dfg.value_type(*sum) == types::F64X2 {
                let (other, second) = terms.next().expect("second independent accumulator");
                debug_assert_eq!(other, op);
                term = pack_pair(b, term, second);
            }
            *sum = f64_arithmetic(b, op, *sum, term);
        }
        debug_assert!(terms.next().is_none());
    }
}

fn pack_pair(b: &mut FunctionBuilder<'_>, first: Value, second: Value) -> Value {
    let low = b.ins().scalar_to_vector(types::F64X2, first);
    b.ins().insertlane(low, second, 1)
}

fn group_seeds("""),
    ("""            let low = b.ins().scalar_to_vector(types::F64X2, seed);
            seed = b.ins().insertlane(low, seeds[at + 1], 1);""",
     """            seed = pack_pair(b, seed, seeds[at + 1]);"""),
])

transform("paired/conditional.rs", [
    ("use super::{Address, Inputs, Kernel, Op, Plan, Word, splat};",
     """use super::{Address, Inputs, Kernel, Op, OrderedRows, Plan, Word, group_seeds, splat};
use super::super::Operands;
use std::{collections::BTreeMap, ops::Range};"""),
    ("""        let offset = b.ins().ishl_imm(at, 3);
        let cells: Vec<_> = self
            .reads
            .iter()
            .zip(&inputs.stable)
            .map(|(read, fixed)| match read.address {
                Address::Cursor => {
                    let source = inputs.pointers[&read.source.get()];
                    let pointer = b.ins().iadd(source, offset);
                    b.ins().load(types::F64X2, MemFlags::new(), pointer, 0)
                }
                Address::Fixed(_) => splat(b, fixed.expect("validated invariant")),
                Address::Indirect => unreachable!("contiguous range"),
            })
            .collect();""",
     """        let cells = cells_at(self, b, inputs, at, types::F64X2);"""),
] + [("        b.block_params(done).to_vec()\n    }\n}\n",
      "        b.block_params(done).to_vec()\n    }\n}\n" + Path("packed-range-carriers-conditional.rs").read_text())])

transform("ranges.rs", [
    ("""        let mut seed = Vec::new();
        for &(start, _) in &spans {""",
     """        let packed = paired::PackedRange::prove(b, fold);
        let mut seed = Vec::new();
        for &(start, _) in &spans {"""),
    ("""        for &slot in &self.lanes {
            let bits = words.read(b, fold.base + slot);
            seed.push(b.ins().bitcast(types::F64, flags, bits).into());
            b.append_block_param(head, types::F64);
            b.append_block_param(advance, types::F64);
        }""",
     """        if let Some(packed) = &packed {
            let scalars = self
                .lanes
                .iter()
                .map(|&slot| {
                    let bits = words.read(b, fold.base + slot);
                    b.ins().bitcast(types::F64, flags, bits)
                })
                .collect::<Vec<_>>();
            for value in packed.pack(b, &scalars) {
                seed.push(value.into());
                let ty = b.func.dfg.value_type(value);
                b.append_block_param(head, ty);
                b.append_block_param(advance, ty);
            }
        } else {
            for &slot in &self.lanes {
                let bits = words.read(b, fold.base + slot);
                seed.push(b.ins().bitcast(types::F64, flags, bits).into());
                b.append_block_param(head, types::F64);
                b.append_block_param(advance, types::F64);
            }
        }"""),
    ("""        let sums = fold.reduce_range(b, start, end, carried, &inputs, ordinary);""",
     """        let sums = match &packed {
            Some(packed) => packed.reduce(fold, b, start..end, carried, &inputs),
            None => fold.reduce_range(b, start, end, carried, &inputs, ordinary),
        };"""),
    ("""        b.seal_block(head);
        for (&slot, sum) in self.lanes.iter().zip(sums) {""",
     """        b.seal_block(head);
        let sums = match &packed {
            Some(packed) => packed.unpack(b, &sums),
            None => sums,
        };
        for (&slot, sum) in self.lanes.iter().zip(sums) {"""),
])
