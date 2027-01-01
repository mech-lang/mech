//! Fuse original pointwise expressions into product epilogues or sum terms.
//! All operation selection is compile time. No native operation dispatch/table.
use super::{hooks::Hooks, numeric_binary::address, numeric_sum::{Input, Terms}};
use crate::native_artifact::program::{
    prepare::{
        numeric_binary::Kind,
        numeric_product_epilogues::{Candidate, InputValidation, Source, Step},
    },
    protocol::{
        GlobalHelper,
        abi::{NumericBinaryFrame, NumericProductFrame, NumericProductLeaf},
    },
};
use crate::native_artifact::{
    NativeCompileError,
    compiler::{backend, f64_arithmetic, f64_comparison, f64_unary, guard},
};
use cranelift_codegen::ir::{
    Block, InstBuilder, MemFlags, Value,
    condcodes::{FloatCC, IntCC},
    types,
};
use cranelift_frontend::FunctionBuilder;
use mech_engine::native_artifact::{NativeMatchValue, NativeScalarOp};
use std::mem::offset_of;
#[path = "numeric_reduction_broadcasts.rs"]
mod broadcasts;
pub(in crate::native_artifact::program) use broadcasts::{
    CompactReductionVariance, emit_compact as emit_compact_reduction_broadcast,
};
#[path = "numeric_product_chains.rs"]
mod chains;
pub(in crate::native_artifact::program) use chains::emit_compact_column as emit_compact_product_column;
#[path = "numeric_product_epilogue_tiles.rs"]
mod epilogue_tiles;

// Four rows of four F64x2 accumulators use half of AArch64's SIMD registers.
// Two adjacent RHS loads share four LHS broadcasts per reduction step.
pub(in crate::native_artifact::program) const PANEL_COLUMNS: usize = 2 * 4;

pub(in crate::native_artifact::program) fn emit_compact_panel(
    b: &mut FunctionBuilder<'_>,
    left: Value,
    right: Value,
    output: Value,
    count: Value,
    columns: Value,
    inner: Value,
    cell: &CompactProductCell<'_>,
    term_band: Option<u64>,
    done: Block,
) {
    debug_assert!(!cell.transposed_left);
    let wide = b.create_block();
    let narrow = b.create_block();
    let fits = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, columns, PANEL_COLUMNS as i64);
    b.ins().brif(fits, wide, &[], narrow, &[]);
    b.switch_to_block(wide);
    epilogue_tiles::emit(
        b, left, right, output, count, columns, inner, cell, PANEL_COLUMNS / 2, true, term_band,
    );
    b.ins().jump(done, &[]);
    b.switch_to_block(narrow);
}
#[path = "numeric_shared_matvec.rs"]
pub(in crate::native_artifact::program) mod shared_matvec;
#[path = "numeric_product_tiles.rs"]
mod tiles;
struct Leaf {
    pointer: Value,
    scalar: Value,
    mode: Option<Value>,
    inline: bool,
}
pub(super) struct Epilogue<'a> {
    recipe: &'a Candidate,
    leaves: Vec<Leaf>,
    cancelled: Option<Block>,
    pub(super) compact_tail: Option<CompactReductionTail>,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) enum CompactReducedOperand {
    Cell,
    Scalar(Value),
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) struct CompactReductionTail {
    pub comparison: NativeScalarOp,
    pub compared: [CompactReducedOperand; 2],
    pub arms: [CompactReducedOperand; 2],
    pub operation: NativeScalarOp,
    pub scalar: Value,
    pub scalar_first: bool,
}
impl CompactReductionTail {
    pub(super) fn apply(self, b: &mut FunctionBuilder<'_>, cell: Value, vector: bool) -> Value {
        let kind = b.func.dfg.value_type(cell);
        let scalar = |b: &mut FunctionBuilder<'_>, value| {
            if vector { b.ins().splat(kind, value) } else { value }
        };
        let resolve = |b: &mut FunctionBuilder<'_>, source| match source {
            CompactReducedOperand::Cell => cell,
            CompactReducedOperand::Scalar(value) => scalar(b, value),
        };
        let [left, right] = self.compared.map(|value| resolve(b, value));
        let select = f64_comparison(b, self.comparison, left, right);
        let [yes, no] = self.arms.map(|value| resolve(b, value));
        let guarded = if vector {
            let yes = b.ins().bitcast(types::I64X2, MemFlags::new(), yes);
            let no = b.ins().bitcast(types::I64X2, MemFlags::new(), no);
            let bits = b.ins().bitselect(select, yes, no);
            b.ins().bitcast(kind, MemFlags::new(), bits)
        } else {
            b.ins().select(select, yes, no)
        };
        let scalar = scalar(b, self.scalar);
        let (left, right) = if self.scalar_first { (scalar, guarded) } else { (guarded, scalar) };
        f64_arithmetic(b, self.operation, left, right)
    }
}
/// Finish one ordered accumulator before the shared product emitter stores
/// it. This chooses the source semantics during code generation.
pub(in crate::native_artifact::program) trait ProductCell {
    fn transposed_left(&self) -> bool;
    fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        product: Value,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value;
}

