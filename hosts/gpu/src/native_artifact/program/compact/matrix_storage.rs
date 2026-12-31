//! Source-derived placement for complete straight-line, dense F64 graphs.
//! A slot's capacity is the greatest checked byte count assigned to it.
//! Callers may share all input spans. Every physical write goes to a distinct
//! private scratch slot or the final, exclusively reserved result.
use super::super::layout::fixed_input_shape;
use super::{Axis, Kernel, Layout, LayoutKind, Operation, ProductView, Recipe};
use crate::native_artifact::program::prepare::numeric_product_epilogues::{
    MAX_INPUTS, MAX_NODES, Source,
};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeProgramArtifactPlan,
    NativeScalarAggregateAction as Aggregate, NativeScalarOp,
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact::program::compact) enum Op {
    Product,
    Broadcast(NativeScalarOp),
}

impl Op {
    fn output_shape(self, left: [u64; 2], right: [u64; 2]) -> Option<[u64; 2]> {
        match self {
            Self::Product => (left[1] == right[0]).then_some([left[0], right[1]]),
            Self::Broadcast(_) => Some([
                broadcast(left[0], right[0])?,
                broadcast(left[1], right[1])?,
            ]),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Product => "product",
            Self::Broadcast(_) => "broadcast",
        }
    }
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct Port {
    pub value: u32,
    pub packet_offset: usize,
    pub matrix: bool,
    pub fixed_shape: Option<[u64; 2]>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program::compact) enum Placement {
    Scratch(usize),
    Cell,
    Result,
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct TransposeCheck {
    pub site: usize,
    pub input: u32,
    pub operation: Operation,
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct Step {
    pub site: usize,
    pub output: u32,
    /// Physical backing values, including the base of a transpose view.
    pub operands: [u32; 2],
    pub transposed_left: bool,
    /// Validate views at their original source positions before this operation.
    pub transpose_checks: Vec<TransposeCheck>,
    pub operation: Operation,
    pub op: Op,
    pub placement: Placement,
    /// Ordinal of the last consuming operation. The final result escapes at steps.len().
    pub last_use: usize,
    pub fixed_shape: Option<[u64; 2]>,
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct ProductEpilogue {
    /// Last pointwise step whose value is an actual matrix.
    pub last: usize,
    pub ops: Vec<(NativeScalarOp, [Source; 2])>,
}

/// Two source-ordered matrix-vector products consumed by one pointwise result.
#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct CombinedVector {
    pub matrices: [u32; 2],
    pub vector: u32,
    pub ops: Vec<(NativeScalarOp, [Source; 2])>,
}

impl CombinedVector {
    fn derive(steps: &[Step], ports: &[Port]) -> Option<Self> {
        if !(3..=MAX_NODES).contains(&steps.len())
            || ports.len() > MAX_INPUTS
            || steps[..steps.len() - 1]
                .iter()
                .enumerate()
                .any(|(index, step)| step.last_use <= index)
        {
            return None;
        }
        let matrix_port = |value| ports.iter().any(|p| p.value == value && p.matrix);
        let mut nodes: BTreeMap<_, _> = ports.iter().enumerate()
            .filter(|(_, p)| !p.matrix)
            .map(|(at, p)| (p.value, Source::External(at)))
            .collect();
        let mut products = Vec::with_capacity(2);
        let mut ops = Vec::new();
        for step in steps {
            let [left, right] = step.operands;
            let output = match step.op {
                Op::Product if !step.transposed_left && step.transpose_checks.is_empty()
                    && matrix_port(left) && matrix_port(right) && products.len() < 2
                    && step.fixed_shape.is_none_or(|[_, columns]| columns == 1) => {
                    let slot = products.len();
                    products.push([left, right]);
                    Source::Node(slot)
                }
                Op::Broadcast(primitive) if matches!(
                    primitive, NativeScalarOp::F64Add | NativeScalarOp::F64Sub
                        | NativeScalarOp::F64Mul | NativeScalarOp::F64Div
                ) => {
                    let slot = ops.len() + 2;
                    ops.push((primitive, [*nodes.get(&left)?, *nodes.get(&right)?]));
                    Source::Node(slot)
                }
                _ => return None,
            };
            nodes.insert(step.output, output);
        }
        let [[left, vector], [right, shared]] = products.try_into().ok()?;
        (vector == shared && matches!(steps.last()?.op, Op::Broadcast(_)))
            .then_some(Self { matrices: [left, right], vector, ops })
    }
}

#[derive(Clone, Debug)]
pub(in crate::native_artifact::program::compact) struct Plan {
    pub inputs: Vec<Port>,
    pub steps: Vec<Step>,
    /// Ordered cell operations keyed by the product that computes them.
    pub epilogues: BTreeMap<usize, ProductEpilogue>,
    pub combined_vector: Option<CombinedVector>,
    /// Canonical source value and the (possibly aliased) published result.
    pub result: u32,
    pub output_value: u32,
    pub scratch_slots: usize,
    pub fixed_scratch_bytes: Option<usize>,
    /// Checked graphs can enter a private schedule only with a proof that
    /// every source finite check succeeds, including unpublished stages.
    pub finite_limit: Option<i64>,
}

#[derive(Clone, Copy)]
enum SourceOp {
    Copy(u32),
    Finite(u32),
    Transpose { input: u32, operation: Operation },
    Matrix {
        op: Op,
        operation: Operation,
        operands: [u32; 2],
        transposed_left: bool,
    },
}

struct SourceStep {
    site: usize,
    output: u32,
    op: SourceOp,
}

struct Graph {
    inputs: Vec<Port>,
    steps: Vec<SourceStep>,
}

impl Graph {
    fn derive(
        plan: &NativeProgramArtifactPlan,
        layout: &Layout,
        recipes: &[Recipe],
        inputs: &[u32],
        outputs: &[u32],
        views: &BTreeMap<usize, ProductView>,
    ) -> Option<Self> {
        if !plan.iterations().is_empty() || !plan.collections().is_empty() {
            return None;
        }
        let is_f64 = |kind: &LayoutKind| {
            matches!(
                kind,
                LayoutKind::Scalar {
                    bytes: 8,
                    float: true,
                    ..
                }
            )
        };
        let mut defined = BTreeSet::new();
        let mut ports = Vec::new();
        let mut offset = 0usize;
        for &value in inputs {
            let ty = layout.ty(value);
            let matrix = match &ty.kind {
                LayoutKind::Array { element } if is_f64(&element.kind) => true,
                kind if is_f64(kind) => false,
                _ => return None,
            };
            if !defined.insert(value) {
                return None;
            }
            ports.push(Port {
                value,
                packet_offset: offset,
                matrix,
                fixed_shape: matrix.then(|| fixed_input_shape(plan, value)).flatten(),
            });
            offset = offset.checked_add(ty.words)?;
        }
        let mut site = plan.entry() as usize;
        let mut visited = BTreeSet::new();
        let mut steps = Vec::new();
        while visited.insert(site) {
            let block = plan.blocks().get(site)?;
            let action = match recipes.get(site)? {
                Recipe::FiniteMatrix { source, output } if defined.contains(&source.get()) => {
                    Some((SourceOp::Finite(source.get()), output.get()))
                }
                Recipe::Aggregate(Aggregate::Copy { source, output })
                    if defined.contains(&source.get()) =>
                {
                    Some((SourceOp::Copy(source.get()), output.get()))
                }
                Recipe::Numeric {
                    operation,
                    operands,
                    output,
                } => {
                    if !operands.iter().all(|v| defined.contains(&v.get())) {
                        return None;
                    }
                    let view = views.get(&site).copied();
                    let op = match (operation.kernel, operands.as_ref(), view) {
                        (Kernel::Transpose, [input], Some(ProductView::BorrowedTranspose)) => {
                            SourceOp::Transpose { input: input.get(), operation: *operation }
                        }
                        (Kernel::Product, [left, right], None | Some(ProductView::TransposedLeftOperand)) => {
                            SourceOp::Matrix {
                                op: Op::Product,
                                operation: *operation,
                                operands: [left.get(), right.get()],
                                transposed_left: view.is_some(),
                            }
                        }
                        (Kernel::Elementwise(op), [left, right], None) => SourceOp::Matrix {
                            op: Op::Broadcast(op),
                            operation: *operation,
                            operands: [left.get(), right.get()],
                            transposed_left: false,
                        },
                        _ => return None,
                    };
                    Some((op, output.get()))
                }
                Recipe::None if matches!(block.action(), Action::Scalar(Scalar::None)) => None,
                _ => return None,
            };
            if let Some((op, output)) = action {
                if !defined.insert(output) {
                    return None;
                }
                steps.push(SourceStep { site, output, op });
            }
            match block.terminator() {
                Term::Scalar(Branch::Jump(next)) => site = next as usize,
                Term::Scalar(Branch::Complete) if outputs.iter().all(|v| defined.contains(v)) => {
                    return Some(Self {
                        inputs: ports,
                        steps,
                    });
                }
                _ => return None,
            }
        }
        None
    }
}

/// Keep the preexisting bounded-allocator certificate available to its adapter.
/// Both interfaces use the same reachability, recipe and SSA checks.
pub(super) fn workspace_graph(
    plan: &NativeProgramArtifactPlan,
    layout: &Layout,
    actions: &[Recipe],
    inputs: &[u32],
    outputs: &[u32],
) -> Option<Value> {
    let graph = Graph::derive(plan, layout, actions, inputs, outputs, &BTreeMap::new())?;
    let ports: Vec<_> = graph
        .inputs
        .iter()
        .map(|p| json!({"value":p.value, "matrix":p.matrix}))
        .collect();
    let steps: Vec<_> = graph
        .steps
        .iter()
        .map(|step| {
            let (name, operands) = match &step.op {
                SourceOp::Copy(id) => ("copy", vec![*id]),
                SourceOp::Finite(id) => ("require_finite", vec![*id]),
                SourceOp::Transpose { input, .. } => ("transpose_view", vec![*input]),
                SourceOp::Matrix { op, operands, .. } => (op.name(), operands.to_vec()),
            };
            json!({"site": step.site, "op":name, "operands":operands, "output":step.output})
        })
        .collect();
    Some(json!({"inputs":ports, "steps":steps, "outputs":outputs}))
}

fn broadcast(a: u64, b: u64) -> Option<u64> {
    if a == 1 {
        Some(b)
    } else if b == 1 || a == b {
        Some(a)
    } else {
        None
    }
}

fn bytes([rows, columns]: [u64; 2]) -> Option<usize> {
    let size = rows.checked_mul(columns)?.checked_mul(8)?;
    (size <= isize::MAX as u64).then_some(size as usize)
}

/// Close one product and the binary cell operators that feed its materialized result.
/// Each removed definition has exactly one use, so neither an ordered product
/// nor any other materialized producer is recomputed.
fn single_product_epilogue(
    steps: &[Step],
    ports: &[Port],
) -> Option<Vec<(NativeScalarOp, [Source; 2])>> {
    if steps.len() < 2
        || steps.len() > MAX_NODES
        || ports.len() > MAX_INPUTS
        || !matches!(steps[0].op, Op::Product)
    {
        return None;
    }
    let mut bindings: BTreeMap<_, _> = ports
        .iter()
        .enumerate()
        .map(|(at, p)| (p.value, Source::External(at)))
        .collect();
    let mut known_shapes: BTreeMap<_, _> = ports
        .iter()
        .filter(|p| p.matrix)
        .map(|p| (p.value, p.fixed_shape))
        .collect();
    let mut uses = vec![0; steps.len()];
    let mut ops = Vec::new();
    for (at, s) in steps.iter().enumerate() {
        if at != 0 {
            let operands = [
                *bindings.get(&s.operands[0])?,
                *bindings.get(&s.operands[1])?,
            ];
            let Op::Broadcast(op) = s.op else {
                return None;
            };
            if !matches!(
                op,
                NativeScalarOp::F64Add
                    | NativeScalarOp::F64Sub
                    | NativeScalarOp::F64Mul
                    | NativeScalarOp::F64Div
            ) {
                return None;
            }
            let [left, right] = s.operands.map(|v| known_shapes.get(&v));
            match (left, right) {
                (Some(Some(a)), Some(Some(b))) if a != b => return None,
                (None, None) => return None,
                _ => {}
            }
            for source in operands {
                if let Source::Node(n) = source {
                    uses[n] += 1;
                }
            }
            ops.push((op, operands));
        }
        bindings.insert(s.output, Source::Node(at));
        known_shapes.insert(s.output, s.fixed_shape);
    }
    uses[..steps.len() - 1]
        .iter()
        .all(|&count| count == 1)
        .then_some(ops)
}

/// Each segment starts with a product. Its result may feed as many later
/// products as needed. Cell-only values must be consumed inside the segment.
fn product_epilogues(steps: &[Step], ports: &[Port]) -> BTreeMap<usize, ProductEpilogue> {
    let mut epilogues = BTreeMap::new();
    let mut first = 0;
    while first < steps.len() {
        if !matches!(steps[first].op, Op::Product) {
            return BTreeMap::new();
        }
        let end = steps[first + 1..]
            .iter()
            .position(|s| matches!(s.op, Op::Product))
            .map_or(steps.len(), |next| first + 1 + next);
        if end > first + 1 {
            let segment = &steps[first..end];
            if segment[..segment.len() - 1]
                .iter()
                .any(|s| s.last_use >= end)
            {
                return BTreeMap::new();
            }
            let Some(ops) = single_product_epilogue(segment, ports) else {
                return BTreeMap::new();
            };
            epilogues.insert(first, ProductEpilogue { last: end - 1, ops });
        }
        first = end;
    }
    epilogues
}

impl Plan {
    /// Size an optional result reservation using the same shape rules as the
    /// storage proof. Host declarations never replace the packet's checks.
    pub(super) fn result_reservation_bytes(
        &self,
        hint: impl Fn(u32) -> Option<[u64; 2]>,
    ) -> Option<usize> {
        let mut shapes = BTreeMap::new();
        for port in &self.inputs {
            let shape = if port.matrix {
                let declared = hint(port.value);
                if port.fixed_shape.zip(declared).is_some_and(|(a, b)| a != b) {
                    return None;
                }
                port.fixed_shape.or(declared)?
            } else {
                [1, 1]
            };
            bytes(shape)?;
            shapes.insert(port.value, shape);
        }
        for step in &self.steps {
            for view in &step.transpose_checks {
                let &[rows, columns] = shapes.get(&view.input)?;
                if !view.operation.admits_shape([columns, rows]) {
                    return None;
                }
            }
            let [l, r] = step.operands;
            let mut left = *shapes.get(&l)?;
            if step.transposed_left {
                left.swap(0, 1);
            }
            let shape = step.op.output_shape(left, *shapes.get(&r)?)?;
            if !step.operation.admits_shape(shape) {
                return None;
            }
            bytes(shape)?;
            shapes.insert(step.output, shape);
        }
        bytes(*shapes.get(&self.result)?)
    }

    pub(in crate::native_artifact::program::compact) fn derive(
        plan: &NativeProgramArtifactPlan,
        layout: &Layout,
        actions: &[Recipe],
        inputs: &[u32],
        outputs: &[u32],
        views: &BTreeMap<usize, ProductView>,
    ) -> Option<Self> {
        let [output_value] = outputs else { return None };
        let graph = Graph::derive(plan, layout, actions, inputs, outputs, views)?;
        let mut aliases: BTreeMap<_, _> = inputs.iter().map(|&id| (id, id)).collect();
        let mut geometry: BTreeMap<_, _> = graph
            .inputs
            .iter()
            .map(|p| {
                (
                    p.value,
                    (
                        p.matrix,
                        if p.matrix {
                            p.fixed_shape
                        } else {
                            Some([1, 1])
                        },
                    ),
                )
            })
            .collect();
        let mut producers = BTreeMap::<u32, usize>::new();
        let mut steps = Vec::<Step>::new();
        let mut transpose_bases = BTreeMap::new();
        let mut transpose_checks = Vec::new();
        let mut checked = false;
        for source in graph.steps {
            let (op, operation, inputs, transposed_left) = match source.op {
                SourceOp::Matrix {
                    op,
                    operation,
                    operands,
                    transposed_left,
                } => (op, operation, operands, transposed_left),
                SourceOp::Finite(input) => {
                    let base = *aliases.get(&input)?;
                    // Input checks and virtual views must preserve their own
                    // order and lifetime. Only certify actual product steps.
                    if !producers.contains_key(&base) {
                        return None;
                    }
                    checked = true;
                    aliases.insert(source.output, base);
                    continue;
                }
                SourceOp::Copy(input) => {
                    aliases.insert(source.output, *aliases.get(&input)?);
                    continue;
                }
                SourceOp::Transpose { input, operation } => {
                    let base = *aliases.get(&input)?;
                    if !geometry.get(&base)?.0 {
                        return None;
                    }
                    aliases.insert(source.output, source.output);
                    transpose_bases.insert(source.output, base);
                    transpose_checks.push(TransposeCheck { site: source.site, input: base, operation });
                    continue;
                }
            };
            let mut operands = [*aliases.get(&inputs[0])?, *aliases.get(&inputs[1])?];
            if transposed_left {
                operands[0] = transpose_bases.remove(&operands[0])?;
            }
            // Only a proved product can read a virtual value. Lifetimes are
            // extended on the backing storage through the consuming product.
            let (lm, mut left) = *geometry.get(&operands[0])?;
            if transposed_left {
                left = left.map(|[rows, columns]| [columns, rows]);
            }
            let (rm, right) = *geometry.get(&operands[1])?;
            if matches!(op, Op::Product) && !(lm && rm) {
                return None;
            }
            let inferred = match (left, right) {
                (Some(a), Some(b)) => Some(op.output_shape(a, b)?),
                _ => None,
            };
            let declared = match operation.shape {
                [Axis::Fixed(rows), Axis::Fixed(columns)] => Some([rows, columns]),
                _ => None,
            };
            if inferred.zip(declared).is_some_and(|(a, b)| a != b) {
                return None;
            }
            let fixed_shape = declared.or(inferred);
            if let Some(shape) = fixed_shape {
                bytes(shape)?;
            }
            let index = steps.len();
            for operand in operands {
                if let Some(&producer) = producers.get(&operand) {
                    steps[producer].last_use = index;
                }
            }
            aliases.insert(source.output, source.output);
            geometry.insert(source.output, (true, fixed_shape));
            producers.insert(source.output, index);
            steps.push(Step {
                site: source.site,
                output: source.output,
                operands,
                transposed_left,
                transpose_checks: std::mem::take(&mut transpose_checks),
                operation,
                op,
                placement: Placement::Result,
                last_use: index,
                fixed_shape,
            });
        }
        let result = *aliases.get(output_value)?;
        // The only escaping numerical value must be the terminal full overwrite.
        // Return-aliases are permitted; all other uses were enumerated above.
        if steps.last()?.output != result || !transpose_bases.is_empty() {
            return None;
        }
        let epilogues = product_epilogues(&steps, &graph.inputs);
        let combined_vector = epilogues
            .is_empty()
            .then(|| CombinedVector::derive(&steps, &graph.inputs))
            .flatten();
        if combined_vector.is_some() {
            let last = steps.len() - 1;
            for step in &mut steps[..last] {
                step.placement = Placement::Cell;
            }
        } else {
            for (&first, epilogue) in &epilogues {
                for step in &mut steps[first..epilogue.last] {
                    step.placement = Placement::Cell;
                }
            }
        }
        let mut slots = Vec::<(usize, Option<usize>)>::new();
        let count = steps.len();
        for (birth, step) in steps.iter_mut().enumerate() {
            if step.output == result {
                step.last_use = count;
                continue;
            }
            if step.placement == Placement::Cell {
                continue;
            }
            // An input remains live until its consuming kernel has completed.
            // Only previously retired allocations can share this destination.
            let first = epilogues
                .range(..=birth)
                .next_back()
                .filter(|(_, epilogue)| epilogue.last == birth)
                .map_or(birth, |(&first, _)| first);
            let slot = slots
                .iter()
                .position(|&(death, _)| death < first)
                .unwrap_or(slots.len());
            let size = step.fixed_shape.and_then(bytes);
            if slot == slots.len() {
                slots.push((step.last_use, size));
            } else {
                let maximum = slots[slot].1.zip(size).map(|(old, new)| old.max(new));
                slots[slot] = (step.last_use, maximum);
            }
            step.placement = Placement::Scratch(slot);
        }
        let fixed_scratch_bytes = if slots.iter().all(|s| s.1.is_some()) {
            let sum = slots
                .iter()
                .try_fold(0usize, |sum, s| sum.checked_add(s.1?))?;
            if sum > isize::MAX as usize {
                return None;
            }
            Some(sum)
        } else {
            None
        };
        let finite_limit = if checked {
            use crate::native_artifact::program::prepare::numeric_maps::checks;
            // Bound each operand by an exactly representable power of two.
            // A dot contains fewer than 2^64 products. Sequential addition
            // cannot cross this bound: beyond 2^53 equal maximal terms
            // rounding to nearest stops increasing the partial sum.
            Some(checks::limit(|input| {
                let mut powers = BTreeMap::new();
                for step in &steps {
                    let [a, b] = step.operands.map(|v| powers.get(&v).copied().unwrap_or(input));
                    let power = match step.op {
                        Op::Product => (a + b + 64 <= 1023).then_some(a + b + 64)?,
                        Op::Broadcast(NativeScalarOp::F64Div) => {
                            // A scalar divisor can be bounded away from zero
                            // once at entry. Never assume this of a matrix.
                            graph.inputs.iter().find(|p| !p.matrix && p.value == step.operands[1])?;
                            (a < 1023).then_some(a + 1)?
                        }
                        Op::Broadcast(op) => checks::binary(op, a, b)?,
                    };
                    powers.insert(step.output, power);
                }
                Some(())
            })?)
        } else {
            None
        };
        Some(Self {
            finite_limit,
            inputs: graph.inputs,
            epilogues,
            combined_vector,
            steps,
            result,
            output_value: *output_value,
            scratch_slots: slots.len(),
            fixed_scratch_bytes,
        })
    }

    /// A nonescaping producer feeds only the transposed consumer's ordered
    /// reduction. The column route may forward each completed producer dot.
    pub(in crate::native_artifact::program::compact) fn streams_column_product(&self) -> bool {
        self.epilogues.is_empty()
            && matches!(self.steps.as_slice(), [producer, consumer]
                if matches!((producer.op, consumer.op), (Op::Product, Op::Product))
                && !producer.transposed_left
                && consumer.transposed_left
                && consumer.operands[1] == producer.output
                && consumer.operands[0] != producer.output
                && producer.placement == Placement::Scratch(0)
                && consumer.placement == Placement::Result)
    }

    pub(in crate::native_artifact::program::compact) fn summary(&self) -> Value {
        let inputs: Vec<_> = self.inputs.iter().map(|p| json!({
            "value":p.value, "packet_offset":p.packet_offset, "matrix":p.matrix, "fixed_shape":p.fixed_shape,
            "placement":"borrowed input"
        })).collect();
        let steps: Vec<_> = self.steps.iter().enumerate().map(|(birth,s)| {
            let storage = match s.placement {
                Placement::Scratch(slot) => json!({"scratch_slot":slot}),
                Placement::Cell => json!("scalar or independent SIMD lanes"),
                Placement::Result => json!("result"),
            };
            let primitive = match s.op {
                Op::Broadcast(op) => Some(format!("{op:?}")),
                Op::Product => None,
            };
            let schema = s.operation.shape.map(|axis| match axis {
                Axis::Fixed(extent) => json!({"fixed":extent}),
                Axis::Parameter {ordinal,minimum,maximum} => json!({"parameter":ordinal,"minimum":minimum,"maximum":maximum}),
            });
            let mut step = json!({"site":s.site,"op":s.op.name(),"primitive":primitive,"output_schema":schema,"operands":s.operands,"output":s.output,"fixed_shape":s.fixed_shape,
                "birth":birth,"last_use":s.last_use,"storage":storage,"fully_overwritten":true});
            if s.transposed_left {
                step["transposed_left"] = json!(true);
            }
            if !s.transpose_checks.is_empty() {
                step["transpose_checks"] = json!(s.transpose_checks.iter()
                    .map(|view| json!({"site":view.site,"input":view.input}))
                    .collect::<Vec<_>>());
            }
            step
        }).collect();
        json!({"alignment":8,"inputs":inputs,"steps":steps,"scratch_slots":self.scratch_slots,
            "finite_input_exponent":self.finite_limit,
            "fixed_scratch_bytes":self.fixed_scratch_bytes, "capacity_rule":"max checked bytes per slot, sum across slots",
            "result":self.result,"output_value":self.output_value})
    }
}
