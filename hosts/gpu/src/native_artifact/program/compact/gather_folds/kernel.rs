//! Consume independent segments directly into one fresh matrix bank.
//! Bounds include every reached load. Decline abandons that entire bank,
//! leaving the caller's original cursor and all immutable inputs intact.
use super::{Fold, Segments};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, f64_arithmetic},
};
use cranelift_codegen::ir::{
    AbiParam, Block, Endianness, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift_module::{FuncId, Module};
use mech_engine::native_artifact::NativeScalarOp as Op;

// Bound code growth. Longer fixed segments use the same ordered scalar
// loop as dynamically delimited segments.
const MAX_UNROLLED_TERMS: u64 = 16;

fn address(b: &mut FunctionBuilder<'_>, base: Value, index: Value) -> Value {
    let bytes = b.ins().ishl_imm(index, 3);
    b.ins().iadd(base, bytes)
}

struct Streams {
    weights: Value,
    keys: Value,
    values: Value,
    length: u64,
    decline: Block,
}

// A fixed segment visits every key exactly once. For short segments
// validate the immutable key stream in one vector pass before the first
// indirect load. Dynamic segments may skip keys, so keep per-key checks.
#[derive(Clone, Copy)]
enum KeyBounds {
    PerTerm,
    CheckedSpan,
}

const KEYS_PER_STEP: u64 = 16;

fn key_peaks(b: &mut FunctionBuilder<'_>, base: Value, mut peaks: [Value; 4]) -> [Value; 4] {
    let flags = MemFlags::new().with_readonly();
    let little = MemFlags::new().with_endianness(Endianness::Little);
    for pair in 0..4 {
        // Paired vector transfers carry bits, with no numeric conversion.
        let (first, second) = b
            .ins()
            .load_f64x2_pair(types::F64X2, flags, base, pair * 32);
        let index = (pair as usize % 2) * 2;
        for (lane, value) in [first, second].into_iter().enumerate() {
            let halves = b.ins().bitcast(types::I32X4, little, value);
            let peak = &mut peaks[index + lane];
            *peak = b.ins().umax(*peak, halves);
        }
    }
    peaks
}

impl Streams {
    fn guard_fixed_keys(&self, b: &mut FunctionBuilder<'_>, terms: u64) -> KeyBounds {
        if !cfg!(all(target_arch = "aarch64", target_endian = "little"))
            || !(1..=(1u64 << 32)).contains(&self.length)
            || terms < 2 * KEYS_PER_STEP
        {
            return KeyBounds::PerTerm;
        }

        // Each U64 key has a low U32 lane and a high U32 lane. Since
        // length - 1 fits in U32, all high lanes must be zero and all low
        // lanes must be at most length - 1. Unsigned maxima prove both.
        let zero = b.ins().iconst(types::I32, 0);
        let initial = b.ins().splat(types::I32X4, zero);
        let groups = b.ins().iconst(types::I64, (terms / KEYS_PER_STEP) as i64);
        let body = b.create_block();
        let finish = b.create_block();
        let ptr = b.append_block_param(body, types::I64);
        let left = b.append_block_param(body, types::I64);
        let peaks = [(); 4].map(|_| b.append_block_param(body, types::I32X4));
        let args = |ptr, n, [w, x, y, z]: [Value; 4]| [ptr, n, w, x, y, z].map(Into::into);
        b.ins().jump(body, &args(self.keys, groups, [initial; 4]));
        b.switch_to_block(body);
        let mut peaks = key_peaks(b, ptr, peaks);
        let next = b.ins().iadd_imm(ptr, (8 * KEYS_PER_STEP) as i64);
        let remaining = b.ins().iadd_imm(left, -1);
        b.ins()
            .brif(remaining, body, &args(next, remaining, peaks), finish, &[]);
        b.switch_to_block(finish);
        if !terms.is_multiple_of(KEYS_PER_STEP) {
            // Overlap is harmless for a maximum. End at the last *used*
            // key, even when the input arrays have additional capacity.
            let tail = b
                .ins()
                .iadd_imm(self.keys, ((terms - KEYS_PER_STEP) * 8) as i64);
            peaks = key_peaks(b, tail, peaks);
        }
        let lo = b.ins().umax(peaks[0], peaks[1]);
        let hi = b.ins().umax(peaks[2], peaks[3]);
        let peak = b.ins().umax(lo, hi);
        let max = b.ins().iconst(types::I64, (self.length - 1) as i64);
        let repeated = b.ins().splat(types::I64X2, max);
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let limit = b.ins().bitcast(types::I32X4, flags, repeated);
        let invalid = b.ins().icmp(IntCC::UnsignedGreaterThan, peak, limit);
        let bad = b.ins().vany_true(invalid);
        let ok = b.create_block();
        b.ins().brif(bad, self.decline, &[], ok, &[]);
        b.switch_to_block(ok);
        KeyBounds::CheckedSpan
    }

    fn term(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: Value,
        offset: i32,
        sum: Value,
        bounds: KeyBounds,
    ) -> Value {
        let flags = MemFlags::new().with_readonly();
        let key = b.ins().load(types::I64, flags, keys, offset);
        // key < length also proves key + 1 cannot overflow in the
        // original one-based subscript. Never issue an unchecked gather.
        if let KeyBounds::PerTerm = bounds {
            let valid = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, key, self.length as i64);
            let load = b.create_block();
            b.ins().brif(valid, load, &[], self.decline, &[]);
            b.switch_to_block(load);
        }
        let ptr = address(b, self.values, key);
        let right = b.ins().load(types::F64, flags, ptr, 0);
        let left = b.ins().load(types::F64, flags, weights, offset);
        let product = f64_arithmetic(b, Op::F64Mul, left, right);
        f64_arithmetic(b, Op::F64Add, sum, product)
    }

    // Carry the two linear bases rather than reconstructing a shifted
    // address for every lane. The count and byte stride are proved together.
    fn fixed(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        seed: Value,
        width: u64,
        count: u64,
    ) {
        let bounds = self.guard_fixed_keys(b, width * count);
        let row = b.create_block();
        let done = b.create_block();
        let weights = b.append_block_param(row, types::I64);
        let keys = b.append_block_param(row, types::I64);
        let out = b.append_block_param(row, types::I64);
        let stop = b.ins().iadd_imm(output, (count * 8) as i64);
        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);
        b.switch_to_block(row);
        let mut sum = seed;
        for lane in 0..width {
            sum = self.term(b, weights, keys, (lane * 8) as i32, sum, bounds);
        }
        b.ins().store(MemFlags::new(), sum, out, 0);
        let stride = (width * 8) as i64;
        let weights = b.ins().iadd_imm(weights, stride);
        let keys = b.ins().iadd_imm(keys, stride);
        let next = b.ins().iadd_imm(out, 8);
        let more = b.ins().icmp(IntCC::NotEqual, next, stop);
        b.ins().brif(
            more,
            row,
            &[weights.into(), keys.into(), next.into()],
            done,
            &[],
        );
        b.switch_to_block(done);
    }

    fn ordered(&self, b: &mut FunctionBuilder<'_>, first: Value, end: Value, seed: Value) -> Value {
        let body = b.create_block();
        let done = b.create_block();
        let index = b.append_block_param(body, types::I64);
        let sum = b.append_block_param(body, types::F64);
        let answer = b.append_block_param(done, types::F64);
        b.ins().jump(body, &[first.into(), seed.into()]);
        b.switch_to_block(body);
        let weights = address(b, self.weights, index);
        let keys = address(b, self.keys, index);
        let updated = self.term(b, weights, keys, 0, sum, KeyBounds::PerTerm);
        let next = b.ins().iadd_imm(index, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, end);
        b.ins().brif(
            more,
            body,
            &[next.into(), updated.into()],
            done,
            &[updated.into()],
        );
        b.switch_to_block(done);
        answer
    }
}