impl ProductCell for Epilogue<'_> {
    fn transposed_left(&self) -> bool {
        self.recipe.transposed_left()
    }
    fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        product: Value,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        Epilogue::apply(self, b, product, row, column, index, vector)
    }
}

/// Compact arrays already use the strict F64 primitive on every lane, including
/// nonfinite values. Their epilogues need neither a finite scan nor a replay.
pub(in crate::native_artifact::program) struct CompactProductCell<'a> {
    pub ops: &'a [(mech_engine::native_artifact::NativeScalarOp, [Source; 2])],
    /// The caller proved every nonscalar input has the exact output shape.
    pub inputs: &'a [(Value, bool)],
    pub transposed_left: bool,
}

impl ProductCell for CompactProductCell<'_> {
    fn transposed_left(&self) -> bool {
        self.transposed_left
    }
    fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        product: Value,
        _: Value,
        _: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        self.apply_products(b, &[product], index, vector)
    }
}

impl CompactProductCell<'_> {
    pub(in crate::native_artifact::program) fn apply_products(
        &self,
        b: &mut FunctionBuilder<'_>,
        products: &[Value],
        index: Value,
        vector: bool,
    ) -> Value {
        let kind = if vector { types::F64X2 } else { types::F64 };
        self.evaluate(b, products, |b, at| {
            let (word, scalar) = self.inputs[at];
            if scalar {
                let v = b.ins().bitcast(types::F64, MemFlags::new(), word);
                if vector { b.ins().splat(kind, v) } else { v }
            } else {
                let ptr = address(b, word, index);
                b.ins().load(kind, MemFlags::new(), ptr, 0)
            }
        })
    }

    fn evaluate(
        &self,
        b: &mut FunctionBuilder<'_>,
        products: &[Value],
        mut load: impl FnMut(&mut FunctionBuilder<'_>, usize) -> Value,
    ) -> Value {
        let mut values = products.to_vec();
        let mut loaded = vec![None; self.inputs.len()];
        for &(op, operands) in self.ops {
            let [a, c] = operands.map(|input| match input {
                Source::Node(at) => values[at],
                Source::External(at) => *loaded[at].get_or_insert_with(|| load(b, at)),
            });
            values.push(f64_arithmetic(b, op, a, c));
        }
        *values.last().expect("product accumulator")
    }

    /// The fixed row schedule admits both adjacent packs in the same row.
    /// Fetch each exact matrix leaf once for the two ordered epilogues.
    pub(super) fn apply_adjacent_pair(
        &self,
        b: &mut FunctionBuilder<'_>,
        products: [Value; 2],
        offset: i32,
    ) -> [Value; 2] {
        let mut leaves = vec![None; self.inputs.len()];
        [0, 1].map(|lane| self.evaluate(b, &[products[lane]], |b, at| {
            let values = leaves[at].get_or_insert_with(|| {
                let (word, scalar) = self.inputs[at];
                if scalar {
                    let word = b.ins().bitcast(types::F64, MemFlags::new(), word);
                    let pack = b.ins().splat(types::F64X2, word);
                    [pack; 2]
                } else {
                    let (low, high) = b.ins().load_f64x2_pair(
                        types::F64X2, MemFlags::new(), word, offset,
                    );
                    [low, high]
                }
            });
            values[lane]
        }))
    }
}

