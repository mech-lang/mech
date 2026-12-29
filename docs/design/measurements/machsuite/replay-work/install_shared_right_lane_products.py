"""Schedule shared-right row factors before indexed F64 multiplication."""
from pathlib import Path

codegen = Path("hosts/gpu/src/native_artifact/program/codegen")
ordered = codegen / "ordered_rows.rs"
src = ordered.read_text()
old = '''        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let [first, second] = contributions.map(|v| b.ins().bitcast(types::I8X16, flags, v));
        for mask in self.0 {
            let bytes = b.ins().shuffle(first, second, mask);
            let terms = b.ins().bitcast(types::F64X2, flags, bytes);
            sum = f64_arithmetic(b, op, sum, terms);
        }
        sum
    }
'''
new = '''        let rows = Self::row_bytes(b, contributions);
        for mask in self.0 {
            let terms = Self::term(b, rows, mask);
            sum = f64_arithmetic(b, op, sum, terms);
        }
        sum
    }

    /// Multiply two rows by the same ordered pair of right operands.
    /// The row shuffle depends only on the left loads. AArch64 can use
    /// a lane of the shared register without a separate broadcast.
    pub(in crate::native_artifact::program) fn add_shared_right(
        &self,
        b: &mut FunctionBuilder<'_>,
        mut sum: Value,
        inputs: [Value; 2],
        right: Value,
    ) -> Value {
        let rows = Self::row_bytes(b, inputs);
        for (lane, mask) in self.0.into_iter().enumerate() {
            let left = Self::term(b, rows, mask);
            let coefficient = b.ins().extractlane(right, lane as u8);
            let right = b.ins().splat(types::F64X2, coefficient);
            let product = f64_arithmetic(b, Op::F64Mul, left, right);
            sum = f64_arithmetic(b, Op::F64Add, sum, product);
        }
        sum
    }

    fn row_bytes(b: &mut FunctionBuilder<'_>, rows: [Value; 2]) -> [Value; 2] {
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        rows.map(|value| b.ins().bitcast(types::I8X16, flags, value))
    }

    fn term(b: &mut FunctionBuilder<'_>, [first, second]: [Value; 2], mask: Immediate) -> Value {
        let flags = MemFlags::new().with_endianness(Endianness::Little);
        let bytes = b.ins().shuffle(first, second, mask);
        b.ins().bitcast(types::F64X2, flags, bytes)
    }
'''
assert src.count(old) == 1
ordered.write_text(src.replace(old, new))

kernel = codegen / "numeric_map_dots/paired_terms.rs"
src = kernel.read_text()
old = '''    let common = load_pair(b, shared, Direction::Forward);
    let terms: [Value; 4] = std::array::from_fn(|row| {
        let (base, offset) = address(b, moving, row);
        let input = b.ins().load(types::F64X2, MemFlags::new(), base, offset);
        let (left, right) = if shared_is_left { (common, input) } else { (input, common) };
        f64_arithmetic(b, F64Mul, left, right)
    });
    let sum01 = rows.apply(b, F64Add, sum01, [terms[0], terms[1]]);
    let sum23 = rows.apply(b, F64Add, sum23, [terms[2], terms[3]]);
'''
new = '''    let common = load_pair(b, shared, Direction::Forward);
    let input = |b: &mut FunctionBuilder<'_>, row| {
        let (base, offset) = address(b, moving, row);
        b.ins().load(types::F64X2, MemFlags::new(), base, offset)
    };
    let [sum01, sum23] = if cfg!(all(target_arch = "aarch64", target_endian = "little"))
        && !shared_is_left
    {
        let [row0, row1, row2, row3] = std::array::from_fn(|row| input(b, row));
        [
            rows.add_shared_right(b, sum01, [row0, row1], common),
            rows.add_shared_right(b, sum23, [row2, row3], common),
        ]
    } else {
        let terms: [Value; 4] = std::array::from_fn(|row| {
            let input = input(b, row);
            let (left, right) = if shared_is_left { (common, input) } else { (input, common) };
            f64_arithmetic(b, F64Mul, left, right)
        });
        [
            rows.apply(b, F64Add, sum01, [terms[0], terms[1]]),
            rows.apply(b, F64Add, sum23, [terms[2], terms[3]]),
        ]
    };
'''
assert src.count(old) == 1
kernel.write_text(src.replace(old, new))

tests = codegen / "numeric_dot_core_tests.rs"
test = r'''
#[cfg(all(target_arch = "aarch64", target_endian = "little"))]
#[test]
fn ordered_four_row_streams_preserve_rounding_and_nan_operand_order() {
    use super::super::numeric_map_dots::paired_terms;

    let mut f = Function::new();
    f.signature.params = vec![AbiParam::new(types::I64); 7];
    let mut context = FunctionBuilderContext::new();
    {
        let mut b = FunctionBuilder::new(&mut f, &mut context);
        let entry = b.create_block();
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let [left, right, output, count, _, _, pitch] =
            <[Value; 7]>::try_from(b.block_params(entry)).unwrap();
        let rows = std::array::from_fn(|row| {
            let offset = b.ins().imul_imm(pitch, row as i64);
            b.ins().iadd(left, offset)
        });
        let sums = paired_terms::emit_four_contiguous_streams(&mut b, rows, right, count);
        for (row, sum) in sums.into_iter().enumerate() {
            b.ins().store(MemFlags::new(), sum, output, (row * 8) as i32);
        }
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
    }
    let (_candidate, after, assembly) = compile(f);
    let (_reference, before, _) = compile(function(4, false, false, false));
    assert!(!assembly.contains("fmadd") && !assembly.contains("fmla"));
    let patterns = [
        1e16f64.to_bits(),
        1.0f64.to_bits(),
        (-1e16f64).to_bits(),
        (-0.0f64).to_bits(),
        0,
        1,
        f64::INFINITY.to_bits(),
        f64::NEG_INFINITY.to_bits(),
        0x7ff8_0000_0000_0012,
        0xfff8_0000_0000_0057,
        0x7ff0_0000_0000_0031,
    ];
    const PITCH: usize = 23;
    const GUARD: u64 = 0xbad0_bad0_bad0_bad0;
    for pattern in [&patterns[..6], &patterns[..]] {
        for shift in 0..pattern.len() {
            let lhs: Vec<_> = (0..4 * PITCH + 1)
                .map(|i| f64::from_bits(pattern[(i + shift) % pattern.len()]))
                .collect();
            let rhs: Vec<_> = (0..18)
                .map(|i| f64::from_bits(pattern[(3 * i + 2 * shift) % pattern.len()]))
                .collect();
            for count in 0..=17 {
                let mut expected = [GUARD; 6];
                let mut actual = [GUARD; 6];
                for (call, out) in [(before, &mut expected), (after, &mut actual)] {
                    // SAFETY: all four row spans and the shared span are
                    // initialized. The output includes leading and trailing guards.
                    unsafe {
                        let (left, right) = if count == 0 {
                            (std::ptr::null(), std::ptr::null())
                        } else {
                            (lhs.as_ptr().add(1), rhs.as_ptr().add(1))
                        };
                        call(left, right, out.as_mut_ptr().add(1), count, 8, 8, (PITCH * 8) as u64);
                    }
                }
                assert_eq!(actual, expected, "{count} terms, shift {shift}");
                assert_eq!((actual[0], actual[5]), (GUARD, GUARD));
            }
        }
    }
}
'''
anchor = "#[test]\nfn symmetric_dot_carries_addresses_without_changing_bits()"
src = tests.read_text()
assert src.count(anchor) == 1
tests.write_text(src.replace(anchor, test.lstrip() + "\n" + anchor))
