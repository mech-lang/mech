from pathlib import Path

root = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
text = root.read_text()
a = '''    let unused = b.ins().iconst(types::I64, 0);
    let unused = vec![unused.into(); 2 * ROWS];'''
b = '''    // The terminal edge never carries these arguments into another row.
    // Reuse the live base for its unused slots.
    let unused = vec![keys.into(); 2 * ROWS];'''
assert text.count(a) == 1
text = text.replace(a, b)
a = '''        let pending = continuing.map(|more| {
            let [keys] = following_prefix::<1>(b, keys, stride, more);
            keys
        });
        let mut sum = seed;'''
b = '''        let mut pending = None;
        let mut sum = seed;'''
assert text.count(a) == 1
text = text.replace(a, b)
a = '''                sum = self.add_pair(b, second, &second_keys, sum);
                lane += 4;'''
b = '''                sum = self.add_pair(b, second, &second_keys, sum);
                if lane == 0 {
                    // Both current prefix pairs are consumed. Overlap the
                    // next raw key loads with the padding probe and suffix.
                    pending = continuing.map(|more| {
                        let [keys] = following_prefix::<1>(b, keys, stride, more);
                        keys
                    });
                }
                lane += 4;'''
assert text.count(a) == 1
root.write_text(text.replace(a, b))

paired = root.with_suffix("") / "padded_pairs.rs"
text = paired.read_text()
a = '''        let pending = continuing.map(|more| following_prefix::<2>(b, keys, stride, more));'''
assert text.count(a) == 1
text = text.replace(a + "\n", "")
b = '''        let next_keys = streams.each_ref().map(|row| load_pair(b, row.keys, 16));'''
assert text.count(b) == 1
paired.write_text(text.replace(b, a + "\n" + b))
