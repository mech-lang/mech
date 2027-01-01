//! Private F64 pairs use the existing aggregate recipes. Scalar words,
//! including tags, dimensions, pointers and source cursors, keep their homes.
use super::*;

pub(super) struct Homes {
    pub scalar: Words,
    floats: BTreeMap<usize, Variable>,
}

impl Homes {
    pub(super) fn new(
        b: &mut FunctionBuilder<'_>,
        scalar: Words,
        f64_slots: &BTreeSet<usize>,
        paired: bool,
    ) -> Self {
        let mut floats = BTreeMap::new();
        if paired {
            for &slot in f64_slots {
                let word = scalar.read(b, slot);
                let value = splat(b, word);
                let variable = b.declare_var(types::F64X2);
                b.def_var(variable, value);
                floats.insert(slot, variable);
            }
        }
        Self { scalar, floats }
    }

    pub(super) fn read(&self, b: &mut FunctionBuilder<'_>, slot: usize) -> Value {
        if let Some(&pair) = self.floats.get(&slot) {
            b.use_var(pair)
        } else {
            self.scalar.read(b, slot)
        }
    }

    pub(super) fn write(&self, b: &mut FunctionBuilder<'_>, slot: usize, word: Value) {
        if let Some(&pair) = self.floats.get(&slot) {
            let value = if b.func.dfg.value_type(word) == types::I64 {
                splat(b, word)
            } else {
                word
            };
            b.def_var(pair, value);
        } else {
            self.scalar.write(b, slot, word);
        }
    }
}

impl WordAccess for &Homes {
    fn read(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        word: LocalWord,
    ) -> Result<Value, NativeCompileError> {
        Ok(Homes::read(self, b, word.0))
    }

    fn write(
        &mut self,
        b: &mut FunctionBuilder<'_>,
        word: LocalWord,
        value: Value,
    ) -> Result<(), NativeCompileError> {
        Homes::write(self, b, word.0, value);
        Ok(())
    }
}

fn splat(b: &mut FunctionBuilder<'_>, word: Value) -> Value {
    let value = b.ins().bitcast(types::F64, MemFlags::new(), word);
    b.ins().splat(types::F64X2, value)
}

/// In an odd group, execute the last source row in both lanes. The second
/// load uses the same checked address and publication discards that lane.
#[derive(Clone, Copy)]
pub(super) struct Lanes {
    second: Option<Value>,
}
impl Lanes {
    pub(super) fn at(b: &mut FunctionBuilder<'_>, index: Value, count: u64) -> Self {
        Self {
            second: (count % 2 != 0).then(|| {
                b.ins()
                    .icmp_imm(IntCC::UnsignedLessThan, index, (count - 1) as i64)
            }),
        }
    }

    pub(super) fn amount(self, b: &mut FunctionBuilder<'_>, one: u64, two: u64) -> Value {
        let both = b.ins().iconst(types::I64, two as i64);
        if let Some(second) = self.second {
            let single = b.ins().iconst(types::I64, one as i64);
            b.ins().select(second, both, single)
        } else {
            both
        }
    }

    pub(super) fn load(self, b: &mut FunctionBuilder<'_>, first: Value, stride: i32) -> Value {
        let lo = b.ins().load(types::F64, MemFlags::new(), first, 0);
        let hi = if let Some(second) = self.second {
            let same_row = b.ins().iconst(types::I64, 0);
            let next_row = b.ins().iconst(types::I64, i64::from(stride));
            let offset = b.ins().select(second, next_row, same_row);
            let pointer = b.ins().iadd(first, offset);
            b.ins().load(types::F64, MemFlags::new(), pointer, 0)
        } else {
            b.ins().load(types::F64, MemFlags::new(), first, stride)
        };
        let pair = b.ins().scalar_to_vector(types::F64X2, lo);
        b.ins().insertlane(pair, hi, 1)
    }

    pub(super) fn publish(self, b: &mut FunctionBuilder<'_>, value: Value, destination: Value) {
        if let Some(second) = self.second {
            let pair = b.create_block();
            let tail = b.create_block();
            let done = b.create_block();
            b.ins().brif(second, pair, &[], tail, &[]);
            b.switch_to_block(tail);
            let scalar = b.ins().extractlane(value, 0);
            b.ins().store(MemFlags::new(), scalar, destination, 0);
            b.ins().jump(done, &[]);
            b.switch_to_block(pair);
            b.ins().store(MemFlags::new(), value, destination, 0);
            b.ins().jump(done, &[]);
            b.switch_to_block(done);
        } else {
            b.ins().store(MemFlags::new(), value, destination, 0);
        }
    }
}
