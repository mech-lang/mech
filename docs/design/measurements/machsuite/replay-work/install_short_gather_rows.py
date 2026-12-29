"""Install the row-local checked suffix experiment on the published compiler."""
from pathlib import Path
import sys

variant = sys.argv[1]
assert variant == "cache-suffix"
kernel = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
text = kernel.read_text()
module = "mod padded_pairs;\n"
assert text.count(module) == 1
text = text.replace(module, module + "mod short_rows;\n")
dispatch = "                && !streamed_keys(width, self.count, streams.length)\n"
assert text.count(dispatch) == 1
text = text.replace(dispatch, "                && !short_rows::eligible(width, self.count, prefetch)\n" + dispatch)

start = '''        let mut sum = seed;
        let mut padded = None;'''
end = '''        b.ins().store(MemFlags::new(), sum, out, 0);
        let stride = (width * 8) as i64;'''
assert text.count(start) == text.count(end) == 1
first, rest = text.split(start)
numeric, last = rest.split(end)
fixed_row = '''    fn fixed_row(
        &self,
        b: &mut FunctionBuilder<'_>,
        [weights, keys]: [Value; 2],
        seed: Value,
        width: u64,
        count: u64,
        bound: Option<Value>,
        zero_product: Option<Value>,
    ) -> Value {
''' + start + numeric + '''        sum
    }

'''
body = '''        let bases = [weights, keys];
        let sum = if let Some(term) = zero_product
            && short_rows::eligible(width, count, prefetch)
        {
            self.short_fixed_row(b, bases, seed, width, count, bound, term)
        } else {
            self.fixed_row(b, bases, seed, width, count, bound, zero_product)
        };
'''
text = first + body + end + last
anchor = "    // The caller proves two adjacent offsets are readable."
assert text.count(anchor) == 1
text = text.replace(anchor, fixed_row + anchor)
kernel.write_text(text)

source = kernel.parent / "kernel/short_rows.rs"
assert not source.exists()
source.write_text(r'''//! Use one set of loaded row records to prove and evaluate the active prefix.
use super::{Streams, load_pair};
use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{
    InstBuilder, MemFlags, Value, condcodes::FloatCC, types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::NativeScalarOp as Op;

pub(super) fn eligible(width: u64, rows: u64, prefetch: bool) -> bool {
    prefetch && cfg!(target_endian = "little") && rows >= 2
        && width >= 8 && width.is_multiple_of(2)
}

impl Streams {
    pub(super) fn short_fixed_row(
        &self,
        b: &mut FunctionBuilder<'_>,
        [weights, keys]: [Value; 2],
        seed: Value,
        width: u64,
        rows: u64,
        bound: Option<Value>,
        term: Value,
    ) -> Value {
        let flags = MemFlags::new().with_readonly();
        let first_keys = load_pair(b, keys, 0);
        let first_weights = b.ins().load(types::F64X2, flags, weights, 0);
        self.check_keys(b, &first_keys, bound);
        let mut sum = self.add_pair(b, first_weights, &first_keys, seed);

        // All records are within the proved fixed row. Keep the same raw
        // packs for the suffix tests and for any remaining checked terms.
        let mut pairs = Vec::with_capacity((width / 2 - 1) as usize);
        let mut at = 2;
        while at + 3 < width {
            let offset = (at * 8) as i32;
            let (lo, hi) = b.ins().load_f64x2_pair(types::F64X2, flags, weights, offset);
            let (kl, kh) = b.ins().load_f64x2_pair(types::F64X2, flags, keys, offset);
            pairs.extend([(lo, kl), (hi, kh)]);
            at += 4;
        }
        if at < width {
            let offset = (at * 8) as i32;
            pairs.push((
                b.ins().load(types::F64X2, flags, weights, offset),
                b.ins().load(types::F64X2, flags, keys, offset),
            ));
        }
        let mut suffixes = Vec::with_capacity(pairs.len());
        for &(weight, key) in pairs.iter().rev() {
            let weight = b.ins().bitcast(types::I64X2, MemFlags::new(), weight);
            let key = b.ins().bitcast(types::I64X2, MemFlags::new(), key);
            let bits = b.ins().bor(key, weight);
            let remaining = suffixes.last().map_or(bits, |&tail| b.ins().bor(bits, tail));
            suffixes.push(remaining);
        }

        let padding = b.create_block();
        let pad_sum = b.append_block_param(padding, types::F64);
        let check = b.create_block();
        let computed = b.append_block_param(check, types::F64);
        for ((weight, key), raw_suffix) in pairs.into_iter().zip(suffixes.into_iter().rev()) {
            let active = b.ins().vany_true(raw_suffix);
            let gather = b.create_block();
            b.ins().brif(active, gather, &[], padding, &[sum.into()]);
            b.switch_to_block(gather);

            let key = b.ins().bitcast(types::I64X2, MemFlags::new(), key);
            let indices = [b.ins().extractlane(key, 0), b.ins().extractlane(key, 1)];
            self.check_keys(b, &indices, bound);
            sum = self.add_pair(b, weight, &indices, sum);
        }
        b.ins().jump(check, &[sum.into()]);
        b.switch_to_block(padding);
        // The omitted records all use canonical +0 and key zero. Apply
        // the product sign once so the first skipped addition still runs.
        let sum = f64_arithmetic(b, Op::F64Add, pad_sum, term);
        b.ins().jump(check, &[sum.into()]);

        b.switch_to_block(check);
        let replay = b.create_block();
        b.set_cold_block(replay);
        let finish = b.create_block();
        let exact = b.append_block_param(finish, types::F64);
        // A nonfinite value at key zero gives term a NaN marker. An
        // unordered intermediate is sticky through the remaining adds.
        // Resolve either case by replaying the row before its store.
        let ordered = b.ins().fcmp(FloatCC::Ordered, computed, computed);
        b.ins().brif(ordered, finish, &[computed.into()], replay, &[]);
        b.switch_to_block(replay);
        let sum = self.fixed_row(b, [weights, keys], seed, width, rows, bound, Some(term));
        b.ins().jump(finish, &[sum.into()]);
        b.switch_to_block(finish);
        exact
    }
}
''')
