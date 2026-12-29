//! Dense F64 operations over the compact path's borrowed and private array views.
use super::{
    arrays::{self, Arrays},
    flow::Flow,
    layout::{ARRAY_OWNER, Layout, LayoutKind},
    owner_flow::OwnerFlow,
    phases::Phase,
    recipes::Recipe,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::common::ssa_words::Words,
    compact_runtime::INVALID,
    compiler::{backend, guard},
    program::{
        codegen::{
            numeric_binary, numeric_broadcast_rows, numeric_pointwise, numeric_product, numeric_sum,
            numeric_transpose,
        },
        prepare::{PreparedNativeProgram, numeric_product_epilogues::{Candidate, Source as ProductSource, Step as ProductStep}},
    },
};
use cranelift_codegen::ir::{Block, FuncRef, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_core::{DimensionExpr, SchemaBody};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeMatchValue as Source, NativeProgramFacts,
    NativeProgramLibraryTemplate, NativeProgramProducerRole as Producer, NativeScalarOp,
};
use std::collections::BTreeMap;

#[path = "scalar_division.rs"]
pub(super) mod scalar_division;

#[path = "column_product.rs"]
pub(super) mod column_product;

#[path = "inverse_transposes.rs"]
pub(super) mod inverse;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ProductView {
    BorrowedTranspose,
    BorrowedRightTranspose,
    TransposedLeftOperand,
    SameSourceRightGram,
    SameSourceGram { diagonal_fill: Option<u64> },
}

