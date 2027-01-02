//! Source-closed product epilogues and pointwise producers of ordered sums.
//! Private facts only; no pointers,
//! current shape, owners, fees, serialized authority or execution permission.
use super::numeric_binary::{Kind, Layout};
use super::numeric_product_shape::OutputShape;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Terminator,
    NativeMatchAction as Scalar, NativeMatchTerminator as Term, NativeMatchValue as Value,
    NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts, NativeProgramReadRole as Read,
    NativeScalarKind, NativeScalarOp,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact) const MAX_INPUTS: usize = 8;
pub(in crate::native_artifact) const PRODUCT_TILE_ROWS: u64 = 4;
pub(in crate::native_artifact) const MAX_NODES: usize = 16;
const MAX_STEPS: usize = 64;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum Source {
    External(usize),
    Node(usize),
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Node {
    pub site: u32,
    pub inputs: [Source; 2],
    pub output: Value,
    pub kind: Kind,
    pub output_shape: OutputShape,
}
impl Node {
    pub fn operands(&self) -> &[Source] {
        &self.inputs[..if matches!(
            self.kind,
            Kind::Sum { .. } | Kind::Transpose { .. } | Kind::Unary(_)
        ) {
            1
        } else {
            2
        }]
    }
}
#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum Step {
    Operator {
        site: u32,
        node: usize,
    },
    /// A fallible source operation. The checked result refers to the same
    /// private cells, but is defined only on the success edge.
    Finite {
        site: u32,
        input: Value,
        output: Value,
        producer: usize,
    },
    Alias {
        site: u32,
        source: Source,
        output: Value,
        shape: OutputShape,
    },
    ScalarFinite {
        site: u32,
        input: Value,
        output: Value,
    },
    ScalarOperand {
        site: u32,
        op: NativeScalarOp,
        inputs: [Value; 2],
        output: Value,
    },
    Empty {
        site: u32,
    },
}
impl Step {
    pub(super) fn finite_output(
        facts: &Facts<'_>,
        node: &Node,
        site: u32,
    ) -> Option<Value> {
        if !matches!(facts.definition_sites(node.output.get()).ok()?, [def] if def.site() == Some(node.site))
            || facts.read_roles(node.output).ok()? != [Read::Action(site)]
        {
            return None;
        }
        super::numeric_checked::finite_result(facts, node.output, site, |v| v == node.output)
    }

    pub fn site(&self) -> u32 {
        match *self {
            Self::Operator { site, .. }
            | Self::Finite { site, .. }
            | Self::Alias { site, .. }
            | Self::ScalarFinite { site, .. }
            | Self::ScalarOperand { site, .. }
            | Self::Empty { site } => site,
        }
    }
}
/// Descriptive source proof; current positive product geometry and the complete
/// checked loan remain required before any physical input scan can be omitted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) enum InputValidation {
    Scan,
    Consumed,
    ConsumedWithFinalNanGuard,
}

/// A pointwise consumer of a reduced value with one immutable external operand.
#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct ReducedOperand {
    // Restored execution needs the input index. The emitter also uses the
    // source opcode and operand order when it generates the scalar expression.
    #[cfg(feature = "canonical-native-program")]
    pub operation: NativeScalarOp,
    pub external: usize,
    #[cfg(feature = "canonical-native-program")]
    pub reduced_on_left: bool,
}
impl ReducedOperand {
    fn from_node(node: &Node, producer: usize) -> Option<Self> {
        let Kind::Elementwise(_operation) = node.kind else {
            return None;
        };
        let (external, _reduced_on_left) = match node.inputs {
            [Source::Node(at), Source::External(external)] if at == producer => (external, true),
            [Source::External(external), Source::Node(at)] if at == producer => (external, false),
            _ => return None,
        };
        Some(Self {
            #[cfg(feature = "canonical-native-program")]
            operation: _operation,
            external,
            #[cfg(feature = "canonical-native-program")]
            reduced_on_left: _reduced_on_left,
        })
    }
}

