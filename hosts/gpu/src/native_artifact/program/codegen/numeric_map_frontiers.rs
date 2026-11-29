//! Alternate the existing Core owner and existing checked map scratch.
//! An SSA identity half-space records where both complete banks agree. Only
//! newly inactive cells need synchronization before the opposite-bank update.
//! Every observer boundary restores the complete current Core representation.
use crate::native_artifact::codegen::common::ssa_words::Words;
use crate::native_artifact::program::prepare::{
    numeric_phase::{
        masks::{Axis, Comparison, Mask, domains::Domain},
        matrix_maps::Replacement,
    },
    readonly_numeric::{Operation, Proof},
    tail::Region,
};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Value, condcodes::IntCC, types,
};
use cranelift_frontend::{FunctionBuilder, Variable};
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;

/// Compiler-local, rederived source facts; absent from images and runtime APIs.
#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct Recipe {
    array: usize,
    bytes: u32,
    width: u8,
    elements: u64,
    extents: [u64; 2],
    source_header: u32,
    axis: Axis,
    comparison: Comparison,
    bound: u32,
}
impl Recipe {
    pub(in crate::native_artifact) fn derive(region: &Region, plan: &Plan) -> Option<Vec<Self>> {
        let proof = region.numeric.as_ref()?;
        if region.numeric_tree.is_some()
            || proof.phase.is_none()
            || proof.arrays.iter().any(|a| a.appends)
        {
            return None;
        }
        let recipes = proof.actions.iter().filter_map(|(_, action)| {
            let Operation::Map { replacement } = action else { return None; };
            if proof.actions.iter().filter(|(_, a)| matches!(a, Operation::Map { replacement: r } if r.target == replacement.target)).count() != 1 {
                return None;
            }
            Self::for_map(proof, plan, replacement)
        }).collect::<Vec<_>>();
        (!recipes.is_empty()).then_some(recipes)
    }
    fn for_map(proof: &Proof, plan: &Plan, replacement: &Replacement) -> Option<Self> {
        let source = &replacement.source;
        let array = proof.arrays.get(replacement.target)?;
        if !array.writable
            || !matches!(array.width, 1 | 2 | 4 | 8)
            || source.region.output_width != array.width
            || !source.region.range
            || source.region.reduction.is_some()
            || source.extents[0].checked_mul(source.extents[1])? != source.elements
        {
            return None;
        }
        let mask = Mask::derive(plan, proof, replacement);
        let domain =
            Domain::derive(plan, proof, replacement).filter(|d| d.strictly_refines(mask.as_ref()));
        let (base, axis, comparison, bound) = if let Some(domain) = domain {
            let description = domain.description();
            let [only] = description.as_slice() else {
                return None;
            };
            let axis = if only.0 == 0 { Axis::Row } else { Axis::Column };
            let constraint = domain.constraint(axis)?;
            (
                domain.base(),
                axis,
                constraint.comparison(),
                constraint.bound(),
            )
        } else {
            let mask = mask?;
            (mask.base(), mask.axis(), mask.comparison(), mask.bound())
        };
        if base != replacement.target
            || !matches!(
                comparison,
                Comparison::Lt | Comparison::Le | Comparison::Gt | Comparison::Ge
            )
        {
            return None;
        }
        let bytes = source.elements.checked_mul(u64::from(array.width))?;
        if bytes == 0 || bytes > 65536 {
            return None;
        }
        Some(Self {
            array: replacement.target,
            bytes: bytes as u32,
            width: array.width,
            elements: source.elements,
            extents: source.extents,
            source_header: source.region.header,
            axis,
            comparison,
            bound,
        })
    }
    fn matches(&self, replacement: &Replacement) -> bool {
        self.array == replacement.target
            && self.source_header == replacement.source.region.header
            && self.elements == replacement.source.elements
            && self.width == replacement.source.region.output_width
    }
    fn prefix(&self) -> bool {
        matches!(self.comparison, Comparison::Gt | Comparison::Ge)
    }
    fn extent(&self) -> u64 {
        self.extents[usize::from(self.axis == Axis::Column)]
    }
    fn empty_agreement(&self) -> u64 {
        if self.prefix() { 0 } else { self.extent() }
    }
    fn full_agreement(&self) -> u64 {
        if self.prefix() { self.extent() } else { 0 }
    }
}

