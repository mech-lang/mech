"""Carry the proof that the next sparse row pair has readable offsets."""
from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
source = path.read_text()
separate_key_guards = "        key_bound: Option<Value>,\n    ) -> [Value; 2] {" in source
start = source.index("        } else {\n            let start = match offsets", source.index("    fn emit("))
middle = source.index("            let row = b.create_block();", start)
last = source.index("            let (end, capacity) = match self.segments", middle)
formula = """        } else if let Some(table) = offsets
            && cfg!(all(target_arch = "aarch64", target_endian = "little"))
            && self.count >= 2
            && self.terms >= 4
        {
            streams.offset_pairs(b, out, table, self.count, self.terms, seed);
        } else {
            let start = match offsets {
                Some(table) => b.ins().load(types::I64, flags, table, 0),
                None => zero,
            };
"""
ordinary = source[middle:source.index("            if let Some(", middle)]
assert ordinary.endswith("            let next = b.ins().iadd_imm(ordinal, 1);\n")
source = source[:start] + formula + ordinary + source[last:]

anchor = "    fn ordered(\n"
assert source.count(anchor) == 1
helper = """    fn offset_pairs(
        &self,
        b: &mut FunctionBuilder<'_>,
        output: Value,
        table: Value,
        count: u64,
        capacity: u64,
        seed: Value,
    ) {
        let flags = MemFlags::new().with_readonly();
        let pair = b.create_block();
        let fallback = b.create_block();
        let single = b.create_block();
        let final_check = b.create_block();
        let final_row = b.create_block();
        let done = b.create_block();
        let [ordinal, first] = [(); 2].map(|_| b.append_block_param(pair, types::I64));
        let [row, start, stop] = [(); 3].map(|_| b.append_block_param(single, types::I64));
        let [remaining, remaining_start] =
            [(); 2].map(|_| b.append_block_param(final_check, types::I64));
        let last = (count - 1) as i64;
        let weight_displacement = b.ins().isub(self.weights, self.keys);
        b.func.preserve_value_placement(weight_displacement);
        let begin = b.ins().load(types::I64, flags, table, 0);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().jump(pair, &[zero.into(), begin.into()]);

        let continue_at = |b: &mut FunctionBuilder<'_>, next: Value, begin: Value| {
            let more_pairs = b.ins().icmp_imm(IntCC::UnsignedLessThan, next, last);
            let args = [next.into(), begin.into()];
            b.ins().brif(more_pairs, pair, &args, final_check, &args);
        };
        b.switch_to_block(pair);
        // The initial call has at least two rows. The continuing edges
        // prove ordinal < last, so both following offsets are readable.
        let offset = address(b, table, ordinal);
        let [middle, end] = load_pair(b, offset, 8);
        let [a, c] = self.adjacent(
            b,
            [first, middle, end],
            seed,
            capacity,
            fallback,
            weight_displacement,
        );
        let dest = address(b, output, ordinal);
        b.ins().store(MemFlags::new(), a, dest, 0);
        b.ins().store(MemFlags::new(), c, dest, 8);
        let after = b.ins().iadd_imm(ordinal, 2);
        continue_at(b, after, end);

        b.switch_to_block(fallback);
        // Both offsets were in the table even when the paired span
        // proof failed. The checked single row can reuse its end.
        b.ins()
            .jump(single, &[ordinal.into(), first.into(), middle.into()]);

        b.switch_to_block(final_check);
        let one_left = b.ins().icmp_imm(IntCC::Equal, remaining, last);
        b.ins().brif(one_left, final_row, &[], done, &[]);
        b.switch_to_block(final_row);
        let end = b.ins().iconst(types::I64, count as i64);
        let offset = address(b, table, end);
        let end = b.ins().load(types::I64, flags, offset, 0);
        b.ins()
            .jump(single, &[remaining.into(), remaining_start.into(), end.into()]);

        b.switch_to_block(single);
        let answer = self.ordered(b, start, stop, seed, Some(capacity));
        let dest = address(b, output, row);
        b.ins().store(MemFlags::new(), answer, dest, 0);
        let next = b.ins().iadd_imm(row, 1);
        continue_at(b, next, stop);
        b.switch_to_block(done);
    }

"""
if separate_key_guards:
    helper = helper.replace(
        "        let begin = b.ins().load(types::I64, flags, table, 0);",
        """        let key_bound = (self.length > 31).then(|| {
            let bound = b.ins().iconst(types::I64, self.length as i64);
            b.func.preserve_value_placement(bound);
            bound
        });
        let begin = b.ins().load(types::I64, flags, table, 0);""",
    ).replace("            weight_displacement,\n        );",
              "            weight_displacement,\n            key_bound,\n        );")
source = source.replace(anchor, helper + anchor, 1)
path.write_text(source)