/// A lane mask for nonfinite values. Callers choose the validation boundary;
/// ordinary product/epilogue guards retain their original immediate check.
pub(super) fn nonfinite_mask(b: &mut FunctionBuilder<'_>, value: Value, vector: bool) -> Value {
    let (exponent, mask) = exponent_bits(b, value, vector);
    b.ins().icmp(IntCC::Equal, exponent, mask)
}

pub(super) fn exponent_bits(b: &mut FunctionBuilder<'_>, value: Value, vector: bool) -> (Value, Value) {
    let kind = if vector {
        types::I64.by(2).unwrap()
    } else {
        types::I64
    };
    let bits = b.ins().bitcast(kind, MemFlags::new(), value);
    let mask = b.ins().iconst(types::I64, 0x7ff0000000000000);
    let mask = if vector {
        b.ins().splat(kind, mask)
    } else {
        mask
    };
    let exponent = b.ins().band(bits, mask);
    (exponent, mask)
}
pub(super) fn finite(b: &mut FunctionBuilder<'_>, value: Value, vector: bool, cancelled: Block) {
    let bad = nonfinite_mask(b, value, vector);
    require_finite_mask(b, bad, vector, cancelled);
}

pub(super) fn require_finite_mask(
    b: &mut FunctionBuilder<'_>,
    bad: Value,
    vector: bool,
    cancelled: Block,
) {
    let bad = if vector { b.ins().vany_true(bad) } else { bad };
    let good = b.create_block();
    b.ins().brif(bad, cancelled, &[], good, &[]);
    b.switch_to_block(good);
}

pub(super) fn not_nan(b: &mut FunctionBuilder<'_>, value: Value, vector: bool, cancelled: Block) {
    let nan = b.ins().fcmp(FloatCC::Unordered, value, value);
    let nan = if vector { b.ins().vany_true(nan) } else { nan };
    let good = b.create_block();
    b.ins().brif(nan, cancelled, &[], good, &[]);
    b.switch_to_block(good);
}

impl Leaf {
    fn emit(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        let kind = if vector {
            types::F64.by(2).unwrap()
        } else {
            types::F64
        };
        if self.inline {
            let v = b.ins().bitcast(types::F64, MemFlags::new(), self.scalar);
            return if vector { b.ins().splat(kind, v) } else { v };
        }
        let Some(mode) = self.mode else {
            return Input(self.pointer).emit(b, row, column, index, vector);
        };
        let plain = b.create_block();
        let matrix = b.create_block();
        let done = b.create_block();
        b.append_block_param(done, kind);
        let scalar = b.ins().icmp_imm(IntCC::Equal, mode, 0);
        b.ins().brif(scalar, plain, &[], matrix, &[]);
        b.switch_to_block(plain);
        let v = b.ins().bitcast(types::F64, MemFlags::new(), self.scalar);
        let v = if vector { b.ins().splat(kind, v) } else { v };
        b.ins().jump(done, &[v.into()]);
        b.switch_to_block(matrix);
        let col = b.ins().icmp_imm(IntCC::Equal, mode, 2);
        let coord = b.ins().select(col, row, column);
        let exact = b.ins().icmp_imm(IntCC::Equal, mode, 1);
        let at = b.ins().select(exact, index, coord);
        let pointer = address(b, self.pointer, at);
        if vector {
            let repeated = b.create_block();
            let contiguous = b.create_block();
            b.ins().brif(col, repeated, &[], contiguous, &[]);
            b.switch_to_block(repeated);
            let v = b.ins().load(types::F64, MemFlags::new(), pointer, 0);
            let v = b.ins().splat(kind, v);
            b.ins().jump(done, &[v.into()]);
            b.switch_to_block(contiguous);
            let v = b.ins().load(kind, MemFlags::new(), pointer, 0);
            b.ins().jump(done, &[v.into()]);
        } else {
            let v = b.ins().load(kind, MemFlags::new(), pointer, 0);
            b.ins().jump(done, &[v.into()]);
        }
        b.switch_to_block(done);
        b.block_params(done)[0]
    }
}
impl<'a> Epilogue<'a> {
    fn compact(
        recipe: &'a Candidate,
        inputs: &[(Value, bool)],
        compact_tail: Option<CompactReductionTail>,
    ) -> Self {
        let leaves = inputs.iter().map(|&(word, inline)| Leaf {
            pointer: word,
            scalar: word,
            mode: None,
            inline,
        }).collect();
        Self { recipe, leaves, cancelled: None, compact_tail }
    }

