from pathlib import Path
from difflib import unified_diff
from sys import argv

root=Path(argv[1])
codegen=Path('hosts/gpu/src/native_artifact/program/codegen')
def patch(file, transform):
    old=(root/file).read_text()
    new=transform(old)
    return ''.join(unified_diff(old.splitlines(True),new.splitlines(True),fromfile='a/'+str(file),tofile='b/'+str(file)))
def once(text, old, new):
    assert text.count(old)==1,old[:100]
    return text.replace(old,new)
def magnitude(src):
    decl='    let high_words: [u8; 16] = [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31];'
    assert src.count(decl)==1
    at=src.index('/// The high 32 magnitude bits')
    src=src[:at]+'''// Select the high binary64 words from two little-endian SIMD pairs.
pub(super) const HIGH_WORDS: [u8; 16] = [4, 5, 6, 7, 12, 13, 14, 15, 20, 21, 22, 23, 28, 29, 30, 31];

'''+src[at:]
    return once(src,decl+"\n    let shuffle = b.func.dfg.immediates.push(ConstantData::from(high_words.as_slice()));",
        "    let shuffle = b.func.dfg.immediates.push(ConstantData::from(HIGH_WORDS.as_slice()));")
def cells(src):
    src=once(src,'use crate::native_artifact::compiler::f64_arithmetic;',
        '''use crate::native_artifact::compiler::f64_arithmetic;
use cranelift_codegen::ir::{ConstantData, Endianness};''')
    src=once(src,'''    packed: cranelift_frontend::Variable,
}
impl ResultMasks {''',
        '''    packed: cranelift_frontend::Variable,
    high_words: bool,
}
impl ResultMasks {''')
    src=once(src,'''        let scalar = b.declare_var(types::I8);
        let packed = b.declare_var(types::I64.by(2).unwrap());
        let zero = b.ins().iconst(types::I8, 0);
        b.def_var(scalar, zero);
        let zero = b.ins().iconst(types::I64, 0);
        let zero = b.ins().splat(types::I64.by(2).unwrap(), zero);
        b.def_var(packed, zero);
        Self { scalar, packed }
    }
    pub(in crate::native_artifact::program::codegen) fn push(self, b: &mut FunctionBuilder<'_>, value: Value, vector: bool) {
        let bad =''',
        '''        Self::with_high_words(b, false)
    }

    fn with_high_words(b: &mut FunctionBuilder<'_>, high_words: bool) -> Self {
        let scalar = b.declare_var(types::I8);
        let kind = if high_words { types::I32X4 } else { types::I64X2 };
        let packed = b.declare_var(kind);
        let zero = b.ins().iconst(types::I8, 0);
        b.def_var(scalar, zero);
        let zero = b.ins().iconst(kind.lane_type(), 0);
        let zero = b.ins().splat(kind, zero);
        b.def_var(packed, zero);
        Self { scalar, packed, high_words }
    }

    pub(in crate::native_artifact::program::codegen) fn push(self, b: &mut FunctionBuilder<'_>, value: Value, vector: bool) {
        if vector && self.high_words {
            self.push_high_words(b, value, value);
            return;
        }
        let bad =''')
    src=once(src,'''    pub(in crate::native_artifact::program::codegen) fn validate(self, b: &mut FunctionBuilder<'_>, slow: Block) {
        let packed = b.use_var(self.packed);
        let packed = b.ins().vany_true(packed);''',
         '''    fn push_high_words(self, b: &mut FunctionBuilder<'_>, first: Value, second: Value) {
        use super::super::numeric_phase_magnitude::HIGH_WORDS;
        let lanes = MemFlags::new().with_endianness(Endianness::Little);
        let high = b.func.dfg.immediates.push(ConstantData::from(HIGH_WORDS.as_slice()));
        let first = b.ins().bitcast(types::I8X16, lanes, first);
        let second = b.ins().bitcast(types::I8X16, lanes, second);
        let words = b.ins().shuffle(first, second, high);
        let words = b.ins().bitcast(types::I32X4, lanes, words);
        // The left shift drops the sign. All exponent bits remain, so
        // an unsigned maximum detects either sign of Infinity and every NaN.
        let magnitudes = b.ins().ishl_imm(words, 1);
        let previous = b.use_var(self.packed);
        let maximum = b.ins().umax(previous, magnitudes);
        b.def_var(self.packed, maximum);
    }

    pub(in crate::native_artifact::program::codegen) fn validate(self, b: &mut FunctionBuilder<'_>, slow: Block) {
        let packed = b.use_var(self.packed);
        let packed = if self.high_words {
            let inf = b.ins().iconst(types::I32, i64::from(0xffe0_0000u32));
            let limit = b.ins().splat(types::I32X4, inf);
            b.ins().icmp(IntCC::UnsignedGreaterThanOrEqual, packed, limit)
        } else {
            packed
        };
        let packed = b.ins().vany_true(packed);''')
    src=once(src,'''    let mut pack = |half: usize| {
        let result = evaluate(b, context.captures, path, true, |_, i| inputs[i][half])?;
        masks.push(b, result, true);
        Ok::<_, NativeCompileError>(result)
    };
    let first = pack(0)?;
    let second = pack(1)?;''',
         '''    let first = evaluate(b, context.captures, path, true, |_, i| inputs[i][0])?;
    let second = evaluate(b, context.captures, path, true, |_, i| inputs[i][1])?;
    debug_assert!(masks.high_words);
    masks.push_high_words(b, first, second);''')
    src=once(src,'''    let masks = ResultMasks::new(b);
    let mut loop_bounds = Vec::new();''','''    let high_words = squares.is_some() && cfg!(all(target_arch = "aarch64", target_endian = "little"));
    let masks = ResultMasks::with_high_words(b, high_words);
    let mut loop_bounds = Vec::new();''')
    src=once(src,'''                for exceptional in [false, true, false] {
                    let last = a.len() - 1;
                    a[last] = if exceptional { f64::INFINITY } else { -0.0 };''','''                for value in [
                    -0.0,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::from_bits(0x7ff0_0000_0000_0001),
                    -f64::MAX,
                    -0.0,
                ] {
                    let last = a.len() - 1;
                    a[last] = value;
                    let exceptional = !value.is_finite();''')
    return src
patch_text=patch(codegen/'numeric_phase_magnitude.rs',magnitude)+patch(codegen/'numeric_map_dots/cells.rs',cells)
Path('packed-exponent-maxima.patch').write_text(patch_text)