/// The prepared expression already proves that every intermediate use is
/// contained in the same source slice. A virtual transpose may be copied
/// between exact alias slots, but only this product can read its cells.
pub(super) fn product_views(
    prepared: &PreparedNativeProgram,
    actions: &[Recipe],
    layout: &Layout,
    owners: &OwnerFlow,
    phases: &[&Phase],
    owns_site: impl Fn(usize) -> bool,
) -> (BTreeMap<usize, ProductView>, Vec<serde_json::Value>, Vec<Candidate>) {
    let operators = &prepared.metadata().numeric_binary;
    let right_views: BTreeMap<_, _> =
        crate::native_artifact::program::prepare::numeric_product_epilogues::derive_right_views(
            prepared.plan(), operators,
        )
        .into_iter()
        .map(|proof| (proof.entry as usize, proof))
        .collect();
    let mut views = BTreeMap::new();
    let mut decisions = Vec::new();
    let mut right_grams = Vec::new();
    for entry in 0..actions.len() {
        let Some(proof) = operators.transpose_epilogue(entry)
            .filter(|proof| proof.product_index().is_some())
            .or_else(|| right_views.get(&entry))
        else {
            continue;
        };
        let Some(ordinal) = proof.product_index() else {
            continue;
        };
        let view = &proof.nodes[0];
        let product = &proof.nodes[ordinal];
        let transposed_rhs = match product.inputs {
            [ProductSource::Node(0), other] if other != ProductSource::Node(0) => false,
            [other, ProductSource::Node(0)] if other != ProductSource::Node(0) => true,
            _ => continue,
        };
        if !proof.elided_values.contains(&view.output.get())
            || proof.nodes.iter().enumerate().skip(1).any(|(index, node)| {
                index != ordinal && node.operands().contains(&ProductSource::Node(0))
            })
            || !proof.steps.iter().all(|step| owns_site(step.site() as usize))
        {
            continue;
        }
        let producer = view.site as usize;
        let consumer = product.site as usize;
        let supported = |site, kernel| {
            matches!(actions[site], Recipe::Numeric { operation, .. } if operation.kernel == kernel)
        };
        if supported(producer, Kernel::Transpose)
            && supported(consumer, Kernel::Product)
            && !views.contains_key(&producer)
            && !views.contains_key(&consumer)
        {
            if !phases.is_empty() {
                let Some(last) = proof.steps.iter().position(|step| step.site() as usize == consumer) else {
                    continue;
                };
                // Discovery certifies a linear single-entry sequence and
                // excludes all escaping intermediate and alias reads. The
                // producer dominates the consumer in the original CFG.
                let prefix = &proof.steps[..=last];
                let lifetime: Vec<_> = prefix.iter().map(|step| step.site() as usize).collect();
                let ProductSource::External(root) = view.inputs[0] else { continue };
                let backing = layout.slot(proof.external[root].get()) + ARRAY_OWNER;
                let owned = |value| layout.slot(value) + ARRAY_OWNER;
                let mut private = vec![owned(view.output.get())];
                private.extend(proof.steps.iter().filter_map(|step| match step {
                    ProductStep::Alias { source: ProductSource::Node(0), output, .. } => Some(owned(output.get())),
                    _ => None,
                }));
                if let Some((header, reason)) = phases.iter().find_map(|phase|
                    phase.view_conflict(prepared.plan(), &lifetime, &private, backing, owners)
                        .map(|reason| (phase.header, reason)))
                {
                    decisions.push(serde_json::json!({"producer":producer,"consumer":consumer,
                        "selected":false,"phase_header":header,"reason":reason}));
                    continue;
                }
            }
            // Match both operands to the exact same source in this transpose-
            // product pair. Equal data, equal shapes or runtime aliases of
            // distinct source values do not establish the required identity.
            let other = product.inputs[usize::from(!transposed_rhs)];
            let same_source = view.inputs[0] == other;
            // A selected product may consume two independent row banks.
            // Only the ordinary reflected product needs operand identity.
            if transposed_rhs {
                right_grams.push(proof.clone());
                if !same_source { continue; }
            }
            let mut decision = serde_json::json!({"producer":producer,"consumer":consumer,"selected":true});
            let consumer_view = if transposed_rhs {
                decision["transposed_operand"] = "right".into();
                decision["symmetric_product"] = true.into();
                ProductView::SameSourceRightGram
            } else if same_source {
                decision["symmetric_product"] = true.into();
                ProductView::SameSourceGram { diagonal_fill: None }
            } else {
                ProductView::TransposedLeftOperand
            };
            decisions.push(decision);
            let producer_view = if transposed_rhs {
                ProductView::BorrowedRightTranspose
            } else {
                ProductView::BorrowedTranspose
            };
            views.insert(producer, producer_view);
            views.insert(consumer, consumer_view);
        }
    }
    right_grams.extend(
        crate::native_artifact::program::prepare::numeric_product_epilogues::derive_paired_right_views(
            prepared.plan(), operators,
        ),
    );
    // These discoverers can describe overlapping ranges. Give the longest
    // proved computation first refusal before a suffix claims its sites.
    // A rejected range leaves every shorter candidate available.
    right_grams.sort_by_key(|proof| (std::cmp::Reverse(proof.steps.len()), proof.entry));
    (views, decisions, right_grams)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kernel {
    Product,
    Transpose,
    Unary(NativeScalarOp),
    Sum(usize),
    Elementwise(NativeScalarOp),
}

#[path = "shared_products.rs"]
pub(super) mod shared_products;

#[path = "matrix_storage.rs"]
pub(super) mod storage;
#[path = "ordered_reductions.rs"]
pub(super) mod reductions;

#[path = "scaled_pointwise.rs"]
pub(super) mod scaled_pointwise;

#[path = "outer_updates.rs"]
pub(super) mod outer_updates;
#[path = "connected_outer_products.rs"]
pub(super) mod connected_outer_products;

#[path = "compact_column_epilogues.rs"]
pub(super) mod column_epilogues;

#[path = "selected_gram.rs"]
pub(super) mod selected_gram;
#[path = "gram_division.rs"]
pub(super) mod gram_division;
#[path = "triangular_product.rs"]
pub(super) mod triangular_product;

/// The optional bounded-allocator adapter uses the same source graph as the
/// automatic planner and preserves its existing metadata shape.
pub(super) fn workspace_allocation_graph(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    layout: &Layout,
    actions: &[Recipe],
    inputs: &[u32],
    outputs: &[u32],
) -> Option<serde_json::Value> {
    storage::workspace_graph(plan, layout, actions, inputs, outputs)
}

#[derive(Clone, Copy, Debug)]
enum Axis {
    Fixed(u64),
    Parameter {
        ordinal: u32,
        minimum: u64,
        maximum: Option<u64>,
    },
}

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct Operation {
    kernel: Kernel,
    shape: [Axis; 2],
}

impl Operation {
    pub(super) fn is_division(self) -> bool {
        self.kernel == Kernel::Elementwise(NativeScalarOp::F64Div)
    }

    pub(super) fn is_transpose(self) -> bool {
        self.kernel == Kernel::Transpose
    }

    fn fixed_transpose_tile(self) -> Option<[u64; 2]> {
        let [Axis::Fixed(rows), Axis::Fixed(columns)] = self.shape else {
            return None;
        };
        [rows, columns].into_iter().all(|axis| {
            axis >= 2 && axis % 2 == 0 && axis <= i32::MAX as u64 / 8
        }).then_some([rows, columns])
    }

    /// The exact selected factory determines both the numerical operation
    /// and its output schema. Compound dimensions keep their ordinary route.
    pub(super) fn derive(template: &NativeProgramLibraryTemplate) -> Option<Self> {
        let kernel = if template.f64_matrix_product() {
            Kernel::Product
        } else if template.f64_matrix_transpose() {
            Kernel::Transpose
        } else if let Some(operation) = template.f64_matrix_unary_op() {
            Kernel::Unary(operation)
        } else if let Some(axis) = template.f64_matrix_sum_axis() {
            Kernel::Sum(axis)
        } else if let Some(operation) = template.f64_matrix_binary_op() {
            Kernel::Elementwise(operation)
        } else {
            return None;
        };
        let output = template.output();
        let SchemaBody::Matrix { dimensions, .. } = output.body() else {
            return None;
        };
        let [rows, columns] = dimensions.as_ref() else {
            return None;
        };
        let parameters = output.dimension_parameters();
        if parameters.iter().enumerate().any(|(i, _)| {
            ![rows, columns]
                .into_iter()
                .any(|axis| matches!(axis, DimensionExpr::Parameter(id) if id.get() as usize == i))
        }) {
            return None;
        }
        let axis = |dimension: &DimensionExpr| match dimension {
            DimensionExpr::Constant(value) => Some(Axis::Fixed(*value)),
            DimensionExpr::Parameter(id) => {
                let parameter = parameters.get(id.get() as usize)?;
                let DimensionExpr::Constant(minimum) = parameter.lower_bound() else {
                    return None;
                };
                let maximum = match parameter.upper_bound() {
                    Some(DimensionExpr::Constant(value)) => Some(*value),
                    Some(_) => return None,
                    None => None,
                };
                Some(Axis::Parameter {
                    ordinal: id.get(),
                    minimum: *minimum,
                    maximum,
                })
            }
            _ => None,
        };
        Some(Self {
            kernel,
            shape: [axis(rows)?, axis(columns)?],
        })
    }

    fn shared_axis(&self) -> bool {
        matches!(self.shape, [Axis::Parameter { ordinal: a, .. }, Axis::Parameter { ordinal: c, .. }] if a == c)
    }

    fn admits_shape(&self, axes: [u64; 2]) -> bool {
        (!self.shared_axis() || axes[0] == axes[1])
            && axes.into_iter().zip(self.shape).all(|(extent, axis)| match axis {
                Axis::Fixed(fixed) => extent == fixed,
                Axis::Parameter { minimum, maximum, .. } => {
                    extent >= minimum && maximum.is_none_or(|upper| extent <= upper)
                }
            })
    }

    fn check_shape(&self, b: &mut FunctionBuilder<'_>, axes: [Value; 2], error: Block) {
        for (extent, axis) in axes.into_iter().zip(self.shape) {
            match axis {
                Axis::Fixed(fixed) => {
                    let valid = b.ins().icmp_imm(IntCC::Equal, extent, fixed as i64);
                    guard(b, valid, error, INVALID);
                }
                Axis::Parameter {
                    minimum, maximum, ..
                } => {
                    if minimum != 0 {
                        let valid = b.ins().icmp_imm(
                            IntCC::UnsignedGreaterThanOrEqual,
                            extent,
                            minimum as i64,
                        );
                        guard(b, valid, error, INVALID);
                    }
                    if let Some(maximum) = maximum {
                        let valid = b.ins().icmp_imm(
                            IntCC::UnsignedLessThanOrEqual,
                            extent,
                            maximum as i64,
                        );
                        guard(b, valid, error, INVALID);
                    }
                }
            }
        }
        if self.shared_axis() {
            let valid = b.ins().icmp(IntCC::Equal, axes[0], axes[1]);
            guard(b, valid, error, INVALID);
        }
    }
}

fn cell_count(b: &mut FunctionBuilder<'_>, rows: Value, columns: Value, error: Block) -> Value {
    let (count, overflow) = b.ins().umul_overflow(rows, columns);
    let valid = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    guard(b, valid, error, INVALID);
    count
}

#[path = "automatic_products.rs"]
pub(super) mod automatic;

struct View {
    data: Value,
    len: Value,
    capacity: Value,
    rows: Value,
    columns: Value,
    owner: Value,
}
impl View {
    fn read(
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        source: Source,
        error: Block,
    ) -> Result<Self, NativeCompileError> {
        let lanes = arrays::read(words, b, layout, source)
            .try_into()
            .map_err(|_| backend("compact F64 operation requires a typed array view"))?;
        Ok(Self::from_lanes(b, lanes, error))
    }

    fn from_lanes(
        b: &mut FunctionBuilder<'_>,
        [data, len, capacity, rows, columns, owner]: [Value; 6],
        error: Block,
    ) -> Self {
        Self::validate(b, data, len, capacity, rows, columns, error);
        Self { data, len, capacity, rows, columns, owner }
    }
    fn check_finite(&self, b: &mut FunctionBuilder<'_>, error: Block) {
        let scan = b.create_block();
        let done = b.create_block();
        b.append_block_param(scan, types::I64);
        let zero = b.ins().iconst(types::I64, 0);
        b.ins().brif(self.len, scan, &[zero.into()], done, &[]);
        b.switch_to_block(scan);
        let index = b.block_params(scan)[0];
        let offset = b.ins().ishl_imm(index, 3);
        let address = b.ins().iadd(self.data, offset);
        let bits = b.ins().load(types::I64, MemFlags::new(), address, 0);
        crate::native_artifact::compiler::primitive(b, NativeScalarOp::F64RequireFinite, &[bits], error);
        let next = b.ins().iadd_imm(index, 1);
        let more = b.ins().icmp(IntCC::UnsignedLessThan, next, self.len);
        b.ins().brif(more, scan, &[next.into()], done, &[]);
        b.switch_to_block(done);
    }

    fn disjoint(&self, b: &mut FunctionBuilder<'_>, peer: &Self) -> Value {
        // The complete current spans passed the overflow check.
        let source_bytes = b.ins().ishl_imm(self.len, 3);
        let peer_bytes = b.ins().ishl_imm(peer.len, 3);
        let source_end = b.ins().iadd(self.data, source_bytes);
        let peer_end = b.ins().iadd(peer.data, peer_bytes);
        let source_first = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, source_end, peer.data);
        let peer_first = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, peer_end, self.data);
        b.ins().bor(source_first, peer_first)
    }

    fn validate(
        b: &mut FunctionBuilder<'_>, data: Value, len: Value, capacity: Value,
        rows: Value, columns: Value, error: Block,
    ) {
        let count = cell_count(b, rows, columns, error);
        let size = b.ins().icmp(IntCC::Equal, count, len);
        let initialized = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, len, capacity);
        let representable =
            b.ins()
                .icmp_imm(IntCC::UnsignedLessThanOrEqual, len, (isize::MAX / 8) as i64);
        let size = b.ins().band(size, initialized);
        let size = b.ins().band(size, representable);
        guard(b, size, error, INVALID);

        // The compact ABI caller owns each complete input span for the
        // synchronous entry. Internal views have the same shape contract.
        let empty = b.ins().icmp_imm(IntCC::Equal, len, 0);
        let nonnull = b.ins().icmp_imm(IntCC::NotEqual, data, 0);
        let address = b.ins().bor(empty, nonnull);
        let low = b.ins().band_imm(data, 7);
        let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
        let address = b.ins().band(address, aligned);
        let bytes = b.ins().imul_imm(len, 8);
        let (_, overflow) = b.ins().uadd_overflow(data, bytes);
        let in_range = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        let address = b.ins().band(address, in_range);
        guard(b, address, error, INVALID);
    }
}