pub(super) struct Banks {
    banks: Vec<Bank>,
}
pub(super) struct Bank {
    recipe: Recipe,
    scratch: Value,
    agreed: Variable,
    home: Variable,
}
pub(super) struct Stage {
    pub destination: Value,
    current: Value,
    home: Value,
    established: Value,
}
impl Banks {
    pub(super) fn new(b: &mut FunctionBuilder<'_>, recipes: Vec<Recipe>) -> Self {
        Self {
            banks: recipes
                .into_iter()
                .map(|recipe| {
                    let slot = b.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        recipe.bytes,
                        3,
                    ));
                    let scratch = b.ins().stack_addr(types::I64, slot, 0);
                    let agreed = b.declare_var(types::I64);
                    let empty = b.ins().iconst(types::I64, recipe.empty_agreement() as i64);
                    b.def_var(agreed, empty);
                    let home = b.declare_var(types::I64);
                    let zero = b.ins().iconst(types::I64, 0);
                    b.def_var(home, zero);
                    Bank {
                        recipe,
                        scratch,
                        agreed,
                        home,
                    }
                })
                .collect(),
        }
    }
    pub(super) fn find(&self, replacement: &Replacement) -> Option<&Bank> {
        self.banks
            .iter()
            .find(|bank| bank.recipe.matches(replacement))
    }
    pub(super) fn flush(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
    ) -> Result<(), NativeCompileError> {
        for bank in &self.banks {
            bank.flush(b, words, shadow, proof)?;
        }
        Ok(())
    }
}
impl Bank {
    pub(super) fn bound(&self) -> u32 {
        self.recipe.bound
    }
    pub(super) fn stage(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        miss: Block,
    ) -> Result<Stage, NativeCompileError> {
        let current = words.read(b, shadow + proof.view(self.recipe.array));
        let is_scratch = b.ins().icmp(IntCC::Equal, current, self.scratch);
        let home = if let Some(bank) = proof.map_bank(self.recipe.array) {
            words.read(b, shadow + bank)
        } else {
            // Existing first-change factories return a complete exclusive Core
            // view. A later helper always flushes/restores that view first.
            let prior = b.use_var(self.home);
            b.ins().select(is_scratch, prior, current)
        };
        b.def_var(self.home, home);
        let nonnull = b.ins().icmp_imm(IntCC::NotEqual, home, 0);
        require(b, nonnull, miss);
        let size = b.ins().iconst(types::I64, i64::from(self.recipe.bytes));
        let (home_end, overflow) = b.ins().uadd_overflow(home, size);
        let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        require(b, good, miss);
        let scratch_end = b.ins().iadd(self.scratch, size);
        let before = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, home_end, self.scratch);
        let after = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, scratch_end, home);
        let disjoint = b.ins().bor(before, after);
        require(b, disjoint, miss);
        let is_home = b.ins().icmp(IntCC::Equal, current, home);
        let established = b.ins().bor(is_scratch, is_home);
        let destination = b.ins().select(is_scratch, home, self.scratch);
        // Every logical current array is protected, including a future reader
        // absent from this map. Uninitialized phase-local null views own no span.
        let output_end = b.ins().iadd(destination, size);
        for (array, data) in proof
            .arrays
            .iter()
            .enumerate()
            .filter(|(_, a)| a.width != 0)
        {
            let pointer = words.read(b, shadow + proof.view(array));
            let count = words.read(b, shadow + proof.view(array) + 1);
            let factor = b.ins().iconst(types::I64, i64::from(data.width));
            let (bytes, overflow) = b.ins().umul_overflow(count, factor);
            let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            require(b, good, miss);
            let (end, overflow) = b.ins().uadd_overflow(pointer, bytes);
            let good = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            require(b, good, miss);
            let before = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, end, destination);
            let after = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, output_end, pointer);
            let separate = b.ins().bor(before, after);
            let null = b.ins().icmp_imm(IntCC::Equal, pointer, 0);
            let empty = b.ins().icmp_imm(IntCC::Equal, count, 0);
            let absent = b.ins().bor(null, empty);
            let separate = b.ins().bor(separate, absent);
            require(b, separate, miss);
        }
        Ok(Stage {
            destination,
            current,
            home,
            established,
        })
    }
    pub(super) fn unchanged(
        &self,
        b: &mut FunctionBuilder<'_>,
        stage: &Stage,
        selected: Value,
    ) -> Value {
        let empty = b.ins().icmp_imm(IntCC::Equal, selected, 0);
        b.ins().band(empty, stage.established)
    }
    pub(super) fn initialize(
        &self,
        b: &mut FunctionBuilder<'_>,
        stage: &Stage,
        bound: Value,
    ) -> Result<Value, NativeCompileError> {
        let raw = if matches!(self.recipe.comparison, Comparison::Lt | Comparison::Ge) {
            let positive = b.ins().icmp_imm(IntCC::NotEqual, bound, 0);
            let prior = b.ins().iadd_imm(bound, -1);
            let zero = b.ins().iconst(types::I64, 0);
            b.ins().select(positive, prior, zero)
        } else {
            bound
        };
        let limit = b.ins().iconst(types::I64, self.recipe.extent() as i64);
        let inside = b.ins().icmp(IntCC::UnsignedLessThan, raw, limit);
        let boundary = b.ins().select(inside, raw, limit);
        let prior = b.use_var(self.agreed);
        let growing = if self.recipe.prefix() {
            b.ins().icmp(IntCC::UnsignedLessThan, prior, boundary)
        } else {
            b.ins().icmp(IntCC::UnsignedLessThan, boundary, prior)
        };
        let zero = b.ins().iconst(types::I64, 0);
        let first = if self.recipe.prefix() {
            prior
        } else {
            boundary
        };
        let difference = if self.recipe.prefix() {
            b.ins().isub(boundary, prior)
        } else {
            b.ins().isub(prior, boundary)
        };
        let count = b.ins().select(growing, difference, zero);
        let first = b.ins().select(growing, first, zero);
        let initial = b.create_block();
        let frontier = b.create_block();
        let ready = b.create_block();
        b.ins().brif(stage.established, frontier, &[], initial, &[]);
        b.switch_to_block(initial);
        let all = b.ins().iconst(types::I64, self.recipe.elements as i64);
        copy_span(
            b,
            stage.current,
            stage.destination,
            zero,
            all,
            self.recipe.width,
        )?;
        b.ins().jump(ready, &[]);
        b.switch_to_block(frontier);
        self.copy_strip(b, stage.current, stage.destination, first, count)?;
        b.ins().jump(ready, &[]);
        b.switch_to_block(ready);
        Ok(boundary)
    }
    fn copy_strip(
        &self,
        b: &mut FunctionBuilder<'_>,
        source: Value,
        destination: Value,
        first: Value,
        count: Value,
    ) -> Result<(), NativeCompileError> {
        if self.recipe.axis == Axis::Row {
            let first = b.ins().imul_imm(first, self.recipe.extents[1] as i64);
            let count = b.ins().imul_imm(count, self.recipe.extents[1] as i64);
            return copy_span(b, source, destination, first, count, self.recipe.width);
        }
        if self.recipe.extents[0] == 1 {
            return copy_span(b, source, destination, first, count, self.recipe.width);
        }
        let head = b.create_block();
        let body = b.create_block();
        let done = b.create_block();
        b.append_block_param(head, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        b.ins().brif(nonempty, head, &[zero.into()], done, &[]);
        b.switch_to_block(head);
        let row = b.block_params(head)[0];
        let more = b
            .ins()
            .icmp_imm(IntCC::UnsignedLessThan, row, self.recipe.extents[0] as i64);
        b.ins().brif(more, body, &[], done, &[]);
        b.switch_to_block(body);
        let offset = b.ins().imul_imm(row, self.recipe.extents[1] as i64);
        let start = b.ins().iadd(offset, first);
        copy_span(b, source, destination, start, count, self.recipe.width)?;
        let next = b.ins().iadd_imm(row, 1);
        b.ins().jump(head, &[next.into()]);
        b.switch_to_block(done);
        Ok(())
    }
    pub(super) fn commit(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
        stage: &Stage,
        boundary: Value,
    ) -> Result<(), NativeCompileError> {
        let initial = b.create_block();
        let ready = b.create_block();
        b.ins().brif(stage.established, ready, &[], initial, &[]);
        b.switch_to_block(initial);
        let zero = b.ins().iconst(types::I64, 0);
        let count = b.ins().iconst(types::I64, self.recipe.elements as i64);
        copy_span(
            b,
            stage.destination,
            stage.home,
            zero,
            count,
            self.recipe.width,
        )?;
        b.ins().jump(ready, &[]);
        b.switch_to_block(ready);
        let pointer = b
            .ins()
            .select(stage.established, stage.destination, stage.home);
        words.write(b, shadow + proof.view(self.recipe.array), pointer);
        let one = b.ins().iconst(types::I64, 1);
        words.write(b, shadow + proof.private_flag(self.recipe.array), one);
        let full = b
            .ins()
            .iconst(types::I64, self.recipe.full_agreement() as i64);
        let agreement = b.ins().select(stage.established, boundary, full);
        b.def_var(self.agreed, agreement);
        Ok(())
    }
    fn flush(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        shadow: usize,
        proof: &Proof,
    ) -> Result<(), NativeCompileError> {
        let view = shadow + proof.view(self.recipe.array);
        let current = words.read(b, view);
        let forwarded = b.ins().icmp(IntCC::Equal, current, self.scratch);
        let copy = b.create_block();
        let done = b.create_block();
        if b.current_block()
            .is_some_and(|block| b.func.layout.is_cold(block))
        {
            b.set_cold_block(copy);
            b.set_cold_block(done);
        }
        b.ins().brif(forwarded, copy, &[], done, &[]);
        b.switch_to_block(copy);
        let home = if let Some(bank) = proof.map_bank(self.recipe.array) {
            words.read(b, shadow + bank)
        } else {
            b.use_var(self.home)
        };
        let zero = b.ins().iconst(types::I64, 0);
        let count = b.ins().iconst(types::I64, self.recipe.elements as i64);
        copy_span(b, current, home, zero, count, self.recipe.width)?;
        words.write(b, view, home);
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
        let empty = b
            .ins()
            .iconst(types::I64, self.recipe.empty_agreement() as i64);
        b.def_var(self.agreed, empty);
        Ok(())
    }
}