/// A sole-use ordered axis reduction, an optional scalar operation, then a
/// binary broadcast with a retained matrix. Current extents are proved at entry.
#[derive(Clone, Copy, Debug)]
pub(in crate::native_artifact) struct ReductionBroadcast {
    pub axis: usize,
    pub input: usize,
    #[cfg(feature = "canonical-native-program")]
    pub normalize: Option<ReducedOperand>,
    pub broadcast: ReducedOperand,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Candidate {
    pub entry: u32,
    pub end: u32,
    pub resume: u32,
    pub parent: Option<u32>,
    pub external: Vec<Value>,
    pub scalars: Vec<(usize, Value)>,
    pub nodes: Vec<Node>,
    pub steps: Vec<Step>,
    pub output: Value,
    pub output_shape: OutputShape,
    pub elided_values: Vec<u32>,
    /// Source-only proof: every external contributes through NaN-propagating
    /// arithmetic to a checked product or epilogue result. Runtime additionally
    /// requires positive product axes before omitting any input traversal.
    pub input_validation: InputValidation,
}
impl Candidate {
    /// Whole-range substitutions must preserve these visits or prove
    /// every check succeeds before they commit any writes.
    #[cfg(feature = "canonical-native-program")]
    pub fn has_checks(&self) -> bool {
        self.steps.iter().any(|step| matches!(step,
            Step::Finite { .. } | Step::ScalarFinite { .. }))
    }


    pub fn finite(&self, node: usize) -> Option<(u32, Value, Value)> {
        self.steps.iter().find_map(|step| match *step {
            Step::Finite { site, input, output, producer } if node == producer => {
                Some((site, input, output))
            }
            _ => None,
        })
    }