/// Validate the initialized span at the checked source edge. A later operation
/// can turn an infinity into a finite value, so checking only at publication
/// would change the first failing operation.
pub(super) fn require_finite(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    layout: &Layout,
    source: Source,
    output: Source,
    error: Block,
) -> Result<(), NativeCompileError> {
    let view = View::read(b, words, layout, source, error)?;
    view.check_finite(b, error);
    // Forward the descriptor only after every check has succeeded. OwnerFlow
    // handles transfer or retention just as for a source copy.
    arrays::write(
        words,
        b,
        layout.slot(output.get()),
        &[view.data, view.len, view.capacity, view.rows, view.columns, view.owner],
    );
    Ok(())
}

enum Operand {
    Scalar(Value),
    Matrix(View),
}

impl Operand {
    fn read(
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        source: Source,
        error: Block,
    ) -> Result<Self, NativeCompileError> {
        if matches!(
            layout.ty(source.get()).kind,
            LayoutKind::Scalar {
                bytes: 8,
                float: true,
                ..
            }
        ) {
            Ok(Self::Scalar(words.read(b, layout.slot(source.get()))))
        } else {
            Ok(Self::Matrix(View::read(b, words, layout, source, error)?))
        }
    }

    fn axes(&self, b: &mut FunctionBuilder<'_>) -> [Value; 2] {
        match self {
            Self::Scalar(_) => [b.ins().iconst(types::I64, 1); 2],
            Self::Matrix(view) => [view.rows, view.columns],
        }
    }