impl Fold {
    pub(in crate::native_artifact::program::compact) fn summary(
        &self,
        site: usize,
    ) -> serde_json::Value {
        let width = match self.segments {
            Segments::Fixed(width) => Some(width),
            Segments::Offsets(_) => None,
        };
        serde_json::json!({"header":site, "rows":self.count, "fixed_width":width,
            "unrolled":width.is_some_and(|n|n<=MAX_UNROLLED_TERMS),
            "term_capacity":self.terms, "gather_length":self.length, "seed_bits":self.seed})
    }

    pub(in crate::native_artifact::program::compact) fn define<M: Module>(
        &self,
        module: &mut M,
    ) -> Result<FuncId, NativeCompileError> {
        let mut signature = module.make_signature();
        signature.params = vec![AbiParam::new(types::I64); 1 + self.inputs().len()];
        signature.returns.push(AbiParam::new(types::I64));
        let function = module
            .declare_anonymous_function(&signature)
            .map_err(backend)?;
        let mut context = module.make_context();
        context.func.signature = signature;
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        self.emit(&mut b, entry);
        b.seal_all_blocks();
        b.finalize();
        context.verify(module.isa()).map_err(backend)?;
        module
            .define_function(function, &mut context)
            .map_err(backend)?;
        Ok(function)
    }