    /// Complete source expression X' ** (Y ** Z), with only the final result
    /// escaping. Roots are immutable matrices admitted at the common entry.
    pub fn chain_roots(&self) -> Option<[usize; 3]> {
        let [view, first, last] = self.nodes.as_slice() else {
            return None;
        };
        if !matches!(view.kind, Kind::Transpose { .. })
            || first.kind != Kind::Product
            || last.kind != Kind::Product
            || last.inputs != [Source::Node(0), Source::Node(1)]
            || !self.scalars.is_empty()
        {
            return None;
        }
        let Source::External(view) = view.inputs[0] else {
            return None;
        };
        let [Source::External(left), Source::External(right)] = first.inputs else {
            return None;
        };
        Some([view, left, right])
    }
    /// Physical roots of two independent, nonescaping producers, in the
    /// order in which the final product consumes them. Source definition
    /// order may differ. Both products use only immutable matrix inputs.
    pub fn product_tree_roots(&self) -> Option<[[usize; 2]; 2]> {
        let [first, second, last] = self.nodes.as_slice() else {
            return None;
        };
        if [first, second, last]
            .iter()
            .any(|n| n.kind != Kind::Product)
            || !self.scalars.is_empty()
        {
            return None;
        }
        let [left, right] = match last.inputs {
            [Source::Node(0), Source::Node(1)] => [first, second],
            [Source::Node(1), Source::Node(0)] => [second, first],
            _ => return None,
        };
        let external = |node: &Node| match node.inputs {
            [Source::External(a), Source::External(b)] => Some([a, b]),
            _ => None,
        };
        Some([external(left)?, external(right)?])
    }
    pub fn reduction_broadcast(&self) -> Option<ReductionBroadcast> {
        let first = self.nodes.first()?;
        let Kind::Sum { axis, .. } = first.kind else {
            return None;
        };
        let Source::External(input) = first.inputs[0] else {
            return None;
        };
        let scalar = |external| self.scalars.iter().any(|&(index, _)| index == external);
        let (_normalize, broadcast) = match self.nodes.as_slice() {
            [_, last] => (None, ReducedOperand::from_node(last, 0)?),
            [_, middle, last] => {
                let normalize = ReducedOperand::from_node(middle, 0)?;
                if !scalar(normalize.external) {
                    return None;
                }
                (Some(normalize), ReducedOperand::from_node(last, 1)?)
            }
            _ => return None,
        };
        if scalar(input) || scalar(broadcast.external) {
            return None;
        }
        Some(ReductionBroadcast {
            axis,
            input,
            #[cfg(feature = "canonical-native-program")]
            normalize: _normalize,
            broadcast,
        })
    }
    pub fn product_index(&self) -> Option<usize> {
        if self.chain_roots().is_some() || self.product_tree_roots().is_some() {
            return Some(2);
        }
        match self.nodes.first()?.kind {
            Kind::Product => Some(0),
            Kind::Transpose { .. } if self.nodes.get(1)?.kind == Kind::Product => Some(1),
            _ => None,
        }
    }
    pub fn transposed_left(&self) -> bool {
        self.nodes
            .first()
            .is_some_and(|n| matches!(n.kind, Kind::Transpose { .. }))
    }
    /// Original physical roots. A virtual transpose is only the product's left
    /// operand; it has no scalar cell value or separately materialized bank.
    pub fn physical_roots(&self) -> Option<[usize; 2]> {
        if let Some([view, _, right]) = self.chain_roots() {
            return Some([view, right]);
        }
        if let Some(route) = self.reduction_broadcast() {
            return Some([route.input, route.broadcast.external]);
        }
        let first = self.nodes.first()?;
        if self.transposed_left() {
            let [Source::Node(0), Source::External(right)] = self.nodes.get(1)?.inputs else {
                return None;
            };
            let Source::External(left) = first.inputs[0] else {
                return None;
            };
            Some([left, right])
        } else {
            let [Source::External(left), Source::External(right)] = first.inputs else {
                return None;
            };
            Some([left, right])
        }
    }
    /// A source-closed same-cell expression ending in a unary operation.
    /// Current admission additionally requires equal produced-node domains,
    /// so smaller producers are never recomputed across a larger broadcast.
    pub fn pointwise(&self) -> bool {
        self.product_index().is_none()
            && self
                .nodes
                .last()
                .is_some_and(|n| matches!(n.kind, Kind::Unary(_)))
            && self
                .nodes
                .iter()
                .all(|n| matches!(n.kind, Kind::Elementwise(_) | Kind::Unary(_)))
    }
    /// An ordered axis sum may feed scalar arithmetic on its completed
    /// accumulator. No suffix operand may read a pre-reduction node or
    /// another matrix whose iteration domain would require a second traversal.
    pub fn reduction(&self) -> Option<(usize, usize)> {
        let (sum, axis) = self.nodes.iter().enumerate().find_map(|(at, node)| {
            match node.kind {
                Kind::Sum { axis, .. } => Some((at, axis)),
                _ => None,
            }
        })?;
        self.nodes[sum + 1..]
            .iter()
            .all(|node| {
                matches!(node.kind, Kind::Unary(_) | Kind::Elementwise(_))
                    && node.operands().iter().all(|source| match *source {
                        Source::Node(at) => at >= sum,
                        Source::External(at) => self.scalars.iter().any(|&(index, _)| index == at),
                    })
            })
            .then_some((sum, axis))
    }
    #[cfg(feature = "canonical-native-program")]
    pub fn reduction_axis(&self) -> Option<usize> {
        self.reduction().map(|(_, axis)| axis)
    }
}
/// Inventory condition for an already closed product DAG. This is descriptive
/// source metadata, never a current-shape, owner or execution witness. An alias
/// can introduce an unused external, whose cells would not be consumed.
pub(in crate::native_artifact) fn guardable_product_inputs(
    nodes: &[Node],
    externals: usize,
) -> bool {
    nodes.iter().all(|node| {
        matches!(
            node.kind,
            Kind::Product
                | Kind::Transpose { .. }
                | Kind::Elementwise(
                    NativeScalarOp::F64Add
                        | NativeScalarOp::F64Sub
                        | NativeScalarOp::F64Mul
                        | NativeScalarOp::F64Div
                )
                | Kind::Unary(NativeScalarOp::F64Sqrt)
        )
    }) && (0..externals).all(|at| {
        nodes
            .iter()
            .any(|node| node.operands().contains(&Source::External(at)))
    })
}

fn input_validation(
    plan: &Plan,
    product: bool,
    nodes: &[Node],
    external: &[Value],
) -> InputValidation {
    if !product || !guardable_product_inputs(nodes, external.len()) {
        return InputValidation::Scan;
    }
    let Some(last) = nodes.last() else {
        return InputValidation::Scan;
    };
    // Product and consumed intermediates already have finite-result guards.
    // Scalars retain ordinary host NaN admission. Only a matrix introduced at
    // the final binary node can remain unchecked by those existing guards.
    let final_matrix_input = matches!(last.kind, Kind::Elementwise(_))
        && last.operands().iter().any(|&source| {
            let Source::External(at) = source else {
                return false;
            };
            plan.values()[external[at].get() as usize].scalar_kind() != Some(NativeScalarKind::F64)
                && !nodes[..nodes.len() - 1]
                    .iter()
                    .any(|node| node.operands().contains(&source))
        });
    if final_matrix_input {
        InputValidation::ConsumedWithFinalNanGuard
    } else {
        InputValidation::Consumed
    }
}

fn typed(plan: &Plan, value: Value) -> bool {
    let ty = &plan.values()[value.get() as usize];
    ty.definition().dimension_parameters().len() <= 2
        && (ty.scalar_kind() == Some(NativeScalarKind::F64)
            || matches!(ty.definition().body(),
            mech_core::SchemaBody::Matrix {element,dimensions} if dimensions.len()==2 && element.as_ref()==&mech_core::SchemaBody::FloatingPoint(mech_core::FloatWidth::W64)))
}

fn source(
    plan: &Plan,
    facts: &Facts<'_>,
    value: Value,
    entry: u32,
    parent: Option<u32>,
    bindings: &BTreeMap<u32, (Value, Source)>,
    external: &mut Vec<Value>,
) -> Option<Source> {
    if let Some((_, source)) = bindings.get(&value.get()) {
        return Some(*source);
    }
    if !typed(plan, value)
        || !super::numeric_maps::immutable_before(facts, value, entry, parent).ok()?
    {
        return None;
    }
    let at = match external.iter().position(|&v| v == value) {
        Some(at) => at,
        None => {
            if external.len() == MAX_INPUTS {
                return None;
            }
            let at = external.len();
            external.push(value);
            at
        }
    };
    Some(Source::External(at))
}
fn output(
    facts: &Facts<'_>,
    bindings: &BTreeMap<u32, (Value, Source)>,
    sites: &BTreeSet<u32>,
    nodes: &[Node],
) -> Option<Value> {
    if nodes.len() < 2 {
        return None;
    }
    let mut escaped = Vec::new();
    for &(value, source) in bindings.values() {
        if facts
            .read_roles(value)
            .ok()?
            .iter()
            .any(|r| !matches!(r,Read::Action(site) if sites.contains(site)))
        {
            escaped.push((value, source));
        }
    }
    let [(value, Source::Node(final_node))] = escaped.as_slice() else {
        return None;
    };
    if *final_node != nodes.len() - 1 {
        return None;
    }
    let mut used = BTreeSet::new();
    let mut pending = vec![*final_node];
    while let Some(at) = pending.pop() {
        if !used.insert(at) {
            continue;
        }
        pending.extend(nodes[at].operands().iter().filter_map(|s| match s {
            Source::Node(n) => Some(*n),
            _ => None,
        }));
    }
    (used.len() == nodes.len()).then_some(*value)
}
#[derive(Clone, Copy, Eq, PartialEq)]
enum TransposeOperand {
    Left,
    #[cfg(feature = "canonical-native-program")]
    Right,
    #[cfg(feature = "canonical-native-program")]
    PairedRight,
}

fn discover(
    plan: &Plan,
    facts: &Facts<'_>,
    operators: &Layout,
    entry: u32,
    transpose: Option<TransposeOperand>,
    checked_results: bool,
) -> Option<Candidate> {
    let view = transpose.is_some();
    #[cfg(feature = "canonical-native-program")]
    let paired_right = transpose == Some(TransposeOperand::PairedRight);
    #[cfg(not(feature = "canonical-native-program"))]
    let paired_right = false;
    let first = operators.at(entry as usize)?.kind;
    if if view {
        !matches!(first, Kind::Transpose { .. })
    } else {
        !matches!(first, Kind::Product | Kind::Elementwise(_) | Kind::Unary(_) | Kind::Sum { .. })
    } {
        return None;
    }
    let product = view || first == Kind::Product;
    let parent = plan.blocks()[entry as usize].iteration();
    let mut external = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut steps = Vec::new();
    let mut bindings = BTreeMap::new();
    let mut sites = BTreeSet::new();
    let mut at = entry;
    let mut previous = None;
    let mut best = None;
    let mut prefix_steps = 0;
    let mut independent_product = false;
    let mut has_scalar_operand = false;
    let mut has_sum = false;

    loop {
        let block = plan.blocks().get(at as usize)?;
        if steps.len() == MAX_STEPS + prefix_steps
            || plan.activation_boundary() == Some(at)
            || block.iteration() != parent
            || sites.contains(&at)
            || previous.is_some_and(|p| facts.predecessors(at).ok() != Some([p].as_slice()))
        {
            break;
        }
        let Terminator::Scalar(Term::Jump(next)) = block.terminator() else {
            break;
        };
        let step = match block.action() {
            Action::LibraryCall { .. } if checked_results && operators.at(at as usize).is_none() => {
                // Never consume a generic identity or cross an intervening
                // operation. The common walk above proves the unique edge.
                let Some(&Step::Operator { node: producer, .. }) = steps.last() else {
                    break;
                };
                let node = &nodes[producer];
                let Some(output) = Step::finite_output(facts, node, at) else {
                    break;
                };
                bindings.insert(output.get(), (output, Source::Node(producer)));
                Step::Finite { site: at, input: node.output, output, producer }
            }
            Action::LibraryCall {
                operands, output, ..
            } => {
                let Some(op) = operators.at(at as usize) else {
                    break;
                };
                let sum = matches!(op.kind, Kind::Sum { .. });
                let unary = sum || matches!(op.kind, Kind::Transpose { .. } | Kind::Unary(_));
                let starts_pair = first == Kind::Product && nodes.len() == 1 && op.kind == Kind::Product;
                if nodes.len() == MAX_NODES + usize::from(view)
                    || !typed(plan, *output)
                    || operands.len() != if unary { 1 } else { 2 }
                    || (has_sum && sum)
                    || (nodes.is_empty() && op.kind != first)
                    || (!nodes.is_empty()
                        && product
                        && if paired_right {
                            !matches!(
                                op.kind,
                                Kind::Transpose { .. } | Kind::Product | Kind::Elementwise(_)
                            )
                        } else if independent_product {
                            nodes.len() != 2 || op.kind != Kind::Product
                        } else if view && nodes.len() == 1 {
                            op.kind != Kind::Product
                        } else {
                            !starts_pair && !matches!(op.kind, Kind::Elementwise(_) | Kind::Unary(_))
                        })
                    || (!product
                        && !matches!(
                            op.kind,
                            Kind::Elementwise(_) | Kind::Unary(_) | Kind::Sum { .. }
                        ))
                {
                    break;
                }
                let Some(left) = source(
                    plan,
                    facts,
                    operands[0],
                    entry,
                    parent,
                    &bindings,
                    &mut external,
                ) else {
                    break;
                };
                let Some(right) = source(
                    plan,
                    facts,
                    operands[if unary { 0 } else { 1 }],
                    entry,
                    parent,
                    &bindings,
                    &mut external,
                ) else {
                    break;
                };
                if starts_pair {
                    if !matches!((left, right), (Source::External(_), Source::External(_))) {
                        break;
                    }
                    independent_product = true;
                }
                if let Some(side) = transpose.filter(|_| !paired_right) {
                    let (viewed, other) = match side {
                        TransposeOperand::Left => (left, right),
                        #[cfg(feature = "canonical-native-program")]
                        TransposeOperand::Right | TransposeOperand::PairedRight => (right, left),
                    };
                    match nodes.len() {
                        1 if side == TransposeOperand::Left && matches!(
                            (left, right),
                            (Source::External(_), Source::External(_))
                        ) =>
                        {
                            // A separate ordered product may feed the transpose consumer.
                            independent_product = true;
                        }
                        1 if viewed != Source::Node(0) || !matches!(other, Source::External(_)) => {
                            break;
                        }
                        2 if independent_product => {
                            if [left, right] != [Source::Node(0), Source::Node(1)] {
                                break;
                            }
                        }
                        2.. if [left, right].contains(&Source::Node(0)) => break,
                        _ => {}
                    }
                }
                if sum && !nodes.is_empty() && !matches!(left, Source::Node(_)) {
                    break;
                }
                let node = nodes.len();
                has_sum |= sum;
                if view && node == 1 {
                    prefix_steps = steps.len();
                }
                nodes.push(Node {
                    site: at,
                    inputs: [left, right],
                    output: *output,
                    kind: op.kind,
                    output_shape: OutputShape::derive(
                        plan.values()[output.get() as usize].definition(),
                    ),
                });
                bindings.insert(output.get(), (*output, Source::Node(node)));
                Step::Operator { site: at, node }
            }
            Action::Scalar(Scalar::Copy {
                source: from,
                output,
            }) => {
                let a = &plan.values()[from.get() as usize];
                let b = &plan.values()[output.get() as usize];
                if a.schema() != b.schema() || a.definition() != b.definition() {
                    break;
                }
                let Some(source) =
                    source(plan, facts, *from, entry, parent, &bindings, &mut external)
                else {
                    break;
                };
                bindings.insert(output.get(), (*output, source));
                Step::Alias {
                    site: at,
                    source,
                    output: *output,
                    shape: OutputShape::derive(b.definition()),
                }
            }
            Action::Scalar(Scalar::Primitive {
                op: NativeScalarOp::F64RequireFinite,
                operands,
                output,
            }) if checked_results && has_scalar_operand => {
                let Some(&Step::ScalarOperand { output: input, .. }) = steps.last() else {
                    break;
                };
                if operands.as_ref() != [input]
                    || plan.values()[output.get() as usize].scalar_kind() != Some(NativeScalarKind::F64)
                    || !matches!(plan.value_scopes()[output.get() as usize],
                        mech_engine::native_artifact::NativeIterationValueScope::Immutable { iteration } if iteration == parent)
                    || !matches!(facts.definition_sites(output.get()).ok()?, [def] if def.site() == Some(at))
                    || facts.read_roles(*output).ok()? != [Read::Action(next)]
                    || !operators.at(next as usize).is_some_and(|op| matches!(op.kind, Kind::Elementwise(_)))
                {
                    break;
                }
                let (_, Source::External(slot)) = *bindings.get(&input.get())? else {
                    break;
                };
                external[slot] = *output;
                bindings.insert(output.get(), (*output, Source::External(slot)));
                Step::ScalarFinite { site: at, input, output: *output }
            }
            Action::Scalar(Scalar::Primitive {
                op,
                operands,
                output,
            }) if product
                && !paired_right
                && !independent_product
                && !has_scalar_operand
                && nodes.iter().any(|n| n.kind == Kind::Product)
                && matches!(
                    op,
                    NativeScalarOp::F64Add
                        | NativeScalarOp::F64Sub
                        | NativeScalarOp::F64Mul
                        | NativeScalarOp::F64Div
                ) =>
            {
                let [left, right] = operands.as_ref() else {
                    break;
                };
                let definitions = facts.definition_sites(output.get()).ok()?;
                let reads = facts.read_roles(*output).ok()?;
                // The scalar is private to the immediately following matrix operation.
                // Its arguments already dominate this loan, and its single definition
                // cannot overwrite an input or a previously observable local.
                let scalar = |v: Value| {
                    plan.values()[v.get() as usize].scalar_kind() == Some(NativeScalarKind::F64)
                };
                if external.len() == MAX_INPUTS
                    || !scalar(*output)
                    || !matches!(plan.value_scopes()[output.get() as usize],
                        mech_engine::native_artifact::NativeIterationValueScope::Immutable { iteration } if iteration == parent)
                    || !matches!(definitions, [definition] if definition.site() == Some(at))
                    || !matches!(reads, [Read::Action(site)] if *site == next)
                    || !(operators.at(next as usize)
                        .is_some_and(|op| matches!(op.kind, Kind::Elementwise(_)))
                        || (checked_results && matches!(plan.blocks().get(next as usize)?.action(),
                            Action::Scalar(Scalar::Primitive {
                                op: NativeScalarOp::F64RequireFinite, ..
                            }))))
                    || ![*left, *right].into_iter().all(|v| {
                        scalar(v)
                            && !bindings.contains_key(&v.get())
                            && super::numeric_maps::immutable_before(facts, v, entry, parent)
                                == Ok(true)
                    })
                {
                    break;
                }
                // This slot receives computed bits through the existing scalar argument
                // lane. No operand read of the not-yet-defined output occurs at entry.
                let leaf = Source::External(external.len());
                external.push(*output);
                bindings.insert(output.get(), (*output, leaf));
                has_scalar_operand = true;
                Step::ScalarOperand {
                    site: at,
                    op: *op,
                    inputs: [*left, *right],
                    output: *output,
                }
            }
            Action::Scalar(Scalar::None) => Step::Empty { site: at },
            _ => break,
        };
        sites.insert(at);
        steps.push(step);
        if (product || has_sum || nodes.last().is_some_and(|n| matches!(n.kind, Kind::Unary(_))))
            && let Some(output) = output(facts, &bindings, &sites, &nodes)
        {
            let candidate = Candidate {
                entry,
                end: steps.last()?.site(),
                resume: next,
                parent,
                input_validation: input_validation(plan, product, &nodes, &external),
                external: external.clone(),
                scalars: external
                    .iter()
                    .copied()
                    .enumerate()
                    .filter(|(_, v)| {
                        plan.values()[v.get() as usize].scalar_kind() == Some(NativeScalarKind::F64)
                    })
                    .collect(),
                nodes: nodes.clone(),
                steps: steps.clone(),
                output,
                output_shape: OutputShape::derive(plan.values()[output.get() as usize].definition()),
                elided_values: bindings
                    .keys()
                    .copied()
                    .filter(|&v| v != output.get())
                    .collect(),
            };
            if (product
                || candidate.reduction().is_some()
                || candidate.reduction_broadcast().is_some()
                || candidate.pointwise())
                && (!independent_product
                    || candidate.chain_roots().is_some()
                    || candidate.product_tree_roots().is_some())
                && (!paired_right
                    || candidate.nodes.iter().filter(|node| node.kind == Kind::Product).count() >= 2)
            {
                best = Some(candidate);
            }
        }
        previous = Some(at);
        at = next;
    }
    best
}
pub(in crate::native_artifact) fn derive(
    facts: &Facts<'_>, operators: &Layout, checked_results: bool,
) -> Vec<Candidate> {
    derive_kind(facts, operators, None, checked_results)
}

pub(in crate::native_artifact) fn derive_views(
    facts: &Facts<'_>, operators: &Layout,
) -> Vec<Candidate> {
    derive_transposes(facts, operators, TransposeOperand::Left, true)
}

#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) fn derive_right_views(plan: &Plan, operators: &Layout) -> Vec<Candidate> {
    derive_transposes(&plan.facts(), operators, TransposeOperand::Right, false)
}