    pub(super) fn new(
        b: &mut FunctionBuilder<'_>, frame: Value, recipe: &'a Candidate,
        is_scalar: &impl Fn(NativeMatchValue) -> bool, cancelled: Block,
    ) -> Self {
        let leaves = recipe
            .external
            .iter()
            .enumerate()
            .map(|(at, &id)| {
                let base = offset_of!(NumericProductFrame, leaves)
                    + at * std::mem::size_of::<NumericProductLeaf>();
                Leaf {
                    pointer: get(b, frame, base + offset_of!(NumericProductLeaf, pointer)),
                    scalar: get(b, frame, base + offset_of!(NumericProductLeaf, scalar)),
                    mode: Some(get(b, frame, base + offset_of!(NumericProductLeaf, mode))),
                    inline: is_scalar(id),
                }
            })
            .collect();
        Self { recipe, leaves, cancelled: Some(cancelled), compact_tail: None }
    }

    pub(super) fn transposed_left(&self) -> bool {
        self.recipe.transposed_left()
    }

    fn expression(
        &self,
        b: &mut FunctionBuilder<'_>,
        mut values: Vec<Option<Value>>,
        end: usize,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        let start = values.len();
        let mut external = vec![None; self.leaves.len()];
        for (at, node) in self.recipe.nodes.iter().take(end).enumerate().skip(start) {
            let args = node.inputs.map(|source| match source {
                Source::Node(n) => {
                    values[n].expect("proved cell source excludes virtual transpose")
                }
                Source::External(n) => match external[n] {
                    Some(v) => v,
                    None => {
                        let v = self.leaves[n].emit(b, row, column, index, vector);
                        external[n] = Some(v);
                        v
                    }
                },
            });
            let value = match node.kind {
                Kind::Elementwise(op) => f64_arithmetic(b, op, args[0], args[1]),
                Kind::Unary(op) => f64_unary(b, op, args[0]),
                _ => unreachable!("source-closed cell expression"),
            };
            // Every consumed intermediate must be finite; otherwise discard
            // private output and replay the unchanged original source, whose
            // input validation and NaN payload behavior remain authoritative.
            if let Some(cancelled) = self.cancelled {
                if at + 1 < self.recipe.nodes.len()
                    || matches!(node.kind, Kind::Unary(_))
                    || self.recipe.finite(at).is_some()
                {
                    finite(b, value, vector, cancelled);
                } else if self.recipe.input_validation == InputValidation::ConsumedWithFinalNanGuard {
                    // The accepted final operation permits infinity. Reject only
                    // NaN from a newly consumed input, preserving that same route.
                    not_nan(b, value, vector, cancelled);
                }
            }
            values.push(Some(value));
        }
        values.last().copied().flatten().expect("final scalar cell")
    }
    pub(super) fn apply(
        &self,
        b: &mut FunctionBuilder<'_>,
        product: Value,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        if let Some(cancelled) = self.cancelled {
            finite(b, product, vector, cancelled);
        }
        // The virtual view has no per-cell scalar. Keep its node slot empty;
        // the closed source proof permits it only as the product's operand.
        let mut values = vec![None; self.recipe.product_index().expect("selected product")];
        values.push(Some(product));
        self.expression(
            b,
            values,
            self.recipe.nodes.len(),
            row,
            column,
            index,
            vector,
        )
    }
    pub(super) fn term(
        &self,
        b: &mut FunctionBuilder<'_>,
        row: Value,
        column: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        let end = self.recipe.reduction().map_or(self.recipe.nodes.len(), |(sum, _)| sum);
        if end == 0 {
            let Source::External(at) = self.recipe.nodes[0].inputs[0] else {
                unreachable!("a leading sum reads an external matrix");
            };
            return Input(self.leaves[at].pointer).emit(b, row, column, index, vector);
        }
        self.expression(b, Vec::new(), end, row, column, index, vector)
    }

