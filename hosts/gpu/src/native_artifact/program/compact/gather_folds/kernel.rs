//! Consume independent segments directly into one fresh matrix bank.
//! Bounds include every reached load. Decline abandons that entire bank,
//! leaving the caller's original cursor and all immutable inputs intact.
use super::{Fold, Segments};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, f64_arithmetic},
};
use cranelift_codegen::ir::{
    AbiParam, Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types,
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

impl Streams {
    // The initialized key span is proved before the leaf is entered.
    // Validate a short group in flags before the first indirect access.
    // A miss discards the private bank and replays the original cursor,
    // even when the failing key was the last in this group.
    fn admit(&self, b: &mut FunctionBuilder<'_>, keys: &[Value]) {
        let in_range = |b: &mut FunctionBuilder<'_>, key| {
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThan, key, self.length as i64)
        };
        let mut valid = in_range(b, keys[0]);
        for &key in &keys[1..] {
            let next = in_range(b, key);
            valid = b.ins().band(valid, next);
        }
        let load = b.create_block();
        b.ins().brif(valid, load, &[], self.decline, &[]);
        b.switch_to_block(load);
    }

    // Consecutive weights are already in source order. A group has one
    // or two complete pairs and each indirect key has been checked.
    fn paired_products(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: &[Value],
        offset: i32,
    ) -> [Option<Value>; 2] {
        debug_assert!(matches!(keys.len(), 2 | 4));
        self.admit(b, keys);
        let flags = MemFlags::new().with_readonly();
        let (first, second) = if keys.len() == 4 {
            let (low, high) = b
                .ins()
                .load_f64x2_pair(types::F64X2, flags, weights, offset);
            (low, Some(high))
        } else {
            (b.ins().load(types::F64X2, flags, weights, offset), None)
        };
        let mut positions = keys.chunks_exact(2);
        [Some(first), second].map(|source| {
            source.map(|left| {
                let pair = positions.next().unwrap();
                let a = address(b, self.values, pair[0]);
                let c = address(b, self.values, pair[1]);
                let low = b.ins().load(types::F64, flags, a, 0);
                let high = b.ins().load(types::F64, flags, c, 0);
                let right = b.ins().scalar_to_vector(types::F64X2, low);
                let right = b.ins().insertlane(right, high, 1);
                f64_arithmetic(b, Op::F64Mul, left, right)
            })
        })
    }

    fn terms(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: &[Value],
        offset: i32,
        mut sum: Value,
    ) -> Value {
        // The scalar cursor consumes both rounded products in order.
        if cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && matches!(keys.len(), 2 | 4)
        {
            for products in self
                .paired_products(b, weights, keys, offset)
                .into_iter()
                .flatten()
            {
                for lane in 0..2 {
                    let product = b.ins().extractlane(products, lane);
                    sum = f64_arithmetic(b, Op::F64Add, sum, product);
                }
            }
            return sum;
        }
        self.admit(b, keys);
        let flags = MemFlags::new().with_readonly();
        for (lane, &key) in keys.iter().enumerate() {
            let ptr = address(b, self.values, key);
            let right = b.ins().load(types::F64, flags, ptr, 0);
            let left = b
                .ins()
                .load(types::F64, flags, weights, offset + lane as i32 * 8);
            let product = f64_arithmetic(b, Op::F64Mul, left, right);
            sum = f64_arithmetic(b, Op::F64Add, sum, product);
        }
        sum
    }

    fn one_row(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: Value,
        seed: Value,
        width: u64,
    ) -> Value {
        let mut sum = seed;
        let flags = MemFlags::new().with_readonly();
        let mut lane = 0;
        if cfg!(all(target_arch = "aarch64", target_endian = "little")) {
            // Limit the live gathers and the dependent comparison chain
            // to two pairs. Neither paired read needs stronger alignment.
            let pair = |b: &mut FunctionBuilder<'_>, offset| {
                let raw = b.ins().load(types::I128, flags, keys, offset);
                b.ins().isplit(raw)
            };
            while lane + 3 < width {
                let offset = (lane * 8) as i32;
                let (first, second) = pair(b, offset);
                let (third, fourth) = pair(b, offset + 16);
                sum = self.terms(b, weights, &[first, second, third, fourth], offset, sum);
                lane += 4;
            }
            if lane + 1 < width {
                let offset = (lane * 8) as i32;
                let (first, second) = pair(b, offset);
                sum = self.terms(b, weights, &[first, second], offset, sum);
                lane += 2;
            }
        }
        for at in lane..width {
            let offset = (at * 8) as i32;
            let key = b.ins().load(types::I64, flags, keys, offset);
            sum = self.terms(b, weights, &[key], offset, sum);
        }
        sum
    }

    fn two_rows(
        &self,
        b: &mut FunctionBuilder<'_>,
        weights: Value,
        keys: Value,
        seed: Value,
        width: u64,
    ) -> Value {
        // Each accumulator lane is an independent source row. Check only
        // complete groups of two or four live keys, using the same bounds
        // and decline path as the scalar carry. An odd row stays separate.
        let flags = MemFlags::new().with_readonly();
        let rows = crate::native_artifact::program::codegen::ordered_rows::OrderedRows::new(b);
        let mut sum = b.ins().splat(types::F64X2, seed);
        for start in (0..width).step_by(4) {
            let block = (width - start).min(4);
            let [first, second] = [start, start + width].map(|index| {
                let pos = (index * 8) as i32;
                let raw = b.ins().load(types::I128, flags, keys, pos);
                let (a, c) = b.ins().isplit(raw);
                if block == 4 {
                    let raw = b.ins().load(types::I128, flags, keys, pos + 16);
                    let (d, e) = b.ins().isplit(raw);
                    self.paired_products(b, weights, &[a, c, d, e], pos)
                } else {
                    debug_assert_eq!(block, 2);
                    self.paired_products(b, weights, &[a, c], pos)
                }
            });
            for (a, c) in first
                .into_iter()
                .flatten()
                .zip(second.into_iter().flatten())
            {
                sum = rows.add(b, sum, [a, c]);
            }
            // Avoid keeping the operands of every checked group live at
            // the last branch in the unrolled row body.
            b.func.preserve_value_placement(sum);
        }
        sum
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
        let row = b.create_block();
        let done = b.create_block();
        let weights = b.append_block_param(row, types::I64);
        let keys = b.append_block_param(row, types::I64);
        let out = b.append_block_param(row, types::I64);
        let paired = cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && count >= 2
            && width.is_multiple_of(2);
        let step = if paired { 2 } else { 1 };
        let bulk = count / step * step;
        let stop = b.ins().iadd_imm(output, (bulk * 8) as i64);
        b.ins()
            .jump(row, &[self.weights.into(), self.keys.into(), output.into()]);
        b.switch_to_block(row);
        let sum = if paired {
            self.two_rows(b, weights, keys, seed, width)
        } else {
            self.one_row(b, weights, keys, seed, width)
        };
        b.ins().store(MemFlags::new(), sum, out, 0);
        let stride = (width * step * 8) as i64;
        let weights = b.ins().iadd_imm(weights, stride);
        let keys = b.ins().iadd_imm(keys, stride);
        let next = b.ins().iadd_imm(out, (step * 8) as i64);
        let more = b.ins().icmp(IntCC::NotEqual, next, stop);
        b.ins().brif(
            more,
            row,
            &[weights.into(), keys.into(), next.into()],
            done,
            &[],
        );
        b.switch_to_block(done);
        if bulk != count {
            let offset = (bulk * width * 8) as i64;
            let last_weights = b.ins().iadd_imm(self.weights, offset);
            let last_keys = b.ins().iadd_imm(self.keys, offset);
            let result = self.one_row(b, last_weights, last_keys, seed, width);
            b.ins().store(MemFlags::new(), result, stop, 0);
        }
    }

    fn ordered(
        &self,
        b: &mut FunctionBuilder<'_>,
        first: Value,
        end: Value,
        seed: Value,
        capacity: Option<u64>,
    ) -> Value {
        let body = b.create_block();
        let done = b.create_block();
        let index = b.append_block_param(body, types::I64);
        let sum = b.append_block_param(body, types::F64);
        let answer = b.append_block_param(done, types::F64);
        if let Some(limit) = capacity {
            if cfg!(all(target_arch = "aarch64", target_endian = "little")) && limit >= 2 {
                // Unsigned (end - 2) <= (limit - 2) also rejects end < 2.
                // Together these two comparisons prove both linear reads
                // and the remaining [first + 2, end) span without forming
                // a potentially wrapping cursor from an untrusted first.
                let last_pair = b.ins().iadd_imm(end, -2);
                let fits = b.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    last_pair,
                    (limit - 2) as i64,
                );
                let starts = b
                    .ins()
                    .icmp(IntCC::UnsignedLessThanOrEqual, first, last_pair);
                let admitted = b.ins().band(fits, starts);
                let pair = b.create_block();
                let check = b.create_block();
                b.ins().brif(admitted, pair, &[], check, &[]);
                b.switch_to_block(pair);
                let keys = address(b, self.keys, first);
                let raw = b
                    .ins()
                    .load(types::I128, MemFlags::new().with_readonly(), keys, 0);
                let (lo, hi) = b.ins().isplit(raw);
                let weights = address(b, self.weights, first);
                let updated = self.terms(b, weights, &[lo, hi], 0, seed);
                let next = b.ins().iadd_imm(first, 2);
                let more = b.ins().icmp(IntCC::NotEqual, next, end);
                b.ins().brif(
                    more,
                    body,
                    &[next.into(), updated.into()],
                    done,
                    &[updated.into()],
                );
                b.switch_to_block(check);
            }
            // Descending or empty segments do not access either stream,
            // even when their endpoints exceed the declared capacity.
            let active = b.ins().icmp(IntCC::UnsignedLessThan, first, end);
            let check = b.create_block();
            b.ins().brif(active, check, &[], done, &[seed.into()]);
            b.switch_to_block(check);
            let valid = b
                .ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, end, limit as i64);
            b.ins()
                .brif(valid, body, &[first.into(), seed.into()], self.decline, &[]);
        } else {
            b.ins().jump(body, &[first.into(), seed.into()]);
        }
        b.switch_to_block(body);
        let weights = address(b, self.weights, index);
        let keys = address(b, self.keys, index);
        let key = b
            .ins()
            .load(types::I64, MemFlags::new().with_readonly(), keys, 0);
        let updated = self.terms(b, weights, &[key], 0, sum);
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
            let (end, capacity) = match self.segments {
                Segments::Fixed(width) => (b.ins().iadd_imm(first, width as i64), None),
                Segments::Offsets(_) => {
                    let ptr = address(b, offsets.expect("proved offsets"), next);
                    (b.ins().load(types::I64, flags, ptr, 0), Some(self.terms))
                }
            };
            let sum = streams.ordered(b, first, end, seed, capacity);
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