    fn broadcast(&self, b: &mut FunctionBuilder<'_>, rows: Value, columns: Value) -> [Value; 3] {
        let zero = b.ins().iconst(types::I64, 0);
        let view = match self {
            Self::Scalar(value) => return [zero, *value, zero],
            Self::Matrix(view) => view,
        };
        let equal_rows = b.ins().icmp(IntCC::Equal, view.rows, rows);
        let equal_columns = b.ins().icmp(IntCC::Equal, view.columns, columns);
        let exact = b.ins().band(equal_rows, equal_columns);
        let one_row = b.ins().icmp_imm(IntCC::Equal, view.rows, 1);
        let one_column = b.ins().icmp_imm(IntCC::Equal, view.columns, 1);
        let single = b.ins().band(one_row, one_column);
        let read = b.create_block();
        let modes = b.create_block();
        b.append_block_param(modes, types::I64);
        b.ins().brif(single, read, &[], modes, &[zero.into()]);
        b.switch_to_block(read);
        let scalar = b.ins().load(types::I64, MemFlags::new(), view.data, 0);
        b.ins().jump(modes, &[scalar.into()]);
        b.switch_to_block(modes);
        let scalar = b.block_params(modes)[0];
        // Match resident priority: exact, singleton, column, then row.
        let scalar_mode = zero;
        let exact_mode = b.ins().iconst(types::I64, 1);
        let column_mode = b.ins().iconst(types::I64, 2);
        let row_mode = b.ins().iconst(types::I64, 3);
        let column = b.ins().band(equal_rows, one_column);
        let vector = b.ins().select(column, column_mode, row_mode);
        let nonexact = b.ins().select(single, scalar_mode, vector);
        let mode = b.ins().select(exact, exact_mode, nonexact);
        [view.data, scalar, mode]
    }
}

