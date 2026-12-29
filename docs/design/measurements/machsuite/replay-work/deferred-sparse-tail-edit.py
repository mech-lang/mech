from pathlib import Path

kernel = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
paired = kernel.with_suffix("") / "padded_pairs.rs"


def replace(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new)


source = kernel.read_text()
source = replace(source, """#[derive(Clone, Copy)]
struct PaddingBits {
    first_pair: Value,
    remainder: Value,
}

impl PaddingBits {
    fn all(self, b: &mut FunctionBuilder<'_>) -> Value {
        b.ins().bor(self.first_pair, self.remainder)
    }
}""", """struct PaddingBits {
    all: Value,
    remainder_groups: Vec<Value>,
}

impl PaddingBits {
    fn remainder(&self, b: &mut FunctionBuilder<'_>) -> Value {
        self.remainder_groups
            .iter()
            .copied()
            .reduce(|low, high| b.ins().bor(low, high))
            .expect("remaining pair")
    }
}""")
source = replace(source, """    let mut first_pair = None;
    let mut remainder = None;
    for at in span.clone().step_by(2) {""", """    let mut all = None;
    let mut remainder_groups = Vec::new();
    for at in span.clone().step_by(2) {""")
source = replace(source, """        if at == span.start {
            first_pair = Some(pair);
        } else {
            remainder = Some(match remainder {
                Some(previous) => b.ins().bor(previous, pair),
                None => pair,
            });
        }
    }
    let bits = PaddingBits {
        first_pair: first_pair.expect("first pair"),
        remainder: remainder.expect("remaining pair"),
    };""", """        if at != span.start {
            remainder_groups.push(pair);
        }
        all = Some(match all {
            Some(previous) => b.ins().bor(previous, pair),
            None => pair,
        });
    }
    let bits = PaddingBits {
        all: all.expect("nonempty tail"),
        remainder_groups,
    };""")
source = replace(source, """        // Four records fit in two paired loads, one from each stream.
        // Keep the first pair separate so the same scan can prove the
        // remainder is padding after executing that pair.
        let mut first_pair = None;
        let mut remainder = None;""", """        // Four records fit in two paired loads, one from each stream.
        // Keep the reduction in load order for the common padded path.
        // The ordinary path combines groups after the first pair separately.
        let mut all = None;
        let mut remainder_groups = Vec::new();""")
source = replace(source, """            remainder = Some(if let Some(previous) = remainder {
                let group = b.ins().bor(lo, hi);
                b.ins().bor(previous, group)
            } else {
                first_pair = Some(lo);
                hi
            });
            at += 4;
        }
        let mut remainder = remainder.expect("full guard group");""", """            let group = b.ins().bor(lo, hi);
            remainder_groups.push(if at == span.start { hi } else { group });
            all = Some(match all {
                Some(previous) => b.ins().bor(previous, group),
                None => group,
            });
            at += 4;
        }
        let mut all = all.expect("full guard group");""")
source = replace(source, """            remainder = b.ins().bor(remainder, pair);
            at += 2;
        }
        PaddingBits {
            first_pair: first_pair.expect("first pair"),
            remainder,
        }""", """            all = b.ins().bor(all, pair);
            remainder_groups.push(pair);
            at += 2;
        }
        PaddingBits { all, remainder_groups }""")
source = replace(source, """                        let any = bits.all(b);
                        Self::zero_tail(b, any, sum, term, finish);""", """                        Self::zero_tail(b, bits.all, sum, term, finish);""")
source = replace(source, """                        Self::zero_tail(b, bits.remainder, sum, term, finish);
                    } else {
                        let bits = Self::vector_padding_bits(b, streams, lane..width).all(b);
                        let any = b.ins().vany_true(bits);""", """                        let remainder = bits.remainder(b);
                        Self::zero_tail(b, remainder, sum, term, finish);
                    } else {
                        let bits = Self::vector_padding_bits(b, streams, lane..width);
                        let any = b.ins().vany_true(bits.all);""")
suffix = paired.read_text()
suffix = replace(suffix, "use super::{PADDING_PREFIX, Streams, load_pair, read_ahead};",
                 "use super::{PADDING_PREFIX, PaddingBits, Streams, load_pair, read_ahead};")
suffix = replace(suffix, "let bits = padding.map(|mask| mask.all(b));",
                 "let bits = padding.each_ref().map(|mask| mask.all);")
suffix = replace(suffix, "term, any, padding[lane].remainder)",
                 "term, any, &padding[lane])")
suffix = replace(suffix, """        remainder: Value,
    ) -> Value {""", """        bits: &PaddingBits,
    ) -> Value {""")
suffix = replace(suffix, """        let any = b.ins().vany_true(remainder);""",
                 """        let remainder = bits.remainder(b);
        let any = b.ins().vany_true(remainder);""")
kernel.write_text(source)
paired.write_text(suffix)