/// Discover closed expressions for a selected row span. The consumer proves
/// both physical right views and each pointwise operand before using the graph.
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) fn derive_paired_right_views(
    plan: &Plan,
    operators: &Layout,
) -> Vec<Candidate> {
    derive_kind(&plan.facts(), operators, Some(TransposeOperand::PairedRight), false)
}

fn derive_transposes(
    facts: &Facts<'_>, operators: &Layout, side: TransposeOperand, checked_results: bool,
) -> Vec<Candidate> {
    derive_kind(facts, operators, Some(side), checked_results)
        .into_iter()
        .filter(|recipe| {
            // The view does not replace an already longer arithmetic fusion with
            // a shorter one. Keep every ordinary suffix as a complete fallback.
            let Some(product) = recipe.nodes.get(1) else {
                return false;
            };
            operators
                .epilogue(product.site as usize)
                .is_none_or(|suffix| {
                    suffix
                        .steps
                        .iter()
                        .all(|step| recipe.steps.iter().any(|ours| ours.site() == step.site()))
                })
        })
        .collect()
}
fn derive_kind(
    facts: &Facts<'_>, operators: &Layout, transpose: Option<TransposeOperand>, checked_results: bool,
) -> Vec<Candidate> {
    let plan = facts.plan();
    let mut covered = BTreeSet::new();
    (0..plan.blocks().len())
        .filter_map(|at| {
            discover(
                plan,
                facts,
                operators,
                u32::try_from(at).ok()?,
                transpose,
                checked_results,
            )
        })
        .filter(|recipe| {
            // Prefer the earliest closed producer and its longest proved
            // continuation. The ordinary fallback stays complete; do not emit
            // overlapping suffix loans inside the same source expression.
            if recipe
                .steps
                .iter()
                .any(|step| covered.contains(&step.site()))
            {
                return false;
            }
            covered.extend(recipe.steps.iter().map(Step::site));
            true
        })
        .collect()
}