fn broadcast_axis(b: &mut FunctionBuilder<'_>, a: Value, c: Value, error: Block) -> Value {
    let same = b.ins().icmp(IntCC::Equal, a, c);
    let left_repeats = b.ins().icmp_imm(IntCC::Equal, a, 1);
    let right_repeats = b.ins().icmp_imm(IntCC::Equal, c, 1);
    let one_repeats = b.ins().bor(left_repeats, right_repeats);
    let valid = b.ins().bor(same, one_repeats);
    guard(b, valid, error, INVALID);
    let extent = b.ins().select(left_repeats, c, a);
    let fits = b
        .ins()
        .icmp_imm(IntCC::UnsignedLessThanOrEqual, extent, u32::MAX as i64);
    guard(b, fits, error, INVALID);
    extent
}

#[derive(Clone, Copy)]
pub(super) struct MatrixReuse {
    pub operand: usize,
    pub source_owner: usize,
    pub result_owner: usize,
}

impl MatrixReuse {
    pub fn storage(self) -> (usize, usize, bool) {
        (self.source_owner, self.result_owner, true)
    }
}

/// A collection's builder and its finished value share a logical home. The
/// finish must be the only completed producer and dominate the first use.
fn local_backing_site(facts: &NativeProgramFacts<'_>, value: Source) -> Option<u32> {
    let plan = facts.plan();
    match facts.definition_sites(value.get()).ok()? {
        [definition] if definition.role() == Producer::Library => {
            let site = definition.site()?;
            let Action::LibraryCall {
                template, output, ..
            } = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            (*output == value
                && (template.f64_matrix_product()
                    || template.f64_matrix_unary_op().is_some()
                    || template.f64_matrix_sum_axis().is_some()
                    || template.f64_matrix_binary_op().is_some()))
            .then_some(site)
        }
        [a, b] => {
            let (builder, finish) = if a.role() == Producer::CollectionBuilder {
                (a, b)
            } else {
                (b, a)
            };
            if builder.role() != Producer::CollectionBuilder
                || finish.role() != Producer::MaterializedCollection
            {
                return None;
            }
            let start = builder.site()?;
            let site = finish.site()?;
            let Action::CollectionBegin { collection } = plan.blocks()[start as usize].action()
            else {
                return None;
            };
            let Action::CollectionFinish {
                collection: completed,
            } = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            (collection == completed && plan.collections()[*collection as usize].output() == value)
                .then_some(site)
        }
        _ => None,
    }
}

/// Select a final payload use whose held reference can move to the result.
/// Execution checks that the selected backing is exclusive before writing it.
pub(super) fn matrix_reuses(
    prepared: &PreparedNativeProgram,
    flow: &Flow,
    layout: &Layout,
    actions: &[Recipe],
    owners: &OwnerFlow,
) -> Vec<Option<MatrixReuse>> {
    let facts = prepared.plan().facts();
    actions
        .iter()
        .enumerate()
        .map(|(site, action)| {
            let Recipe::Numeric { operation, operands, output } = action else {
                return None;
            };
            if !flow.reachable[site] || flow.skip_action[site] {
                return None;
            }
            let last_use = |operand, source: Source| {
                if !matches!(layout.ty(source.get()).kind, LayoutKind::Array { .. }) {
                    return None;
                }
                let source_owner = layout.slot(source.get()) + ARRAY_OWNER;
                if owners.live_after(site, source_owner)
                    || !owners.can_finish_consumed_source(site, source_owner)
                {
                    return None;
                }
                Some(MatrixReuse {
                    operand,
                    source_owner,
                    result_owner: layout.slot(output.get()) + ARRAY_OWNER,
                })
            };
            match (operation.kernel, operands.as_ref()) {
                (Kernel::Transpose, [source])
                    if operation.fixed_transpose_tile().is_some_and(|[rows, columns]| rows == columns) =>
                {
                    last_use(0, *source)
                }
                (
                    Kernel::Elementwise(
                        NativeScalarOp::F64Add | NativeScalarOp::F64Sub
                        | NativeScalarOp::F64Mul | NativeScalarOp::F64Div,
                    ),
                    [left, right],
                ) if left != right => operands.iter().enumerate().find_map(|(operand, source)| {
                    let proof = last_use(operand, *source)?;
                    let producer = local_backing_site(&facts, *source)?;
                    if flow.skip_action[producer as usize]
                        || !facts.strictly_dominates(producer, site as u32).ok()?
                    {
                        return None;
                    }
                    // Finishing a materialized collection publishes a canonical
                    // matrix. A transpose may only be a borrowed view. Reuse
                    // still requires the current shape, disjointness, exclusive
                    // ownership and automatic allocation mode at execution.
                    match &actions[producer as usize] {
                        Recipe::Numeric { operation, output, .. }
                            if output == source && operation.kernel != Kernel::Transpose => {}
                        Recipe::None if matches!(
                            prepared.plan().blocks()[producer as usize].action(),
                            Action::CollectionFinish { .. }
                        ) => {}
                        _ => return None,
                    }
                    Some(proof)
                }),
                _ => None,
            }
        })
        .collect()
}

