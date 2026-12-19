//! Add each constant-width group of offsets to an initialized private array.
use super::{Buffers, Op, Run, Word, Words, ascending, guard_sole_owner, span};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;

pub(super) fn primitive(op: Op, operands: &[Word]) -> Option<Word> {
    use Word::*;
    Some(match (op, operands) {
        (Op::U64Div, [Ordinal, Bits(width)]) if *width >= 2 => GroupNumber(*width),
        (Op::U64Add, [GroupNumber(width), Bits(1)] | [Bits(1), GroupNumber(width)]) => {
            GroupIndex(*width)
        }
        (Op::U64Add, [Cell, Offset(width)] | [Offset(width), Cell]) => Added(*width),
        _ => return ascending(op, operands),
    })
}

#[derive(Clone, Copy)]
pub(super) struct Grouping {
    pub(super) last: u64,
    pub(super) width: u64,
}

impl Grouping {
    pub(super) fn new(last: u64, width: u64) -> Option<Self> {
        (width >= 2 && (1..=(isize::MAX as u64 / 8)).contains(&last))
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
        let Buffers {
            source,
            destination,
        } = run.buffers.expect("proved addition buffers");
        let destination = span(b, words, destination, zero, bytes, last);
        let groups = self.last.div_ceil(self.width);
        let last_group = b.ins().iconst(types::I64, groups as i64);
        let offset_bytes = b.ins().iconst(types::I64, (groups * 8) as i64);
        let source = span(b, words, source, zero, offset_bytes, last_group);
        let before = b.ins().icmp(
            IntCC::UnsignedLessThanOrEqual,
            source.limit,
            destination.lower,
        );
        let after = b.ins().icmp(
            IntCC::UnsignedLessThanOrEqual,
            destination.limit,
            source.lower,
        );
        let disjoint = b.ins().bor(before, after);
        let different_owner = b
            .ins()
            .icmp(IntCC::NotEqual, source.owner, destination.owner);
        for check in [source.valid, destination.valid, disjoint, different_owner] {
            valid = b.ins().band(valid, check);
        }
        let inspect = b.create_block();
        let ordinary = b.create_block();
        b.ins().brif(valid, inspect, &[], ordinary, &[]);
        b.switch_to_block(inspect);
        b.seal_block(inspect);
        guard_sole_owner(b, destination.owner, ordinary);

        let group = b.ins().udiv_imm(ordinal, self.width as i64);
        let consumed = b.ins().imul_imm(group, self.width as i64);
        let in_group = b.ins().isub(ordinal, consumed);
        let width = b.ins().iconst(types::I64, self.width as i64);
        let first_count = b.ins().isub(width, in_group);
        let group_bytes = b.ins().ishl_imm(group, 3);
        let offsets = b.ins().iadd(source.data, group_bytes);
        let cell_bytes = b.ins().ishl_imm(ordinal, 3);
        let first_cell = b.ins().iadd(destination.data, cell_bytes);

        let next_group = b.create_block();
        for _ in 0..3 {
            b.append_block_param(next_group, types::I64);
        }
        let resume = b.create_block();
        b.append_block_param(resume, types::I64);
        b.ins().jump(
            next_group,
            &[first_cell.into(), offsets.into(), first_count.into()],
        );

        b.switch_to_block(next_group);
        let [cell, offset, group_count] =
            b.block_params(next_group).try_into().expect("group lanes");
        let remaining = b.ins().isub(destination.limit, cell);
        let remaining = b.ins().ushr_imm(remaining, 3);
        let count = b.ins().umin(remaining, group_count);
        let group_bytes = b.ins().ishl_imm(count, 3);
        let limit = b.ins().iadd(cell, group_bytes);
        let bias = b.ins().load(types::I64, MemFlags::new(), offset, 0);

        emit_group(b, cell, limit, count, bias, resume, *self);
        let offset = b.ins().iadd_imm(offset, 8);
        let more = b
            .ins()
            .icmp(IntCC::UnsignedLessThan, limit, destination.limit);
        b.ins().brif(
            more,
            next_group,
            &[limit.into(), offset.into(), width.into()],
            resume,
            &[limit.into()],
        );
        b.seal_block(next_group);

        b.switch_to_block(resume);
        b.seal_block(resume);
        let cell = b.block_params(resume)[0];
        let byte = b.ins().isub(cell, destination.data);
        let index = b.ins().ushr_imm(byte, 3);
        let cursor = b.ins().iadd_imm(index, 1);
        words.write(b, run.cursor, cursor);
        b.ins().jump(ordinary, &[]);
        b.switch_to_block(ordinary);
        b.seal_block(ordinary);
    }
}

