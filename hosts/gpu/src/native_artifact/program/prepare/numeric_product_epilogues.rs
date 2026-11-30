//! Source-closed product epilogues and pointwise producers of ordered sums.
//! Private facts only; no pointers,
//! current shape, owners, fees, serialized authority or execution permission.
use super::numeric_binary::{Kind, Layout};
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeIterationTerminator as Terminator,
    NativeMatchAction as Scalar, NativeMatchTerminator as Term, NativeMatchValue as Value,
    NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts, NativeProgramReadRole as Read,
    NativeScalarKind, NativeScalarOp,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact) const MAX_INPUTS: usize = 8;
const MAX_NODES: usize = 16;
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
    Alias {
        site: u32,
        source: Source,
        output: Value,
    },
    Empty {
        site: u32,
    },
}
impl Step {
    pub fn site(&self) -> u32 {
        match *self {
            Self::Operator { site, .. } | Self::Alias { site, .. } | Self::Empty { site } => site,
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

/// A source-only consumer contract. Its output domain and roots still require
/// current geometry/owner admission; this is never execution authority.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct ProductStage {
    pub product: usize,
    pub end: usize,
    pub inputs: [Source; 2],
    pub transposed_left: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct Composition {
    pub stages: [ProductStage; 2],
    pub intermediate: usize,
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
    pub elided_values: Vec<u32>,
    /// Source-only proof: every external contributes through NaN-propagating
    /// arithmetic to a checked product or epilogue result. Runtime additionally
    /// requires positive product axes before omitting any input traversal.
    pub input_validation: InputValidation,
    composition: Option<Box<Composition>>,
}
impl Candidate {
    /// Two adjacent ordered products share one private producer bank. Only
    /// the final stage escapes; prior scalar cells are not re-evaluated in the
    /// consumer. An optional initial transpose remains an immutable root view.
    pub fn composition(&self) -> Option<&Composition> {
        self.composition.as_deref()
    }
    fn derive_composition(&self) -> Option<Composition> {
        let mut products = self
            .nodes
            .iter()
            .enumerate()
            .filter_map(|(at, node)| (node.kind == Kind::Product).then_some(at));
        let (first, second) = (products.next()?, products.next()?);
        if products.next().is_some() {
            return None;
        }
        let view = matches!(self.nodes.first()?.kind, Kind::Transpose { .. });
        if first != usize::from(view)
            || second <= first
            || self.nodes.iter().enumerate().any(|(at, n)| {
                !(n.kind == Kind::Product
                    || matches!(n.kind, Kind::Elementwise(_) | Kind::Unary(_))
                    || (view && at == 0 && matches!(n.kind, Kind::Transpose { .. })))
            })
        {
            return None;
        }
        let root = |source: Source, left: bool| match source {
            Source::External(_) => true,
            Source::Node(0) => view && left,
            _ => false,
        };
        let initial = &self.nodes[first];
        if !root(initial.inputs[0], true) || !root(initial.inputs[1], false) {
            return None;
        }
        let intermediate = second - 1;
        let consumer = &self.nodes[second];
        let bank = Source::Node(intermediate);
        if !((consumer.inputs[0] == bank && root(consumer.inputs[1], false))
            || (consumer.inputs[1] == bank && root(consumer.inputs[0], true)))
        {
            return None;
        }
        for (start, end) in [(first, second), (second, self.nodes.len())] {
            for (at, node) in self.nodes.iter().enumerate().take(end).skip(start + 1) {
                if node.operands().iter().any(|source| match *source {
                    Source::External(_) => false,
                    Source::Node(n) => n < start || n >= at,
                }) {
                    return None;
                }
            }
        }
        Some(Composition {
            intermediate,
            stages: [
                ProductStage {
                    product: first,
                    end: second,
                    inputs: initial.inputs,
                    transposed_left: view && initial.inputs[0] == Source::Node(0),
                },
                ProductStage {
                    product: second,
                    end: self.nodes.len(),
                    inputs: consumer.inputs,
                    transposed_left: view && consumer.inputs[0] == Source::Node(0),
                },
            ],
        })
    }
    pub fn product_index(&self) -> Option<usize> {
        match self.nodes.first()?.kind {
            Kind::Product => Some(0),
            Kind::Transpose { .. } if self.nodes.get(1)?.kind == Kind::Product => Some(1),
            _ => None,
        }
    }
    pub fn transposed_left(&self) -> bool {
        self.product_index() == Some(1)
    }
    /// Original physical roots. A virtual transpose is only the product's left
    /// operand; it has no scalar cell value or separately materialized bank.
    pub fn physical_roots(&self) -> Option<[usize; 2]> {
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
            && self.reduction_axis().is_none()
            && self
                .nodes
                .last()
                .is_some_and(|n| matches!(n.kind, Kind::Unary(_)))
            && self
                .nodes
                .iter()
                .all(|n| matches!(n.kind, Kind::Elementwise(_) | Kind::Unary(_)))
    }
    pub fn reduction_axis(&self) -> Option<usize> {
        match self.nodes.last()?.kind {
            Kind::Sum { axis, .. } => Some(axis),
            _ => None,
        }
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
fn discover(
    plan: &Plan,
    facts: &Facts<'_>,
    operators: &Layout,
    entry: u32,
    view: bool,
    compose: bool,
) -> Option<Candidate> {
    let first = operators.at(entry as usize)?.kind;
    if if view {
        !matches!(first, Kind::Transpose { .. })
    } else {
        !matches!(first, Kind::Product | Kind::Elementwise(_) | Kind::Unary(_))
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
            Action::LibraryCall {
                operands, output, ..
            } => {
                let Some(op) = operators.at(at as usize) else {
                    break;
                };
                let sum = matches!(op.kind, Kind::Sum { .. });
                let unary = sum || matches!(op.kind, Kind::Transpose { .. } | Kind::Unary(_));
                if nodes.len() == MAX_NODES + usize::from(view)
                    || !typed(plan, *output)
                    || operands.len() != if unary { 1 } else { 2 }
                    || nodes
                        .last()
                        .is_some_and(|n| matches!(n.kind, Kind::Sum { .. }))
                    || (nodes.is_empty() && op.kind != first)
                    || (!nodes.is_empty()
                        && product
                        && if compose {
                            !matches!(
                                op.kind,
                                Kind::Product | Kind::Elementwise(_) | Kind::Unary(_)
                            ) || (op.kind == Kind::Product
                                && nodes.iter().filter(|n| n.kind == Kind::Product).count() == 2)
                        } else if view && nodes.len() == 1 {
                            op.kind != Kind::Product
                        } else {
                            !matches!(op.kind, Kind::Elementwise(_) | Kind::Unary(_))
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
                if view
                    && !compose
                    && ((nodes.len() == 1
                        && (left != Source::Node(0) || !matches!(right, Source::External(_))))
                        || (nodes.len() > 1 && [left, right].contains(&Source::Node(0))))
                {
                    break;
                }
                if sum && !matches!(left, Source::Node(_)) {
                    break;
                }
                let node = nodes.len();
                if view && node == 1 {
                    prefix_steps = steps.len();
                }
                nodes.push(Node {
                    site: at,
                    inputs: [left, right],
                    output: *output,
                    kind: op.kind,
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
                }
            }
            Action::Scalar(Scalar::None) => Step::Empty { site: at },
            _ => break,
        };
        sites.insert(at);
        steps.push(step);
        if (product
            || nodes
                .last()
                .is_some_and(|n| matches!(n.kind, Kind::Sum { .. } | Kind::Unary(_))))
            && let Some(output) = output(facts, &bindings, &sites, &nodes)
        {
            let mut candidate = Candidate {
                entry,
                end: steps.last()?.site(),
                resume: next,
                parent,
                input_validation: input_validation(plan, product, &nodes, &external),
                composition: None,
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
                elided_values: bindings
                    .keys()
                    .copied()
                    .filter(|&v| v != output.get())
                    .collect(),
            };
            if compose {
                candidate.composition = candidate.derive_composition().map(Box::new);
            }
            if !compose || candidate.composition().is_some() {
                best = Some(candidate);
            }
        }
        previous = Some(at);
        at = next;
    }
    best
}
pub(in crate::native_artifact) fn derive(plan: &Plan, operators: &Layout) -> Vec<Candidate> {
    derive_kind(plan, operators, false)
}
pub(in crate::native_artifact) fn derive_views(plan: &Plan, operators: &Layout) -> Vec<Candidate> {
    derive_kind(plan, operators, true)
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
fn derive_kind(plan: &Plan, operators: &Layout, view: bool) -> Vec<Candidate> {
    let mut covered = BTreeSet::new();
    (0..plan.blocks().len())
        .filter_map(|at| {
            discover(
                plan,
                &plan.facts(),
                operators,
                u32::try_from(at).ok()?,
                view,
                false,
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

/// Extend the same closed-source walk, liveness and continuation proof across
/// a second ordered product. No arbitrary intervening action is skipped.
pub(in crate::native_artifact) fn derive_compositions(
    plan: &Plan,
    operators: &Layout,
) -> Vec<Candidate> {
    let mut covered = BTreeSet::new();
    (0..plan.blocks().len())
        .filter_map(|at| {
            let view = match operators.at(at)?.kind {
                Kind::Product => false,
                Kind::Transpose { .. } => true,
                _ => return None,
            };
            let candidate = discover(
                plan,
                &plan.facts(),
                operators,
                u32::try_from(at).ok()?,
                view,
                true,
            )?;
            candidate.composition()?;
            Some(candidate)
        })
        .filter(|recipe| {
            // Keep the earliest longest composition; independent ordinary
            // suffix recipes remain available on the source replay path.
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
