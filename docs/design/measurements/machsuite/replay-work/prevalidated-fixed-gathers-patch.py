from pathlib import Path
import difflib

root=Path('./mech')
base=Path('hosts/gpu/src/native_artifact/program/compact/gather_folds')
edits={}
def edit(path,*pairs):
    old=(root/path).read_text()
    new=old
    for a,b in pairs:
        assert new.count(a)==1,(path,a[:80],new.count(a))
        new=new.replace(a,b)
    edits[path]=(old,new)

edit(base/'kernel.rs',
    ('''const MAX_INTEGER_PADDING_KEYS: u64 = 8;''',
     '''const MAX_INTEGER_PADDING_KEYS: u64 = 8;
const KEY_CHECK_GROUP: u64 = 16;'''),
    ('''    length: u64,
    decline: Block,
}''',
     '''    length: u64,
    decline: Block,
    keys_admitted: bool,
}'''),
    ('''impl Streams {
    // The initialized''',
     '''impl Streams {
    // The caller proved the entire fixed key bank initialized and read-only.
    // Collapse its independent range predicates into one decision before
    // the numerical loop. Decline uses the original source state, so the
    // first bad key and its error origin are still determined in source order.
    fn admit_fixed_keys(&mut self, b: &mut FunctionBuilder<'_>, terms: u64) {
        use cranelift_codegen::ir::Endianness;

        let head = b.create_block();
        let tail = b.create_block();
        let valid = b.create_block();
        let at = b.append_block_param(head, types::I64);
        let prior = b.append_block_param(head, types::I64X2);
        let remainder = b.append_block_param(tail, types::I64X2);
        let limit = b.ins().iconst(types::I64, self.length as i64);
        let bounds = b.ins().splat(types::I64X2, limit);
        let zero = b.ins().iconst(types::I64, 0);
        let clear = b.ins().splat(types::I64X2, zero);
        let bulk = terms / KEY_CHECK_GROUP * KEY_CHECK_GROUP;
        let end = b.ins().iadd_imm(self.keys, (bulk * 8) as i64);
        let flags = MemFlags::new().with_readonly();
        let lanes = MemFlags::new().with_endianness(Endianness::Little);

        b.ins().jump(head, &[self.keys.into(), clear.into()]);
        b.switch_to_block(head);
        let mut invalid = prior;
        for offset in (0..KEY_CHECK_GROUP * 8).step_by(32) {
            let (lo, hi) = b
                .ins()
                .load_f64x2_pair(types::F64X2, flags, at, offset as i32);
            let [lo, hi] = [lo, hi].map(|value| {
                let words = b.ins().bitcast(types::I64X2, lanes, value);
                b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, words, bounds)
            });
            let pair = b.ins().bor(lo, hi);
            invalid = b.ins().bor(invalid, pair);
        }
        let next = b.ins().iadd_imm(at, (KEY_CHECK_GROUP * 8) as i64);
        let more = b.ins().icmp(IntCC::NotEqual, next, end);
        b.ins().brif(more, head, &[next.into(), invalid.into()], tail, &[invalid.into()]);

        b.switch_to_block(tail);
        let pairs = (terms - bulk) / 2;
        let mut invalid = remainder;
        for i in 0..pairs {
            let keys = b.ins().load(types::I64X2, flags, end, (i * 16) as i32);
            let bad = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, keys, bounds);
            invalid = b.ins().bor(invalid, bad);
        }
        let mut bad = b.ins().vany_true(invalid);
        if (terms - bulk) % 2 != 0 {
            let key = b.ins().load(types::I64, flags, end, (pairs * 16) as i32);
            let outside = b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, key, limit);
            bad = b.ins().bor(bad, outside);
        }
        b.ins().brif(bad, self.decline, &[], valid, &[]);
        b.switch_to_block(valid);
        self.keys_admitted = true;
    }

    // The initialized'''),
    ('''    fn check_keys(&self, b: &mut FunctionBuilder<'_>, keys: &[Value], bound: Option<Value>) {
        let in_range''',
     '''    fn check_keys(&self, b: &mut FunctionBuilder<'_>, keys: &[Value], bound: Option<Value>) {
        if self.keys_admitted {
            return;
        }
        let in_range'''),
    ('''            && self.length > 31)
            .then(|| {''',
     '''            && self.length > 31
            && !self.keys_admitted)
            .then(|| {'''),
    ('''        let streams = Streams {
            weights: args[1],
            keys: args[2],
            values: args[3],
            length: self.length,
            decline,
        };''',
     '''        let mut streams = Streams {
            weights: args[1],
            keys: args[2],
            values: args[3],
            length: self.length,
            decline,
            keys_admitted: false,
        };'''),
    ('''            // Pair the vector padding path. Large working sets retain''',
     '''            if cfg!(all(target_arch = "aarch64", target_endian = "little"))
                && prefetch
                && width >= 8
                && width.checked_mul(self.count) == Some(self.terms)
                && (KEY_CHECK_GROUP..=(isize::MAX / 8) as u64).contains(&self.terms)
            {
                streams.admit_fixed_keys(b, self.terms);
            }
            // Pair the vector padding path. Large working sets retain'''))
edit(base/'kernel/padded_pairs.rs',
    ('''        let bound = (self.length > 31).then(|| {''',
     '''        let bound = (!self.keys_admitted && self.length > 31).then(|| {'''),
    ('''            decline: self.decline,
        }''',
     '''            decline: self.decline,
            keys_admitted: self.keys_admitted,
        }'''))

patch=[]
for path,(a,b) in edits.items():
    patch.extend(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),
                                     f'a/{path}',f'b/{path}'))
Path('prevalidated-fixed-gathers-unformatted.patch').write_text(''.join(patch))
