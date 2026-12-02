//! Dense F64 operations over the compact path's borrowed and private array views.
use super::{
    arrays::{self, Arrays},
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
            numeric_broadcast_rows, numeric_pointwise, numeric_product, numeric_sum, numeric_transpose,
        },
        prepare::{PreparedNativeProgram, numeric_product_epilogues::{Source as ProductSource, Step as ProductStep}},
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use mech_core::{DimensionExpr, SchemaBody};
use mech_engine::native_artifact::{
    NativeMatchValue as Source, NativeProgramLibraryTemplate, NativeScalarOp,
};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ProductView {
    BorrowedTranspose,
    TransposedLeftOperand,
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
) -> (BTreeMap<usize, ProductView>, Vec<serde_json::Value>) {
    let mut views = BTreeMap::new();
    let mut decisions = Vec::new();
    for entry in 0..actions.len() {
        let Some(proof) = prepared.metadata().numeric_binary.transpose_epilogue(entry) else {
            continue;
        };
        let Some(ordinal) = proof.product_index() else {
            continue;
        };
        let view = &proof.nodes[0];
        let product = &proof.nodes[ordinal];
        if !proof.elided_values.contains(&view.output.get())
            || product.inputs[0] != ProductSource::Node(0)
            || product.inputs[1] == ProductSource::Node(0)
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
            decisions.push(serde_json::json!({"producer":producer,"consumer":consumer,"selected":true}));
            views.insert(producer, ProductView::BorrowedTranspose);
            views.insert(consumer, ProductView::TransposedLeftOperand);
        }
    }
    (views, decisions)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kernel {
    Product,
    Transpose,
    Unary(NativeScalarOp),
    Sum(usize),
    Elementwise(NativeScalarOp),
}

/// Cumulative storage schedule for the straight-line F64 graph. Every numeric
/// step admitted here reaches exactly one exact-size materialization in `emit`.
/// Copies alias existing owners. Unknown control flow or storage disables the
/// certificate while leaving the ordinary compact Object available.
pub(super) fn workspace_allocation_graph(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    layout: &Layout,
    actions: &[Recipe],
    inputs: &[u32],
    outputs: &[u32],
) -> Option<serde_json::Value> {
    use mech_engine::native_artifact::{
        NativeIterationAction as Action, NativeIterationTerminator as Term,
        NativeMatchAction as Scalar, NativeMatchTerminator as Branch,
        NativeScalarAggregateAction as Aggregate,
    };
    use serde_json::json;
    use std::collections::BTreeSet;

    if !plan.iterations().is_empty() || !plan.collections().is_empty() {
        return None;
    }
    let is_f64 = |kind: &LayoutKind| matches!(kind, LayoutKind::Scalar { bytes: 8, float: true, .. });
    let mut ports = Vec::new();
    let mut defined = BTreeSet::new();
    for &id in inputs {
        let matrix = match &layout.ty(id).kind {
            LayoutKind::Array { element } if is_f64(&element.kind) => true,
            kind if is_f64(kind) => false,
            _ => return None,
        };
        ports.push(json!({"value": id, "matrix": matrix}));
        defined.insert(id);
    }

    let mut site = plan.entry() as usize;
    let mut steps = Vec::new();
    let mut visited = BTreeSet::new();
    while visited.insert(site) {
        let block = plan.blocks().get(site)?;
        let step = match actions.get(site)? {
            Recipe::Aggregate(Aggregate::Copy { source, output }) => {
                Some(("copy", vec![source.get()], output.get()))
            }
            Recipe::Numeric { operation, operands, output } => {
                let op = match operation.kernel {
                    Kernel::Product => "product",
                    Kernel::Elementwise(_) => "broadcast",
                    _ => return None,
                };
                if operands.len() != 2 { return None; }
                Some((op, operands.iter().map(|v| v.get()).collect(), output.get()))
            }
            Recipe::None if matches!(block.action(), Action::Scalar(Scalar::None)) => {
                None
            }
            _ => return None,
        };
        if let Some((op, operands, result)) = step {
            if !operands.iter().all(|id| defined.contains(id)) || !defined.insert(result) {
                return None;
            }
            steps.push(json!({"site": site, "op": op, "operands": operands, "output": result}));
        }
        match block.terminator() {
            Term::Scalar(Branch::Jump(next)) => site = next as usize,
            Term::Scalar(Branch::Complete) if outputs.iter().all(|id| defined.contains(id)) => {
                return Some(json!({"inputs": ports, "steps": steps, "outputs": outputs}));
            }
            _ => return None,
        }
    }
    None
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
        if matches!(self.shape, [Axis::Parameter { ordinal: a, .. }, Axis::Parameter { ordinal: c, .. }] if a == c)
        {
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
        let [data, len, capacity, rows, columns, owner] = arrays::read(words, b, layout, source)
            .try_into()
            .map_err(|_| backend("compact F64 operation requires a typed array view"))?;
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
        Ok(Self {
            data,
            len,
            capacity,
            rows,
            columns,
            owner,
        })
    }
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
        if operation.shape.iter().any(|axis| matches!(axis, Axis::Parameter { .. })) {
            let narrow_rows = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, rows, 1);
            let narrow_columns = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, columns, 1);
            let contiguous = b.ins().bor(narrow_rows, narrow_columns);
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
    let mut result = arrays.allocate(b, count, element, false, error)?;
    let done = b.create_block();
    match computation {
        Computation::Product(left, right) => numeric_product::emit(
            b,
            left.data,
            right.data,
            result[0],
            count,
            columns,
            left.columns,
            true,
            true,
            view == Some(ProductView::TransposedLeftOperand),
            done,
        ),
        Computation::Transpose(input) => numeric_transpose::emit(
            b,
            input.data,
            result[0],
            count,
            columns,
            input.columns,
            done,
        ),
        Computation::Unary(op, input) => {
            numeric_pointwise::emit_unary(b, op, input.data, result[0], count, columns, done)
        }
        Computation::Sum(axis, input) => {
            let inner = if axis == 0 { input.rows } else { input.columns };
            numeric_sum::emit(b, input.data, result[0], count, inner, axis, done);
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
