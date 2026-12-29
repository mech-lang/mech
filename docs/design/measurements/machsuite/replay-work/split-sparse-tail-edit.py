from pathlib import Path

kernel = Path("hosts/gpu/src/native_artifact/program/compact/gather_folds/kernel.rs")
paired = kernel.with_suffix("") / "padded_pairs.rs"


def replace(source, old, new):
    assert source.count(old) == 1, old
    return source.replace(old, new)


source = kernel.read_text()
source = replace(source, "// Short suffixes can keep their decoded keys in integer registers.", """#[derive(Clone, Copy)]
struct PaddingBits {
    first_pair: Value,
    remainder: Value,
}

impl PaddingBits {
    fn all(self, b: &mut FunctionBuilder<'_>) -> Value {
        b.ins().bor(self.first_pair, self.remainder)
    }
}

// Short suffixes can keep their decoded keys in integer registers.""")
source = replace(source, """) -> (Value, Vec<Value>) {
    let mut loaded = Vec::with_capacity((span.end - span.start) as usize);
    let flags = MemFlags::new().with_readonly();
    let mut bits = None;""", """) -> (PaddingBits, Vec<Value>) {
    debug_assert!(span.end - span.start >= 4);
    let mut loaded = Vec::with_capacity((span.end - span.start) as usize);
    let flags = MemFlags::new().with_readonly();
    let mut first_pair = None;
    let mut remainder = None;""")
source = replace(source, """        bits = Some(match bits {
            Some(previous) => b.ins().bor(previous, pair),
            None => pair,
        });
    }
    // The branch accepts the raw nonzero word. Avoid a separate compare.
    (bits.expect("nonempty tail"), loaded)
}""", """        if at == span.start {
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
    };
    (bits, loaded)
}""")
source = replace(source, """    ) -> Value {
        let flags = MemFlags::new().with_readonly();
        debug_assert!(span.end - span.start >= 4);
        let mut at = span.start;
        let end = span.end;
        // Four records fit in two paired loads, one from each stream.
        // Interpret their bits as integers before testing for padding.
        let mut bits = None;""", """    ) -> PaddingBits {
        let flags = MemFlags::new().with_readonly();
        debug_assert!(span.end - span.start >= 4);
        let mut at = span.start;
        let end = span.end;
        // Four records fit in two paired loads, one from each stream.
        // Keep the first pair separate so the same scan can prove the
        // remainder is padding after executing that pair.
        let mut first_pair = None;
        let mut remainder = None;""")
source = replace(source, """            let group = b.ins().bor(lo, hi);
            bits = Some(match bits {
                Some(previous) => b.ins().bor(previous, group),
                None => group,
            });
            at += 4;
        }
        let mut bits = bits.expect("full guard group");""", """            remainder = Some(if let Some(previous) = remainder {
                let group = b.ins().bor(lo, hi);
                b.ins().bor(previous, group)
            } else {
                first_pair = Some(lo);
                hi
            });
            at += 4;
        }
        let mut remainder = remainder.expect("full guard group");""")
source = replace(source, """            bits = b.ins().bor(bits, pair);
            at += 2;
        }
        bits
    }

    fn zero_tail(""", """            remainder = b.ins().bor(remainder, pair);
            at += 2;
        }
        PaddingBits {
            first_pair: first_pair.expect("first pair"),
            remainder,
        }
    }

    fn zero_tail(""")
source = replace(source, """        sum: Value,
        term: Value,
    ) -> (Block, Value) {
        use cranelift_codegen::ir::condcodes::FloatCC;

        let ordinary = b.create_block();
        let padding = b.create_block();
        let finish = b.create_block();
        let result = b.append_block_param(finish, types::F64);""", """        sum: Value,
        term: Value,
        finish: Block,
    ) {
        use cranelift_codegen::ir::condcodes::FloatCC;

        let ordinary = b.create_block();
        let padding = b.create_block();""")
source = replace(source, """        b.switch_to_block(ordinary);
        (finish, result)
    }""", """        b.switch_to_block(ordinary);
    }""")
source = replace(source, """                    let streams = [weights, keys];
                    let any = if cfg!(target_os = "macos")
                        && width - lane <= MAX_INTEGER_PADDING_KEYS
                        && streamed_keys(width, count, self.length)
                    {
                        let (any, keys) = integer_padding(b, streams, lane..width);
                        tail_keys = keys;
                        any
                    } else {
                        let bits = Self::vector_padding_bits(b, streams, lane..width);
                        b.ins().vany_true(bits)
                    };
                    padded = Some(Self::zero_tail(b, any, sum, term));""", """                    let streams = [weights, keys];
                    let finish = b.create_block();
                    let result = b.append_block_param(finish, types::F64);
                    padded = Some((finish, result));
                    if cfg!(target_os = "macos")
                        && width - lane <= MAX_INTEGER_PADDING_KEYS
                        && streamed_keys(width, count, self.length)
                    {
                        let (bits, loaded) = integer_padding(b, streams, lane..width);
                        tail_keys = loaded;
                        let any = bits.all(b);
                        Self::zero_tail(b, any, sum, term, finish);

                        let first_keys = &tail_keys[..2];
                        self.check_keys(b, first_keys, bound);
                        let values = b.ins().load(types::F64X2, flags, weights, (lane * 8) as i32);
                        sum = self.add_pair(b, values, first_keys, sum);
                        lane += 2;
                        Self::zero_tail(b, bits.remainder, sum, term, finish);
                    } else {
                        let bits = Self::vector_padding_bits(b, streams, lane..width).all(b);
                        let any = b.ins().vany_true(bits);
                        Self::zero_tail(b, any, sum, term, finish);
                    }""")
suffix = paired.read_text()
suffix = replace(suffix, """        let bits = streams.each_ref().map(|row| {
            Self::vector_padding_bits(b, [row.weights, row.keys], PADDING_PREFIX..width)
        });
        let either""", """        let padding = streams.each_ref().map(|row| {
            Self::vector_padding_bits(b, [row.weights, row.keys], PADDING_PREFIX..width)
        });
        let bits = padding.map(|mask| mask.all(b));
        let either""")
suffix = replace(suffix, """            streams[lane].finish_suffix(b, width, bound, sum, term, any)""", """            streams[lane].finish_suffix(b, width, bound, sum, term, any, padding[lane].remainder)""")
suffix = replace(suffix, """        term: Value,
        active: Value,
    ) -> Value {""", """        term: Value,
        active: Value,
        remainder: Value,
    ) -> Value {""")
suffix = replace(suffix, """        b.switch_to_block(run);
        let flags = MemFlags::new().with_readonly();
        let mut lane = PADDING_PREFIX;
        while lane + 3 < width {""", """        b.switch_to_block(run);
        let flags = MemFlags::new().with_readonly();
        let offset = (PADDING_PREFIX * 8) as i32;
        let keys = load_pair(b, self.keys, offset);
        self.check_keys(b, &keys, bound);
        let weights = b.ins().load(types::F64X2, flags, self.weights, offset);
        sum = self.add_pair(b, weights, &keys, sum);
        let any = b.ins().vany_true(remainder);
        Self::zero_tail(b, any, sum, term, done);

        let mut lane = PADDING_PREFIX + 2;
        while lane + 3 < width {""")
kernel.write_text(source)
paired.write_text(suffix)