fn require(b: &mut FunctionBuilder<'_>, good: Value, miss: Block) {
    let next = b.create_block();
    b.ins().brif(good, next, &[], miss, &[]);
    b.switch_to_block(next);
}

/// Integer, byte-preserving copy of one clipped initialized span. The caller
/// proves first+count<=extent and disjoint full backing spans before entry.
/// Vector loads stay wholly within the span; exact scalar tails touch no hole.
/// No runtime helper, allocation, floating operation or new source bill.
pub(super) fn copy_span(
    b: &mut FunctionBuilder<'_>,
    source: Value,
    destination: Value,
    first: Value,
    count: Value,
    width: u8,
) -> Result<(), NativeCompileError> {
    let ty = match width {
        1 => types::I8,
        2 => types::I16,
        4 => types::I32,
        8 => types::I64,
        _ => return Err(backend("frontier copy lost exact width")),
    };
    let displacement = b.ins().imul_imm(first, i64::from(width));
    let source = b.ins().iadd(source, displacement);
    let destination = b.ins().iadd(destination, displacement);
    let bytes = b.ins().imul_imm(count, i64::from(width));
    let cold = b
        .current_block()
        .is_some_and(|block| b.func.layout.is_cold(block));
    let head = b.create_block();
    let packed = b.create_block();
    let tail = b.create_block();
    let cell = b.create_block();
    let done = b.create_block();
    if cold {
        for block in [head, packed, tail, cell, done] {
            b.set_cold_block(block);
        }
    }
    b.append_block_param(head, types::I64);
    b.append_block_param(tail, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    b.ins().jump(head, &[zero.into()]);
    b.switch_to_block(head);
    let offset = b.block_params(head)[0];
    let remaining = b.ins().isub(bytes, offset);
    let vector = b
        .ins()
        .icmp_imm(IntCC::UnsignedGreaterThanOrEqual, remaining, 16);
    b.ins().brif(vector, packed, &[], tail, &[offset.into()]);
    b.switch_to_block(packed);
    let input = b.ins().iadd(source, offset);
    let output = b.ins().iadd(destination, offset);
    let bits = b.ins().load(types::I8X16, MemFlags::new(), input, 0);
    b.ins().store(MemFlags::new(), bits, output, 0);
    let next = b.ins().iadd_imm(offset, 16);
    b.ins().jump(head, &[next.into()]);
    b.switch_to_block(tail);
    let offset = b.block_params(tail)[0];
    let more = b.ins().icmp(IntCC::UnsignedLessThan, offset, bytes);
    b.ins().brif(more, cell, &[], done, &[]);
    b.switch_to_block(cell);
    let input = b.ins().iadd(source, offset);
    let output = b.ins().iadd(destination, offset);
    let bits = b.ins().load(ty, MemFlags::new(), input, 0);
    b.ins().store(MemFlags::new(), bits, output, 0);
    let next = b.ins().iadd_imm(offset, i64::from(width));
    b.ins().jump(tail, &[next.into()]);
    b.switch_to_block(done);
    Ok(())
}

#[cfg(all(test, feature = "jit"))]
#[path = "numeric_map_frontiers_tests.rs"]
mod tests;