    pub(super) fn finish_sum(
        &self,
        b: &mut FunctionBuilder<'_>,
        sum: Value,
        index: Value,
        vector: bool,
    ) -> Value {
        let (node, axis) = self.recipe.reduction().expect("selected ordered sum");
        if node + 1 == self.recipe.nodes.len() {
            if let Some(cancelled) = self.cancelled && self.recipe.finite(node).is_some() {
                finite(b, sum, vector, cancelled);
            }
            return sum;
        }
        // A nonfinite intermediate belongs to the ordinary source path.
        if let Some(cancelled) = self.cancelled {
            finite(b, sum, vector, cancelled);
        }
        let mut values = vec![None; node];
        values.push(Some(sum));
        let zero = b.ins().iconst(types::I64, 0);
        let (row, column) = if axis == 0 { (zero, index) } else { (index, zero) };
        let result = self.expression(
            b, values, self.recipe.nodes.len(), row, column, index, vector,
        );
        if let Some(cancelled) = self.cancelled
            && self.recipe.finite(self.recipe.nodes.len() - 1).is_none()
            && matches!(self.recipe.nodes.last().unwrap().kind, Kind::Elementwise(_))
        {
            not_nan(b, result, vector, cancelled);
        }
        result
    }
}
/// An exact matrix leaf supplies its canonical cells; a scalar leaf supplies
/// its raw bits. Compact operators use the same strict F64 instructions on
/// nonfinite words as the ordinary numeric entry.
pub(in crate::native_artifact::program) fn emit_compact_sum(
    b: &mut FunctionBuilder<'_>,
    recipe: &Candidate,
    inputs: &[(Value, bool)],
    output: Value,
    count: Value,
    inner: Value,
    axis: usize,
    compact_tail: Option<CompactReductionTail>,
    done: Block,
) {
    let terms = Epilogue::compact(recipe, inputs, compact_tail);
    super::numeric_reduction_producers::emit(b, output, count, inner, axis, &terms, done);
}

fn get(b: &mut FunctionBuilder<'_>, frame: Value, offset: usize) -> Value {
    b.ins()
        .load(types::I64, MemFlags::new(), frame, offset as i32)
}
// Shared checked numeric body. A consumer can keep this field private until
// one final aggregate publication; instruction selection/order are unchanged.
pub(super) fn emit_at(
    b: &mut FunctionBuilder<'_>,
    frame: Value,
    recipe: &Candidate,
    is_scalar: &impl Fn(NativeMatchValue) -> bool,
    row_pairs: bool,
    row_quartets: bool,
    cancelled: Block,
    complete: Block,
) -> Value {
    if let Some(roots) = recipe.product_tree_roots() {
        return tiles::emit(b, frame, roots, row_pairs, row_quartets, cancelled, complete);
    }
    let left = get(b, frame, offset_of!(NumericBinaryFrame, left));
    let right = get(b, frame, offset_of!(NumericBinaryFrame, right));
    let output = get(b, frame, offset_of!(NumericBinaryFrame, output));
    let count = get(b, frame, offset_of!(NumericBinaryFrame, count));
    let columns = get(b, frame, offset_of!(NumericBinaryFrame, columns));
    let inner = get(b, frame, offset_of!(NumericBinaryFrame, inner));
    if let Some(route) = recipe.reduction_broadcast() {
        // Broadcast rows can be emitted by the shared contiguous binary
        // kernel. Validate its completed private output before publication.
        let checked = recipe.finite(recipe.nodes.len() - 1).is_some();
        let end = if checked { b.create_block() } else { complete };
        broadcasts::emit(b, frame, route, left, right, output, count, columns, inner, cancelled, end);
        if checked {
            b.switch_to_block(end);
            chains::pairs_and_tail(b, count, |b, index, vector| {
                let cell = address(b, output, index);
                let value = b.ins().load(chains::lane_type(vector), MemFlags::new(), cell, 0);
                finite(b, value, vector, cancelled);
            });
            b.ins().jump(complete, &[]);
        }
    } else if let Some(roots) = recipe.chain_roots() {
        chains::emit(
            b, frame, roots, output, count, columns, inner, cancelled, complete,
        );
    } else {
        let epilogue = Epilogue::new(b, frame, recipe, is_scalar, cancelled);
        if let Some(axis) = recipe.reduction_axis() {
            super::numeric_reduction_producers::emit(
                b, output, count, inner, axis, &epilogue, complete,
            );
        } else if recipe.pointwise() {
            super::numeric_pointwise::emit(b, output, count, columns, &epilogue, complete);
        } else {
            if !epilogue.transposed_left() {
                let wide = b.create_block();
                let narrow = b.create_block();
                let four_pairs = b.ins().icmp_imm(IntCC::UnsignedGreaterThanOrEqual, columns, 8);
                b.ins().brif(four_pairs, wide, &[], narrow, &[]);
                b.switch_to_block(wide);
                epilogue_tiles::emit(b, left, right, output, count, columns, inner, &epilogue, 2, false, None);
                b.ins().jump(complete, &[]);
                b.switch_to_block(narrow);
            }
            super::numeric_product::emit_epilogue(
                b,
                left,
                right,
                output,
                count,
                columns,
                inner,
                &epilogue,
                row_pairs,
                row_quartets,
                complete,
            );
        }
    }
    count
}