enum Computation {
    Product(View, View),
    Transpose(View),
    Unary(NativeScalarOp, View),
    Sum(usize, View),
    Binary(NativeScalarOp, Operand, Operand),
}

pub(super) fn emit(
    operation: &Operation,
    arrays: &Arrays,
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    layout: &Layout,
    operands: &[Source],
    output: Source,
    view: Option<ProductView>,
    right_loan: Option<Value>,
    paired: Option<Value>,
    reuse: Option<(FuncRef, usize)>,
    scalar_division: Option<FuncRef>,
    column_product: Option<FuncRef>,
    error: Block,
) -> Result<(), NativeCompileError> {
    let (computation, rows, columns) = match (operation.kernel, operands) {
        (Kernel::Product, [lhs, rhs]) => {
            let left = View::read(b, words, layout, *lhs, error)?;
            let right = View::read(b, words, layout, *rhs, error)?;
            let aligned = b.ins().icmp(IntCC::Equal, left.columns, right.rows);
            guard(b, aligned, error, INVALID);
            let (rows, columns) = (left.rows, right.columns);
            (Computation::Product(left, right), rows, columns)
        }
        (Kernel::Transpose, [source]) => {
            let input = View::read(b, words, layout, *source, error)?;
            let (rows, columns) = (input.columns, input.rows);
            (Computation::Transpose(input), rows, columns)
        }
        (Kernel::Unary(op), [source]) => {
            let input = View::read(b, words, layout, *source, error)?;
            let (rows, columns) = (input.rows, input.columns);
            (Computation::Unary(op, input), rows, columns)
        }
        (Kernel::Sum(axis), [source]) => {
            let input = View::read(b, words, layout, *source, error)?;
            let one = b.ins().iconst(types::I64, 1);
            let (rows, columns) = if axis == 0 {
                (one, input.columns)
            } else {
                (input.rows, one)
            };
            (Computation::Sum(axis, input), rows, columns)
        }
        (Kernel::Elementwise(op), [lhs, rhs]) => {
            let left = Operand::read(b, words, layout, *lhs, error)?;
            let right = Operand::read(b, words, layout, *rhs, error)?;
            let [lr, lc] = left.axes(b);
            let [rr, rc] = right.axes(b);
            let rows = broadcast_axis(b, lr, rr, error);
            let columns = broadcast_axis(b, lc, rc, error);
            (Computation::Binary(op, left, right), rows, columns)
        }
        _ => return Err(backend("compact F64 operation source arity differs")),
    };
    operation.check_shape(b, [rows, columns], error);
    let mut transpose_done = None;
    if let Computation::Transpose(input) = &computation {
        let share = |b: &mut FunctionBuilder<'_>| {
            let result = [input.data, input.len, input.capacity, rows, columns, input.owner];
            arrays::write(words, b, layout.slot(output.get()), &result);
        };
        if view == Some(ProductView::BorrowedTranspose)
            || operation.shape.iter().any(|axis| matches!(axis, Axis::Fixed(0 | 1)))
        {
            // A vector has the same canonical cell order on either axis.
            // A proved product view handles the changed strides internally.
            // Ordinary result ownership retains the unchanged base and capacity.
            share(b);
            return Ok(());
        }
        let dynamic = operation.shape.iter().any(|axis| matches!(axis, Axis::Parameter { .. }));
        let right_view = right_loan.filter(|_| view == Some(ProductView::BorrowedRightTranspose));
        if paired.is_some() || dynamic || right_view.is_some() {
            let mut contiguous = if dynamic {
                let narrow_rows = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, rows, 1);
                let narrow_columns = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, columns, 1);
                b.ins().bor(narrow_rows, narrow_columns)
            } else {
                b.ins().iconst(types::I8, 0)
            };
            if let Some(borrowed) = paired.or(right_view) {
                contiguous = b.ins().bor(contiguous, borrowed);
            }
            let borrowed = b.create_block();
            let materialize = b.create_block();
            let done = b.create_block();
            b.ins().brif(contiguous, borrowed, &[], materialize, &[]);
            b.switch_to_block(borrowed);
            share(b);
            b.ins().jump(done, &[]);
            b.switch_to_block(materialize);
            transpose_done = Some(done);
        }
    }
    let count = cell_count(b, rows, columns, error);
    let element = layout.ty(output.get()).element()?;
    // Every cell is initialized by the shared kernel before any result word
    // is installed. The compact heap retains ownership on every error exit.
    let mut result = if let Some((requires_source_allocations, operand)) = reuse {
        let (source, compatible) = match &computation {
            Computation::Transpose(input) => (input, None),
            Computation::Binary(_, left, right) => {
                let (source, peer) = if operand == 0 { (left, right) } else { (right, left) };
                let Operand::Matrix(source) = source else {
                    return Err(backend("pointwise reuse lost its private matrix"));
                };
                let compatible = if let Operand::Matrix(peer) = peer {
                    // Both spans passed the overflow check. An exact source shape
                    // makes each store follow the read of that cell.
                    let same_rows = b.ins().icmp(IntCC::Equal, rows, source.rows);
                    let same_columns = b.ins().icmp(IntCC::Equal, columns, source.columns);
                    let same_shape = b.ins().band(same_rows, same_columns);
                    let disjoint = source.disjoint(b, peer);
                    Some(b.ins().band(same_shape, disjoint))
                } else {
                    // A scalar broadcasts to exactly the input matrix's shape.
                    None
                };
                (source, compatible)
            }
            _ => return Err(backend("matrix reuse lost its supported operation")),
        };
        let automatic = if let Some(loan) = right_loan {
            loan
        } else {
            let mode = b.ins().call(requires_source_allocations, &[arrays.heap]);
            let bounded = b.inst_results(mode)[0];
            b.ins().icmp_imm(IntCC::Equal, bounded, 0)
        };
        let eligible = compatible.map_or(automatic, |proof| b.ins().band(proof, automatic));
        let source = [source.data, source.len, source.capacity, source.rows, source.columns, source.owner];
        arrays.last_use_destination(b, &source, count, element, Some(eligible), error)?
    } else {
        arrays.allocate(b, count, element, false, error)?
    };
    let done = b.create_block();
    match computation {
        Computation::Product(left, right) => {
            if let Some(ProductView::SameSourceGram { diagonal_fill }) = view {
                numeric_product::gram::emit(
                    b, left.data, result[0], count, columns, left.columns, diagonal_fill, done,
                );
            } else if view == Some(ProductView::SameSourceRightGram) {
                numeric_product::gram::emit_row_gram(
                    b, left.data, right.data, result[0], [rows, columns, left.columns],
                    right_loan.expect("paired right-transpose admission"), done,
                );
            } else if let Some(function) = column_product.filter(|_| view.is_none()) {
                // The declared output is one column of full quartets. The
                // source owners and the private result stay live in this entry.
                b.ins().call(function, &[left.data, right.data, result[0], rows, left.columns]);
                b.ins().jump(done, &[]);
            } else {
                numeric_product::emit(
                    b, left.data, right.data, result[0], count, columns, left.columns,
                    true, true, view == Some(ProductView::TransposedLeftOperand), done,
                );
            }
        }
        Computation::Transpose(input) => {
            // An admitted product view already elides the normal transpose.
            // Keep its checked materialization path in its existing layout.
            if let Some(extents) = operation.fixed_transpose_tile().filter(|_| view.is_none()) {
                if reuse.is_some() {
                    let same = b.ins().icmp(IntCC::Equal, input.data, result[0]);
                    let in_place = b.create_block();
                    let copy = b.create_block();
                    b.ins().brif(same, in_place, &[], copy, &[]);
                    b.switch_to_block(in_place);
                    numeric_transpose::emit_square_in_place(b, input.data, extents[0], done);
                    b.switch_to_block(copy);
                }
                numeric_transpose::emit_fixed_pairs(b, input.data, result[0], extents, done);
            } else {
                let emit_transpose = if view.is_none() {
                    numeric_transpose::emit_rows
                } else {
                    numeric_transpose::emit
                };
                emit_transpose(b, input.data, result[0], count, columns, input.columns, done);
            }
        }
        Computation::Unary(op, input) => {
            numeric_pointwise::emit_unary(b, op, input.data, result[0], count, columns, done)
        }
        Computation::Sum(axis, input) => {
            let inner = if axis == 0 { input.rows } else { input.columns };
            numeric_sum::emit(b, input.data, result[0], count, inner, axis, done);
        }
        // With one scalar, broadcast_axis leaves the matrix shape unchanged.
        // Pairs may cross a row boundary, including on an exclusive in-place
        // result. Both lanes read their cells before either is overwritten.
        Computation::Binary(op, Operand::Matrix(matrix), Operand::Scalar(bits)) => {
            if let (NativeScalarOp::F64Div, Some(function)) = (op, scalar_division) {
                b.ins().call(function, &[matrix.data, bits, result[0], count]);
                b.ins().jump(done, &[]);
            } else {
                let zero = b.ins().iconst(types::I64, 0);
                numeric_binary::flat(
                    b, op, matrix.data, zero, zero, bits, result[0], count, false, true, None, done,
                );
            }
        }
        Computation::Binary(op, Operand::Scalar(bits), Operand::Matrix(matrix)) => {
            let zero = b.ins().iconst(types::I64, 0);
            numeric_binary::flat(
                b, op, zero, matrix.data, bits, zero, result[0], count, true, false, None, done,
            );
        }
        Computation::Binary(op, left, right) => {
            let [left_ptr, left_scalar, left_mode] = left.broadcast(b, rows, columns);
            let [right_ptr, right_scalar, right_mode] = right.broadcast(b, rows, columns);
            numeric_broadcast_rows::emit(
                b,
                op,
                left_ptr,
                right_ptr,
                left_scalar,
                right_scalar,
                result[0],
                count,
                columns,
                left_mode,
                right_mode,
                done,
            );
        }
    }
    b.switch_to_block(done);
    arrays.work(b, arrays::work_events::CELLS, |_| count);
    result[1] = count;
    result[3] = rows;
    result[4] = columns;
    arrays::write(words, b, layout.slot(output.get()), &result);
    if let Some(done) = transpose_done {
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }
    Ok(())
}

