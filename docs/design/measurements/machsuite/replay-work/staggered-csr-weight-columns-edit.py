from pathlib import Path

kernel = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
source = kernel.read_text()
before = """    fn pair_products(&self, b: &mut FunctionBuilder<'_>, left: Value, pair: &[Value]) -> Value {
        let flags = MemFlags::new().with_readonly();
        let a = address(b, self.values, pair[0]);
        let c = address(b, self.values, pair[1]);
        let low = b.ins().load(types::F64, flags, a, 0);
        let high = b.ins().load(types::F64, flags, c, 0);
        let right = b.ins().scalar_to_vector(types::F64X2, low);
        let right = b.ins().insertlane(right, high, 1);
        f64_arithmetic(b, Op::F64Mul, left, right)
    }
"""
after = """    fn gather_pair(&self, b: &mut FunctionBuilder<'_>, [first, second]: [Value; 2]) -> Value {
        let flags = MemFlags::new().with_readonly();
        let a = address(b, self.values, first);
        let c = address(b, self.values, second);
        let low = b.ins().load(types::F64, flags, a, 0);
        let high = b.ins().load(types::F64, flags, c, 0);
        let pair = b.ins().scalar_to_vector(types::F64X2, low);
        b.ins().insertlane(pair, high, 1)
    }

    fn pair_products(&self, b: &mut FunctionBuilder<'_>, left: Value, pair: &[Value]) -> Value {
        let right = self.gather_pair(b, [pair[0], pair[1]]);
        f64_arithmetic(b, Op::F64Mul, left, right)
    }
"""
assert source.count(before) == 1
source = source.replace(before, after)
first = source.index("        let flags = MemFlags::new().with_readonly();", source.index("    fn adjacent("))
stop = source.index("        [(0, first, middle),", first)
source = source[:first] + """        let flags = MemFlags::new().with_readonly();
        let keys = [first, middle].map(|start| {
            let ptr = address(b, self.keys, start);
            load_pair(b, ptr, 0)
        });
        // Both linear spans are already admitted. Transpose the weight
        // pairs before the key check so a gather can feed its product
        // and ordered addition without a shuffle between them.
        let weights = [first, middle].map(|start| {
            let ptr = address(b, self.weights, start);
            b.ins().load(types::F64X2, flags, ptr, 0)
        });
        let rows = OrderedRows::new(b);
        let weights = rows.columns(b, weights);
        for weight in weights {
            b.func.preserve_value_placement(weight);
        }
        self.check_keys(b, keys.as_flattened(), None);
        let mut sums = b.ins().splat(types::F64X2, seed);
        // Lane zero stays in the first row and lane one in the next.
        // Each accumulator observes its first term before its second.
        let [[first_a, second_a], [first_b, second_b]] = keys;
        for (weight, pair) in weights.into_iter().zip([[first_a, first_b], [second_a, second_b]]) {
            let values = self.gather_pair(b, pair);
            let product = f64_arithmetic(b, Op::F64Mul, weight, values);
            sums = f64_arithmetic(b, Op::F64Add, sums, product);
        }
""" + source[stop:]
kernel.write_text(source)

ordered = Path("hosts/gpu/src/native_artifact/program/codegen/ordered_rows.rs")
source = ordered.read_text()
at = source.index("    /// Multiply two rows by the same ordered pair")
source = source[:at] + """    /// Read the two terms at a given position in independent row lanes.
    pub(in crate::native_artifact::program) fn columns(
        &self,
        b: &mut FunctionBuilder<'_>,
        rows: [Value; 2],
    ) -> [Value; 2] {
        let rows = Self::row_bytes(b, rows);
        self.0.map(|mask| Self::term(b, rows, mask))
    }

""" + source[at:]
ordered.write_text(source)
