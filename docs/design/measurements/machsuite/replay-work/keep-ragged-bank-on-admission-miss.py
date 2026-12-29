from pathlib import Path

path = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
source = path.read_text()
old = source[source.index("    // The compact read loan covers"):source.index("    fn ordered(")]
new = old.replace(
    "    // A failed summary repeats the checked source, including empty rows\n"
    "    // and precise errors for the first reached invalid key.\n",
    "    // A failed summary keeps the original checked row schedule in\n"
    "    // the same private result bank.\n",
).replace(
    "        limit: u64,\n    ) {",
    "        limit: u64,\n        checked: Block,\n    ) {",
).replace(
    "b.ins().brif(bad, self.decline, &[], admitted, &[]);",
    "b.ins().brif(bad, checked, &[], admitted, &[]);",
).replace(
    "        capacity: u64,\n    ) {\n        self.check_unsigned_bank(b, table, rows + 1, capacity + 1);\n"
    "        self.check_unsigned_bank(b, self.keys, capacity, self.length);",
    "        capacity: u64,\n        checked: Block,\n    ) {\n"
    "        self.check_unsigned_bank(b, table, rows + 1, capacity + 1, checked);\n"
    "        self.check_unsigned_bank(b, self.keys, capacity, self.length, checked);",
)
source = source.replace(old, new)
old = """        } else if apple_silicon
            && let Some(table) = offsets
            && self.terms >= 16
            // Prefetch the immutable bank with its validation only while
            // the numerical inputs and result can share the L1 data cache.
            && self.terms
                .saturating_mul(2)
                .saturating_add(self.count.saturating_mul(2))
                .saturating_add(self.length)
                .saturating_add(1)
                .saturating_mul(8)
                <= super::super::APPLE_L1_DATA_BYTES
        {
            streams.validated_segments(b, table, out, seed, self.count, self.terms);
        } else {
            let start = match offsets {"""
new = """        } else {
            if apple_silicon
                && let Some(table) = offsets
                && self.terms >= 16
                // The validation warms the numerical inputs while the
                // complete working set can share the L1 data cache.
                && self.terms
                    .saturating_mul(2)
                    .saturating_add(self.count.saturating_mul(2))
                    .saturating_add(self.length)
                    .saturating_add(1)
                    .saturating_mul(8)
                    <= super::super::APPLE_L1_DATA_BYTES
            {
                let checked = b.create_block();
                b.set_cold_block(checked);
                streams.validated_segments(b, table, out, seed, self.count, self.terms, checked);
                b.ins().return_(&[zero]);
                b.switch_to_block(checked);
            }

            let start = match offsets {"""
assert source.count(old) == 1
path.write_text(source.replace(old, new))