fn emit_group(
    b: &mut FunctionBuilder<'_>,
    cell: Value,
    limit: Value,
    count: Value,
    bias: Value,
    resume: Block,
    group: Grouping,
) {
    let done = b.create_block();
    if cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && group.width <= group.last
        && packed_width(group.width)
    {
        try_packed_group(b, cell, count, bias, group.width, done);
    }
    let pairs = b.create_block();
    b.append_block_param(pairs, types::I64);
    let tail = b.create_block();
    b.append_block_param(tail, types::I64);
    let pair_bias = b.ins().splat(types::I64X2, bias);
    let has_pair = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, count, 2);
    b.ins()
        .brif(has_pair, pairs, &[cell.into()], tail, &[cell.into()]);

    b.switch_to_block(pairs);
    let cell = b.block_params(pairs)[0];
    let flags = MemFlags::new();
    let old = b.ins().load(types::I64X2, flags, cell, 0);
    let sum = b.ins().iadd(old, pair_bias);
    let wrapped = b.ins().icmp(IntCC::UnsignedLessThan, sum, old);
    let wrapped = b.ins().vany_true(wrapped);
    let put = b.create_block();
    // Leave both lanes untouched on wrap. The original native state
    // resumes at the first lane and reports any failure in source order.
    b.ins().brif(wrapped, resume, &[cell.into()], put, &[]);
    b.switch_to_block(put);
    b.seal_block(put);
    b.ins().store(flags, sum, cell, 0);
    let cell = b.ins().iadd_imm(cell, 16);
    let left = b.ins().isub(limit, cell);
    let has_pair = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, left, 16);
    b.ins()
        .brif(has_pair, pairs, &[cell.into()], tail, &[cell.into()]);
    b.seal_block(pairs);

    b.switch_to_block(tail);
    b.seal_block(tail);
    let cell = b.block_params(tail)[0];
    let has_cell = b.ins().icmp(IntCC::UnsignedLessThan, cell, limit);
    let scalar = b.create_block();
    b.ins().brif(has_cell, scalar, &[], done, &[]);
    b.switch_to_block(scalar);
    b.seal_block(scalar);
    let old = b.ins().load(types::I64, flags, cell, 0);
    let (sum, wrapped) = b.ins().uadd_overflow(old, bias);
    let put = b.create_block();
    b.ins().brif(wrapped, resume, &[cell.into()], put, &[]);
    b.switch_to_block(put);
    b.seal_block(put);
    b.ins().store(flags, sum, cell, 0);
    b.ins().jump(done, &[]);
    b.switch_to_block(done);
    b.seal_block(done);
}

// Four words share one pair of vector loads and stores. Cap the number
// of live results at eight vectors while the overflow masks are reduced.
const WORDS_PER_PAIR: u64 = 4;
const MAX_PAIRS: u64 = 4;

fn packed_width(width: u64) -> bool {
    width.is_multiple_of(WORDS_PER_PAIR) && (1..=MAX_PAIRS).contains(&(width / WORDS_PER_PAIR))
}

