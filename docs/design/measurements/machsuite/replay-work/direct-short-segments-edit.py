"""Generate the bounded straight-line variant of the checked segmented fold."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
source = path.read_text()
source = source.replace(
    "use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};",
    "use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext, Switch};",
)
source = source.replace(
    "const PADDING_PREFIX: u64 = 4;",
    """// Limit both the live gathered keys and the number of dispatch arms.
const MAX_SHORT_SEGMENT: u64 = 4;
const PADDING_PREFIX: u64 = 4;""",
)
needle = "    fn ordered(\n"
new = """    // Once a dynamic segment is admitted, a short extent fixes all its
    // linear addresses. Check its gathered keys as a group and emit the
    // ordered terms directly. Longer spans use the existing ordered loop.
    fn short_segments(
        &self,
        b: &mut FunctionBuilder<'_>,
        table: Value,
        out: Value,
        seed: Value,
        rows: u64,
        capacity: u64,
    ) {
        let flags = MemFlags::new().with_readonly();
        let row = b.create_block();
        let check = b.create_block();
        let dispatch = b.create_block();
        let long = b.create_block();
        let store = b.create_block();
        let done = b.create_block();
        let ordinal = b.append_block_param(row, types::I64);
        let first = b.append_block_param(row, types::I64);
        let answer = b.append_block_param(store, types::F64);
        let zero = b.ins().iconst(types::I64, 0);
        let start = b.ins().load(types::I64, flags, table, 0);
        b.ins().jump(row, &[zero.into(), start.into()]);
        b.switch_to_block(row);

        let next = b.ins().iadd_imm(ordinal, 1);
        let stop = address(b, table, next);
        let end = b.ins().load(types::I64, flags, stop, 0);
        let active = b.ins().icmp(IntCC::UnsignedLessThan, first, end);
        b.ins().brif(active, check, &[], store, &[seed.into()]);
        b.switch_to_block(check);
        let fits = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThanOrEqual, end, capacity as i64);
        b.ins().brif(fits, dispatch, &[], self.decline, &[]);
        b.switch_to_block(dispatch);

        let length = b.ins().isub(end, first);
        let key_base = address(b, self.keys, first);
        let weight_base = address(b, self.weights, first);
        let mut alternatives = Switch::new();
        let arms = (1..=MAX_SHORT_SEGMENT)
            .map(|width| {
                let block = b.create_block();
                alternatives.set_entry(u128::from(width), block);
                (width, block)
            })
            .collect::<Vec<_>>();
        alternatives.emit(b, length, long);
        for (width, block) in arms {
            b.switch_to_block(block);
            let mut keys = Vec::with_capacity(width as usize);
            for pair in 0..width / 2 {
                keys.extend(load_pair(b, key_base, (pair * 16) as i32));
            }
            if width % 2 != 0 {
                keys.push(
                    b.ins()
                        .load(types::I64, flags, key_base, ((width - 1) * 8) as i32),
                );
            }
            let result = self.terms(b, weight_base, &keys, 0, seed);
            b.ins().jump(store, &[result.into()]);
        }
        b.switch_to_block(long);
        let result = self.ordered(b, first, end, seed, None);
        b.ins().jump(store, &[result.into()]);

        b.switch_to_block(store);
        let destination = address(b, out, ordinal);
        b.ins().store(MemFlags::new(), answer, destination, 0);
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, next, rows as i64);
        b.ins().brif(more, row, &[next.into(), end.into()], done, &[]);
        b.switch_to_block(done);
    }

"""
assert source.count(needle) == 1
source = source.replace(needle, new + needle)
old = """                streams.fixed(b, out, seed, width, self.count, apple_silicon, None);
            }
        } else {
"""
new = """                streams.fixed(b, out, seed, width, self.count, apple_silicon, None);
            }
        } else if apple_silicon
            && let Some(table) = offsets
            // The declared stream capacity per result is a scheduling
            // estimate. Actual widths and all key checks remain dynamic.
            && self.terms <= self.count * MAX_SHORT_SEGMENT
        {
            streams.short_segments(b, table, out, seed, self.count, self.terms);
        } else {
"""
# Multiplication by four is safe under Fold::derive's MAX_CELLS bound.
assert source.count(old) == 1
path.write_text(source.replace(old, new))
