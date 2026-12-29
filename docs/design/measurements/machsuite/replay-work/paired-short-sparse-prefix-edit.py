from pathlib import Path
import sys

root=Path(sys.argv[1])
path=root/'hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel/padded_pairs.rs'
text=path.read_text()
start=text.index("        // Both routes need these terms.")
end=text.index("        b.switch_to_block(ordinary);",start)
text=text[:start]+"""        // Begin the checked gathers before probing the remaining words.
        // Keep the second pair in registers so a failed padding test can
        // use the very same weights and keys for the ordinary prefix.
        let (first_weights, first_keys) = Self::load_terms(b, &streams, 0);
        let first_sum = self.paired_terms(b, bias, first_weights, &first_keys, bound);
        let (next_weights, next_keys) = Self::load_terms(b, &streams, 16);
        let bits = streams.each_ref().map(|row| {
            Self::vector_padding_bits(b, [row.weights, row.keys], PADDING_PREFIX..width)
        });
        let either = b.ins().bor(bits[0], bits[1]);
        let either = b.ins().bor(either, unordered_term);

        let early = b.create_block();
        let second_pair = b.create_block();
        let classify = b.create_block();
        let exceptional = b.create_block();
        b.set_cold_block(exceptional);
        let ordinary = b.create_block();
        let padded = b.create_block();
        let padded_sum = b.append_block_param(padded, types::F64X2);
        let publish = b.create_block();
        let result = b.append_block_param(publish, types::F64X2);
        let next = b.create_block();

        // Only the canonical +0 weight and zero key are padding. The
        // shared test also includes the unchanged later suffix and the
        // hoisted classification of the zero product.
        let [left, right] = next_weights.map(|weight| {
            b.ins().bitcast(types::I64X2, MemFlags::new(), weight)
        });
        let weight_bits = b.ins().bor(left, right);
        let bits_from_second_pair = b.ins().bor(either, weight_bits);
        let any_weights = b.ins().vany_true(bits_from_second_pair);
        let [left, right] = next_keys.map(|[a, c]| b.ins().bor(a, c));
        let key_bits = b.ins().bor(left, right);
        let any_keys = b.ins().icmp_imm(IntCC::NotEqual, key_bits, 0);
        let active = b.ins().bor(any_weights, any_keys);
        b.ins().brif(active, second_pair, &[], early, &[]);

        b.switch_to_block(early);
        let first = b.ins().extractlane(first_sum, 0);
        let second = b.ins().extractlane(first_sum, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);
        b.ins().brif(ordered, padded, &[first_sum.into()], exceptional, &[]);

        b.switch_to_block(second_pair);
        let sums = self.paired_terms(b, first_sum, next_weights, &next_keys, bound);
        let first = b.ins().extractlane(sums, 0);
        let second = b.ins().extractlane(sums, 1);
        let ordered = b.ins().fcmp(FloatCC::Ordered, first, second);
        b.ins().brif(ordered, classify, &[], exceptional, &[]);

        b.switch_to_block(classify);
        let any = b.ins().vany_true(either);
        b.ins().brif(any, ordinary, &[], padded, &[sums.into()]);

        b.switch_to_block(padded);
        let pair = f64_arithmetic(b, Op::F64Add, padded_sum, zero_terms);
        b.ins().jump(publish, &[pair.into()]);

"""+text[end:]
start=text.index("    fn paired_prefix(")
end=text.index("    fn finish_suffix(",start)
text=text[:start]+"""    fn load_terms(
        b: &mut FunctionBuilder<'_>,
        streams: &[Self; 2],
        offset: i32,
    ) -> ([Value; 2], [[Value; 2]; 2]) {
        let flags = MemFlags::new().with_readonly();
        let weights = streams
            .each_ref()
            .map(|row| b.ins().load(types::F64X2, flags, row.weights, offset));
        let keys = streams.each_ref().map(|row| load_pair(b, row.keys, offset));
        (weights, keys)
    }

    fn paired_terms(
        &self,
        b: &mut FunctionBuilder<'_>,
        sum: Value,
        weights: [Value; 2],
        keys: &[[Value; 2]; 2],
        bound: Option<Value>,
    ) -> Value {
        self.check_keys(b, keys.as_flattened(), bound);
        let products = [0, 1].map(|row| self.pair_products(b, weights[row], &keys[row]));
        OrderedRows::new(b).apply(b, Op::F64Add, sum, products)
    }

"""+text[end:]
path.write_text(text)