    fn emit(&self, b: &mut FunctionBuilder<'_>, entry: Block) {
        let decline = b.create_block();
        b.set_cold_block(decline);
        let args = b.block_params(entry);
        let out = args[0];
        let streams = Streams {
            weights: args[1],
            keys: args[2],
            values: args[3],
            length: self.length,
            decline,
        };
        let offsets = args.get(4).copied();
        let flags = MemFlags::new().with_readonly();
        let zero = b.ins().iconst(types::I64, 0);
        let bits = b.ins().iconst(types::I64, self.seed as i64);
        let seed = b.ins().bitcast(types::F64, MemFlags::new(), bits);
        if let Segments::Fixed(width) = self.segments
            && width <= MAX_UNROLLED_TERMS
        {
            streams.fixed(b, out, seed, width, self.count);
        } else {
            let start = match offsets {
                Some(table) => b.ins().load(types::I64, flags, table, 0),
                None => zero,
            };
            let row = b.create_block();
            let store = b.create_block();
            let done = b.create_block();
            let ordinal = b.append_block_param(row, types::I64);
            let first = b.append_block_param(row, types::I64);
            let answer = b.append_block_param(store, types::F64);
            b.ins().jump(row, &[zero.into(), start.into()]);
            b.switch_to_block(row);
            let next = b.ins().iadd_imm(ordinal, 1);
            let (end, sum) = match self.segments {
                Segments::Fixed(width) => {
                    let end = b.ins().iadd_imm(first, width as i64);
                    (end, streams.ordered(b, first, end, seed))
                }
                Segments::Offsets(_) => {
                    let ptr = address(b, offsets.expect("proved offsets"), next);
                    let end = b.ins().load(types::I64, flags, ptr, 0);
                    // Empty and descending intervals have no subscript checks
                    // and preserve the exact seed, even for extreme offsets.
                    let active = b.ins().icmp(IntCC::UnsignedLessThan, first, end);
                    let check = b.create_block();
                    b.ins().brif(active, check, &[], store, &[seed.into()]);
                    b.switch_to_block(check);
                    let valid =
                        b.ins()
                            .icmp_imm(IntCC::UnsignedLessThanOrEqual, end, self.terms as i64);
                    let run = b.create_block();
                    b.ins().brif(valid, run, &[], decline, &[]);
                    b.switch_to_block(run);
                    (end, streams.ordered(b, first, end, seed))
                }
            };
            b.ins().jump(store, &[sum.into()]);
            b.switch_to_block(store);
            let ptr = address(b, out, ordinal);
            b.ins().store(MemFlags::new(), answer, ptr, 0);
            let more = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThan, next, self.count as i64);
            b.ins()
                .brif(more, row, &[next.into(), end.into()], done, &[]);
            b.switch_to_block(done);
        }
        b.ins().return_(&[zero]);
        b.switch_to_block(decline);
        let miss = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[miss]);
    }
}
