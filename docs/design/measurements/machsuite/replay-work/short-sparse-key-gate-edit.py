from pathlib import Path
import sys
path=Path(sys.argv[1])/'hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel/padded_pairs.rs'
s=path.read_text()
s=s.replace("""        let (first_weights, first_keys) = Self::load_terms(b, &streams, 0);
        let first_sum = self.paired_terms(b, bias, first_weights, &first_keys, bound);
        let (next_weights, next_keys) = Self::load_terms(b, &streams, 16);""","""        let flags = MemFlags::new().with_readonly();
        let [(first_a, next_a), (first_b, next_b)] = streams
            .each_ref()
            .map(|row| b.ins().load_f64x2_pair(types::F64X2, flags, row.weights, 0));
        let first_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 0));
        let first_sum = self.paired_terms(b, bias, [first_a, first_b], &first_keys, bound);
        let next_weights = [next_a, next_b];
        let next_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 16));""")
s=s.replace('        let early = b.create_block();\n', '        let check_weights = b.create_block();\n        let early = b.create_block();\n',1)
a=s.index('        // Only the canonical +0 weight and zero key')
c=s.index('        b.switch_to_block(early);',a)
s=s[:a]+"""        // Any nonzero key needs the ordinary prefix. When both key pairs
        // are zero, test the weights and the rest of the suffix together
        // before speculating an early result.
        let [left, right] = next_keys.map(|[a, c]| b.ins().bor(a, c));
        let key_bits = b.ins().bor(left, right);
        b.ins().brif(key_bits, second_pair, &[], check_weights, &[]);

        b.switch_to_block(check_weights);
        let [left, right] =
            next_weights.map(|weight| b.ins().bitcast(types::I64X2, MemFlags::new(), weight));
        let weights = b.ins().bor(left, right);
        let raw = b.ins().bor(either, weights);
        let active = b.ins().vany_true(raw);
        b.ins().brif(active, second_pair, &[], early, &[]);

"""+s[c:]
s=s.replace('let weights = b.ins().bor(left, right);\n        let raw = b.ins().bor(either, weights);','let weight_bits = b.ins().bor(left, right);\n        let raw = b.ins().bor(either, weight_bits);')
a=s.index('    fn load_terms(')
c=s.index('    fn paired_terms(',a)
s=s[:a]+s[c:]
path.write_text(s)
