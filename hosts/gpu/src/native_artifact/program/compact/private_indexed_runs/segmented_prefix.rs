//! Ordered checked prefix sums over contiguous private segments.
use super::{Op, Run, Word, Words, ascending, cell_pointer, guard_sole_owner, span};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(super) fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    Some(match (op, operands) {
        (Op::U64Rem, [Ordinal, Bits(width)]) if *width >= 2 => PrefixRemainder(*width),
        (
            Op::U64Eq | Op::U64Ne,
            [PrefixRemainder(width), Bits(0)] | [Bits(0), PrefixRemainder(width)],
        ) => PrefixReset {
            width: *width,
            reset_when_true: op == Op::U64Eq,
        },
        (Op::U64Add, [Cell, PrefixPrevious] | [PrefixPrevious, Cell]) => PrefixSum,
        _ => return ascending(op, operands),
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Segments {
    pub(super) last: u64,
    pub(super) width: u64,
}

impl Segments {
    pub(super) fn new(last: u64, width: u64) -> Option<Self> {
        (width >= 2 && (2..=(isize::MAX / 8) as u64).contains(&last))
            .then_some(Self { last, width })
    }

    pub(super) fn emit(&self, run: &Run, b: &mut FunctionBuilder<'_>, words: &Words) {
        let cursor = words.read(b, run.cursor);
        let ordinal = b.ins().iadd_imm(cursor, -1);
        let mut valid = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, ordinal, self.last as i64);
        if let Some((slot, tag)) = run.tag {
            let actual = words.read(b, slot);
            let matches = b.ins().icmp_imm(IntCC::Equal, actual, tag as i64);
            valid = b.ins().band(valid, matches);
        }
        let zero = b.ins().iconst(types::I64, 0);
        let last = b.ins().iconst(types::I64, self.last as i64);
        let bytes = b.ins().iconst(types::I64, (self.last * 8) as i64);
        let destination = run.buffers.expect("proved prefix buffer").destination;
        let data = span(b, words, destination, zero, bytes, last);
        let valid = b.ins().band(valid, data.valid);
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        guard_sole_owner(b, data.owner, ordinary);

        let flags = MemFlags::new();
        let cell = cell_pointer(b, data.data, cursor);
        let offset = b.ins().urem_imm(ordinal, self.width as i64);
        let at_seed = b.ins().icmp_imm(IntCC::Equal, offset, 0);
        let previous = b.ins().iadd_imm(cell, -8);
        // A partial segment starts with the cell already completed by source.
        let seed = b.ins().select(at_seed, cell, previous);
        let width = b.ins().iconst(types::I64, self.width as i64);
        let remaining_segment = b.ins().isub(width, offset);
        let remaining_total = b.ins().isub(last, ordinal);
        let count = b.ins().umin(remaining_segment, remaining_total);
        let bytes = b.ins().ishl_imm(count, 3);
        let end = b.ins().iadd(cell, bytes);

        let segment = b.create_block();
        let update = b.create_block();
        for block in [segment, update] {
            b.append_block_param(block, types::I64);
            b.append_block_param(block, types::I64);
        }
        let advance = b.create_block();
        let resume = b.create_block();
        b.append_block_param(resume, types::I64);
        b.ins().jump(segment, &[seed.into(), end.into()]);

        b.switch_to_block(segment);
        let [seed, end] = b.block_params(segment).try_into().expect("segment bounds");
        if cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && (3..=MAX_PREFIX_WORDS).contains(&self.width)
            && self.last >= self.width
        {
            try_full_prefix(b, seed, end, self.width, advance);
        }
        let cell = b.ins().iadd_imm(seed, 8);
        let has_update = b.ins().icmp(IntCC::UnsignedLessThan, cell, end);
        let read_seed = b.create_block();
        b.ins().brif(has_update, read_seed, &[], advance, &[]);
        b.switch_to_block(read_seed);
        b.seal_block(read_seed);
        let prefix = b.ins().load(types::I64, flags, seed, 0);
        b.ins().jump(update, &[cell.into(), prefix.into()]);

        b.switch_to_block(update);
        let [cell, prefix] = b.block_params(update).try_into().expect("prefix state");
        let value = b.ins().load(types::I64, flags, cell, 0);
        let (sum, wrapped) = b.ins().uadd_overflow(value, prefix);
        let put = b.create_block();
        // Earlier stores are complete. Replay the first untouched cell in
        // the checked source path to report its original error and origin.
        b.ins().brif(wrapped, resume, &[cell.into()], put, &[]);
        b.switch_to_block(put);
        b.seal_block(put);
        b.ins().store(flags, sum, cell, 0);
        let cell = b.ins().iadd_imm(cell, 8);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, cell, end);
        b.ins()
            .brif(more, update, &[cell.into(), sum.into()], advance, &[]);
        b.seal_block(update);

        b.switch_to_block(advance);
        b.seal_block(advance);
        let remaining = b.ins().isub(data.limit, end);
        let full = b
            .ins()
            .iconst(types::I64, (self.width.min(self.last) * 8) as i64);
        let bytes = b.ins().umin(remaining, full);
        let next_end = b.ins().iadd(end, bytes);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, end, data.limit);
        b.ins().brif(
            more,
            segment,
            &[end.into(), next_end.into()],
            resume,
            &[end.into()],
        );
        b.seal_block(segment);

        b.switch_to_block(resume);
        b.seal_block(resume);
        let cell = b.block_params(resume)[0];
        let bytes = b.ins().isub(cell, data.data);
        let ordinal = b.ins().ushr_imm(bytes, 3);
        let cursor = b.ins().iadd_imm(ordinal, 1);
        words.write(b, run.cursor, cursor);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

// Limit the unrolled body and the number of live words at the range check.
// A segment has at most eight pairs in registers plus its two endpoints.
const MAX_PREFIX_WORDS: u64 = 16;

// A fresh segment, or a cursor just past its seed, exposes the full span.
// Verify all addends before the first store. Their bitwise union is an
// unsigned upper bound for each one, so every prefix also fits when
// width * union <= u64::MAX. A failed proof leaves the seed and cursor
// untouched for the original cell-by-cell checked loop.
fn try_full_prefix(
    b: &mut FunctionBuilder<'_>,
    seed: Value,
    end: Value,
    width: u64,
    advance: Block,
) {
    debug_assert!((3..=MAX_PREFIX_WORDS).contains(&width));
    let read = b.create_block();
    let scalar = b.create_block();
    let bytes = b.ins().isub(end, seed);
    let full = b.ins().icmp_imm(IntCC::Equal, bytes, (width * 8) as i64);
    b.ins().brif(full, read, &[], scalar, &[]);

    b.switch_to_block(read);
    b.seal_block(read);
    let flags = MemFlags::new();
    let mut values = Vec::with_capacity(width as usize);
    for pair in 0..width / 2 {
        let words = b.ins().load(types::I128, flags, seed, (pair * 16) as i32);
        let (lo, hi) = b.ins().isplit(words);
        values.extend([lo, hi]);
    }
    if width % 2 == 1 {
        values.push(
            b.ins()
                .load(types::I64, flags, seed, ((width - 1) * 8) as i32),
        );
    }
    // Keep the proof off the serial dependency chain of prefix additions.
    let mut unions = values.clone();
    let mut stride = 1;
    while stride < unions.len() {
        for i in (stride..unions.len()).step_by(2 * stride) {
            unions[i - stride] = b.ins().bor(unions[i - stride], unions[i]);
        }
        stride *= 2;
    }
    let fits = b.ins().icmp_imm(
        IntCC::UnsignedLessThanOrEqual,
        unions[0],
        (u64::MAX / width) as i64,
    );
    let write = b.create_block();
    b.ins().brif(fits, write, &[], scalar, &[]);

    b.switch_to_block(write);
    b.seal_block(write);
    let mut prefix = values[0];
    for (pair, chunk) in values[1..].chunks(2).enumerate() {
        let lo = b.ins().iadd(prefix, chunk[0]);
        let result = if let Some(&second) = chunk.get(1) {
            prefix = b.ins().iadd(lo, second);
            b.ins().iconcat(lo, prefix)
        } else {
            lo
        };
        b.ins().store(flags, result, seed, (8 + pair * 16) as i32);
    }
    b.ins().jump(advance, &[]);
    b.switch_to_block(scalar);
    b.seal_block(scalar);
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn complete_prefix_requires_a_safe_bound_before_any_store() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    for width in 3..=MAX_PREFIX_WORDS {
        let mut context = module.make_context();
        context.func.signature = module.make_signature();
        context.func.signature.params = vec![AbiParam::new(types::I64); 2];
        context
            .func
            .signature
            .returns
            .push(AbiParam::new(types::I64));
        let function = module
            .declare_anonymous_function(&context.func.signature)
            .unwrap();
        let mut frontend = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut frontend);
        let entry = b.create_block();
        let advance = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [seed, end] = b.block_params(entry).try_into().unwrap();
        try_full_prefix(&mut b, seed, end, width, advance);
        let no = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[no]);
        b.switch_to_block(advance);
        let yes = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[yes]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut context).unwrap();
        module.finalize_definitions().unwrap();
        type Apply = unsafe extern "C" fn(*mut u64, *const u64) -> u64;
        // SAFETY: the signature matches and the module outlives each call.
        let run: Apply = unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        let n = width as usize;
        let bound = u64::MAX / width;
        for start in [1, 2] {
            let mut varied = (0..start + n + 1)
                .map(|i| (i * i + 3) as u64)
                .collect::<Vec<_>>();
            let mut expected = varied.clone();
            for i in start + 1..start + n {
                expected[i] = expected[i - 1] + expected[i];
            }
            let ptr = varied.as_mut_ptr().wrapping_add(start);
            // SAFETY: the writable range has n words and no aliases.
            assert_eq!(unsafe { run(ptr, ptr.wrapping_add(n)) }, 1);
            assert_eq!(varied, expected);
            for bad in 0..=n {
                for len in [n - 1, n] {
                    let mut data = vec![u64::MAX; start + n + 1];
                    data[start..start + n].fill(bound);
                    if bad < n {
                        data[start + bad] = bound + 1;
                    }
                    let mut expected = data.clone();
                    let fits = bad == n && len == n;
                    if fits {
                        for i in 1..n {
                            expected[start + i] = bound * (i + 1) as u64;
                        }
                    }
                    let ptr = data.as_mut_ptr().wrapping_add(start);
                    // SAFETY: the writable range has n words and no aliases.
                    let took = unsafe { run(ptr, ptr.wrapping_add(len)) };
                    assert_eq!(took, u64::from(fits));
                    assert_eq!(data, expected, "width={width}, bad={bad}, len={len}");
                }
            }
        }
    }
}