// Each cell is read once and the offset is invariant. Validate the OR of
// the unsigned wrap masks before any store. A failing group re-enters the
// checked pair loop at its original cursor, preserving the exact successful
// prefix and error origin. The FP pair instructions transfer raw bits.
fn try_packed_group(
    b: &mut FunctionBuilder<'_>,
    cell: Value,
    count: Value,
    bias: Value,
    width: u64,
    done: Block,
) {
    use cranelift_codegen::ir::Endianness;

    debug_assert!(packed_width(width));
    let packed = b.create_block();
    let ordinary = b.create_block();
    let full = b.ins().icmp_imm(IntCC::Equal, count, width as i64);
    b.ins().brif(full, packed, &[], ordinary, &[]);
    b.switch_to_block(packed);
    b.seal_block(packed);
    let flags = MemFlags::new();
    let lanes = flags.with_endianness(Endianness::Little);
    let addend = b.ins().splat(types::I64X2, bias);
    let mut results = Vec::with_capacity((width / WORDS_PER_PAIR) as usize);
    let mut masks = Vec::with_capacity((width / WORDS_PER_PAIR) as usize);
    for index in 0..width / WORDS_PER_PAIR {
        let offset = (index * 32) as i32;
        let (lo, hi) = b.ins().load_f64x2_pair(types::F64X2, flags, cell, offset);
        let [(low, low_wrap), (high, high_wrap)] = [lo, hi].map(|value| {
            let old = b.ins().bitcast(types::I64X2, lanes, value);
            let sum = b.ins().iadd(old, addend);
            let wrapped = b.ins().icmp(IntCC::UnsignedLessThan, sum, old);
            (b.ins().bitcast(types::F64X2, lanes, sum), wrapped)
        });
        results.push((offset, low, high));
        masks.push(b.ins().bor(low_wrap, high_wrap));
    }
    let mask = masks
        .into_iter()
        .reduce(|x, y| b.ins().bor(x, y))
        .expect("at least one pair");
    let overflow = b.ins().vany_true(mask);
    let store = b.create_block();
    b.ins().brif(overflow, ordinary, &[], store, &[]);
    b.switch_to_block(store);
    b.seal_block(store);
    for (offset, lo, hi) in results {
        b.ins().store_f64x2_pair(flags, lo, hi, cell, offset);
    }
    b.ins().jump(done, &[]);
    b.switch_to_block(ordinary);
    b.seal_block(ordinary);
}

#[cfg(all(test, target_arch = "aarch64", target_endian = "little"))]
#[test]
fn packed_group_checks_all_lanes_before_publication() {
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Module, default_libcall_names};

    let builder =
        JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap();
    let mut module = JITModule::new(builder);
    assert!(!packed_width(0) && !packed_width(3) && !packed_width(20));
    for width in [4, 8, 12, 16] {
        assert!(packed_width(width));
        let mut context = module.make_context();
        context.func.signature = module.make_signature();
        context.func.signature.params = vec![AbiParam::new(types::I64); 3];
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
        let [cell, count, bias] = b.block_params(entry).try_into().unwrap();
        try_packed_group(&mut b, cell, count, bias, width, advance);
        let no = b.ins().iconst(types::I64, 0);
        b.ins().return_(&[no]);
        b.switch_to_block(advance);
        let yes = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[yes]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(function, &mut context).unwrap();
        module.finalize_definitions().unwrap();
        type Apply = unsafe extern "C" fn(*mut u64, u64, u64) -> u64;
        // SAFETY: the signature matches and the module outlives each call.
        let run: Apply = unsafe { std::mem::transmute(module.get_finalized_function(function)) };
        let n = width as usize;
        for start in [1, 2] {
            for offset in [0, 1, 37, 1 << 63, u64::MAX] {
                for bad in 0..=n {
                    for len in [width - 1, width] {
                        let mut data = vec![0x5a; start + n + 1];
                        for (i, v) in data[start..start + n].iter_mut().enumerate() {
                            *v = (u64::MAX - offset).saturating_sub(i as u64);
                        }
                        if bad < n {
                            data[start + bad] = u64::MAX;
                        }
                        let mut expected = data.clone();
                        let fits = len == width && (bad == n || offset == 0);
                        if fits {
                            for word in &mut expected[start..start + n] {
                                *word = word.checked_add(offset).unwrap();
                            }
                        }
                        // SAFETY: at least len writable words follow the pointer.
                        let took =
                            unsafe { run(data.as_mut_ptr().wrapping_add(start), len, offset) };
                        assert_eq!(took, u64::from(fits));
                        assert_eq!(
                            data, expected,
                            "width={width}, bad={bad}, offset={offset}, len={len}"
                        );
                    }
                }
            }
        }
    }
}
