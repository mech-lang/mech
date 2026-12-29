"""Reuse private packed neighbor storage for adjacent ordered origin pairs."""
from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/compact/private_indexed_runs/ordered_float_fold/ranges")


def change(path, changes):
    path = root / path
    source = path.read_text()
    for old, new in changes:
        assert source.count(old) == 1, (path, old)
        source = source.replace(old, new)
    path.write_text(source)


change("schedule.rs", [
    ("""        let (records, count, pointers) = match &cache.packed {
            Some(packed) => packed.choose(
                b,
                records.base,
                records.count,
                records.reused.expect("packed reuse"),
                pointers,
            ),
            None => (records.base, records.count, pointers),
        };
""", """        let (records, count, pointers) = cache.cursor_storage(b, records, pointers, None);
"""),
    ("impl Cache {\n", """impl Cache {
    fn cursor_storage(
        &self,
        b: &mut FunctionBuilder<'_>,
        records: Records,
        pointers: BTreeMap<u32, Value>,
        prepare: Option<Value>,
    ) -> (Value, Value, BTreeMap<u32, Value>) {
        match &self.packed {
            Some(packed) => packed.choose(
                b,
                records.base,
                records.count,
                records.reused.expect("packed reuse"),
                pointers,
                prepare,
            ),
            None => (records.base, records.count, pointers),
        }
    }

""")
])
change("clipped.rs", [
    ("""        origin: Value,
        single: Block,
    ) {
        let region = self.counted.as_ref().expect("counted schedule");
""", """        origin: Value,
        single: Block,
    ) -> (Value, Value) {
        let region = self.counted.as_ref().expect("counted schedule");
"""),
    ("""        require(b, inside, single);
    }
""", """        require(b, inside, single);
        (offset, limit)
    }
"""),
])
change("schedule/origins.rs", [
    ("""        grid.admit_adjacent_origin(b, &cache.tables, origin, single);
""", """        let (offset, limit) = grid.admit_adjacent_origin(b, &cache.tables, origin, single);
"""),
    ("""        let inputs = Inputs {
            pointers: pointers.clone(),
""", """        // Fixed origin cells have already been loaded from the original
        // inputs. A packed view may replace the streams used by the cursor.
        // Prepare on a miss if the remaining origins predict a single tail
        // that can reuse the span. An existing pack also serves the last pair.
        let prepare = cache.packed.as_ref().map(|_| {
            let parity = b.ins().bxor(offset, limit);
            let parity = b.ins().band_imm(parity, 1);
            b.ins().icmp_imm(IntCC::Equal, parity, 0)
        });
        let (records, count, pointers) = cache.cursor_storage(b, records, pointers.clone(), prepare);
        let inputs = Inputs {
            pointers,
"""),
    ("""            records.base,
            records.count,
            packed,
""", """            records,
            count,
            packed,
"""),
])
change("schedule/packed.rs", [
    ("""        mut pointers: BTreeMap<u32, Value>,
""", """        mut pointers: BTreeMap<u32, Value>,
        prepare: Option<Value>,
"""),
    ("""        let pending = b.ins().icmp_imm(IntCC::Equal, state, 0);
        b.ins().brif(pending, build, &[], check, &[]);
""", """        let pending = b.ins().icmp_imm(IntCC::Equal, state, 0);
        let pending = match prepare {
            Some(prepare) => b.ins().band(pending, prepare),
            None => pending,
        };
        b.ins().brif(pending, build, &[], check, &[]);
"""),
    ("""        let complete = b.ins().icmp_imm(IntCC::NotEqual, state, -1);
""", """        // Only a positive exclusive end denotes initialized storage.
        let complete = b.ins().icmp_imm(IntCC::SignedGreaterThan, state, 0);
"""),
])