#[test]
fn checked_matrix_scans_only_initialized_words_and_reports_arithmetic_before_publication() {
    use crate::native_artifact::abi::STATUS_ARITHMETIC;
    use cranelift_codegen::ir::AbiParam;
    use cranelift_frontend::FunctionBuilderContext;
    use cranelift_jit::{JITBuilder, JITModule};
    use cranelift_module::{Linkage, Module, default_libcall_names};

    let mut module = JITModule::new(JITBuilder::new(default_libcall_names()).unwrap());
    let mut context = module.make_context();
    context.func.signature = module.make_signature();
    context.func.signature.params = vec![AbiParam::new(types::I64); 2];
    context.func.signature.returns.push(AbiParam::new(types::I64));
    let mut fb = FunctionBuilderContext::new();
    let mut b = FunctionBuilder::new(&mut context.func, &mut fb);
    let entry = b.create_block();
    b.append_block_params_for_function_params(entry);
    b.switch_to_block(entry);
    let [data, len] = <[Value; 2]>::try_from(b.block_params(entry)).unwrap();
    let error = b.create_block();
    let status = b.append_block_param(error, types::I64);
    let zero = b.ins().iconst(types::I64, 0);
    let one = b.ins().iconst(types::I64, 1);
    let view = View::from_lanes(&mut b, [data, len, len, one, len, zero], error);
    view.check_finite(&mut b, error);
    b.ins().return_(&[zero]);
    b.switch_to_block(error);
    b.ins().return_(&[status]);
    b.seal_all_blocks();
    b.finalize();
    let id = module
        .declare_function("checked_span", Linkage::Local, &context.func.signature)
        .unwrap();
    module.define_function(id, &mut context).unwrap();
    module.finalize_definitions().unwrap();
    // SAFETY: the module stays alive, and each slice covers exactly the
    // initialized span passed to this two-word native entry.
    let entry: unsafe extern "C" fn(*const u64, u64) -> u64 =
        unsafe { std::mem::transmute(module.get_finalized_function(id)) };
    let check = |xs: &[u64]| unsafe { entry(xs.as_ptr(), xs.len() as u64) };
    assert_eq!(check(&[]), 0);
    for bad in [f64::INFINITY.to_bits(), f64::NEG_INFINITY.to_bits(), 0x7ff0_0000_0000_0001] {
        let mut words = [(-0.0_f64).to_bits(), f64::MAX.to_bits(), bad];
        assert_eq!(check(&words[..2]), 0);
        assert_eq!(check(&words), STATUS_ARITHMETIC);
        words.swap(0, 2);
        assert_eq!(check(&words), STATUS_ARITHMETIC);
        assert_eq!(check(&words[1..]), 0);
    }
}
