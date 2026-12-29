from pathlib import Path
p = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel/padded_pairs.rs")
text = p.read_text()
old = """        let either = b.ins().bor(bits[0], bits[1]);
        let either = b.ins().bor(either, unordered_term);
        let first = b.ins().extractlane(sums, 0);
        let second = b.ins().extractlane(sums, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);

        let classify = b.create_block();
        let exceptional = b.create_block();
        b.set_cold_block(exceptional);
        let ordinary = b.create_block();
        let padded = b.create_block();
        let publish = b.create_block();
        let result = b.append_block_param(publish, types::F64X2);
        let next = b.create_block();
        b.ins().brif(ordered, classify, &[], exceptional, &[]);

        b.switch_to_block(classify);
        let any = b.ins().vany_true(either);
        b.ins().brif(any, ordinary, &[], padded, &[]);

        b.switch_to_block(padded);
        let pair = f64_arithmetic(b, Op::F64Add, sums, zero_terms);
        b.ins().jump(publish, &[pair.into()]);

        b.switch_to_block(ordinary);
        let results"""
new = """        let either = b.ins().bor(bits[0], bits[1]);
        let either = b.ins().bor(either, unordered_term);
        // Equality with itself certifies each prefix carry is ordered.
        // Include both lane checks in the same raw padding predicate.
        // The padded path avoids extracting the two scalar carries.
        let ordered = b.ins().fcmp(FloatCC::Equal, sums, sums);
        let rejected = b.ins().bor_not(either, ordered);
        let any = b.ins().vany_true(rejected);
        let remaining = b.create_block();
        let padded = b.create_block();
        let exceptional = b.create_block();
        b.set_cold_block(exceptional);
        let ordinary = b.create_block();
        let publish = b.create_block();
        let result = b.append_block_param(publish, types::F64X2);
        let next = b.create_block();
        b.ins().brif(any, remaining, &[], padded, &[]);

        b.switch_to_block(padded);
        let pair = f64_arithmetic(b, Op::F64Add, sums, zero_terms);
        b.ins().jump(publish, &[pair.into()]);

        b.switch_to_block(remaining);
        let first = b.ins().extractlane(sums, 0);
        let second = b.ins().extractlane(sums, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);
        b.ins().brif(ordered, ordinary, &[], exceptional, &[]);
        b.switch_to_block(ordinary);
        let results"""
assert text.count(old) == 1
p.write_text(text.replace(old, new))