pub(in crate::native_artifact) fn emit_entry(
    b: &mut FunctionBuilder<'_>,
    hooks: &Hooks,
    site: usize,
    recipe: &Candidate,
    locals: Value,
    is_scalar: impl Fn(NativeMatchValue) -> bool,
    row_pairs: bool,
    row_quartets: bool,
    target: Block,
    error: Block,
) -> Result<(), NativeCompileError> {
    if recipe.entry as usize != site
        || (recipe.reduction_axis().is_none()
            && recipe.product_index().is_none()
            && !recipe.pointwise()
            && recipe.reduction_broadcast().is_none())
        || recipe.nodes.len() < 2
    {
        return Err(backend("product epilogue lost source entry"));
    }
    let scalar_operand = recipe.steps.iter().find_map(|step| match *step {
        Step::ScalarOperand {
            op, inputs, output, ..
        } => {
            let checked = recipe.steps.iter().find_map(|step| match *step {
                Step::ScalarFinite { input, output: result, .. } if input == output => Some(result),
                _ => None,
            });
            Some((op, inputs, checked.unwrap_or(output), checked.is_some()))
        }
        _ => None,
    });
    let ordinary = b.create_block();
    hooks.library_words(
        b,
        site,
        GlobalHelper::NumericProductPrepare,
        recipe.scalars.len(),
        error,
        |b, index| {
            let (_, id) = recipe.scalars[index];
            if let Some((op, [left, right], output, checked)) = scalar_operand
                && output == id
            {
                let left = crate::native_artifact::control_compiler::load(b, locals, left)?;
                let right = crate::native_artifact::control_compiler::load(b, locals, right)?;
                let word = crate::native_artifact::compiler::primitive(
                    b, op, &[left, right], error,
                );
                if checked {
                    // This is a speculative argument only. If it cannot be
                    // supplied, execute the product and then the original
                    // scalar check in source order before any loan opens.
                    let value = b.ins().bitcast(types::F64, MemFlags::new(), word);
                    finite(b, value, false, ordinary);
                }
                return Ok(word);
            }
            crate::native_artifact::control_compiler::load(b, locals, id)
        },
    )?;
    let frame = b.ins().load(types::I64, MemFlags::new(), hooks.result, 0);
    let native = b.create_block();
    let cancelled = b.create_block();
    let complete = b.create_block();
    b.ins().brif(frame, native, &[], ordinary, &[]);
    b.switch_to_block(native);
    let count = emit_at(
        b,
        frame,
        recipe,
        &is_scalar,
        row_pairs,
        row_quartets,
        cancelled,
        complete,
    );
    for (block, cancel, ready, target) in [(complete, 0, 1, target), (cancelled, 1, 0, ordinary)] {
        b.switch_to_block(block);
        let status = b.ins().iconst(types::I64, cancel);
        hooks.call(
            b,
            site,
            GlobalHelper::NumericProductFinish,
            [frame, count, status],
            error,
        );
        let actual = b.ins().load(types::I64, MemFlags::new(), hooks.result, 0);
        let valid = b.ins().icmp_imm(IntCC::Equal, actual, ready);
        guard(
            b,
            valid,
            error,
            crate::native_artifact::abi::STATUS_INTEGRITY,
        );
        b.ins().jump(target, &[]);
    }
    b.switch_to_block(ordinary);
    Ok(())
}
