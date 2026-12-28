//! Compose immutable flat maps and pointwise arithmetic into one private
//! traversal. Recover the coordinates from checked integer operations, then
//! share a cell only at the same producer and the same shifted coordinate.
use super::*;
use crate::native_artifact::program::compact::collections::Collections;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeCollectionSource as Input,
    NativeControlLoop as Loop, NativeProgramArtifactPlan as Plan, NativeScalarOp as Op,
};
use std::collections::BTreeSet;

#[path = "grid_fusion/checks.rs"]
mod checks;
#[path = "grid_fusion/coordinates.rs"]
mod coordinates;
#[path = "grid_fusion/emit.rs"]
mod emit;
#[path = "grid_fusion/metal.rs"]
mod metal;
#[path = "grid_fusion/reuse.rs"]
mod reuse;
use crate::native_artifact::program::compact::{
    constants::Initial,
    indexed::{self, positions::Transfer},
};
use coordinates::Index;

#[path = "grid_fusion/expand.rs"]
mod expand;
#[path = "grid_fusion/sign.rs"]
mod sign;
#[path = "grid_fusion/stream.rs"]
mod stream;
pub(in crate::native_artifact::program::compact) use expand::Expanded;

fn jump(plan: &Plan, at: u32) -> Option<u32> {
    match plan.blocks()[at as usize].terminator() {
        Term::Scalar(Branch::Jump(n)) => Some(n),
        _ => None,
    }
}

// Require the same checked, zero-based cube for every bypassed range.
fn cube_range(
    plan: &Plan,
    next: u32,
    powers: &mut BTreeMap<u32, Index>,
    literals: &BTreeMap<u32, u64>,
    sites: &mut BTreeSet<usize>,
) -> Option<u32> {
    let jump = |at| jump(plan, at);
    let mut pos = next;
    for _ in 0..6 {
        sites.insert(pos as usize);
        match plan.blocks()[pos as usize].action() {
            Action::Scalar(Scalar::None) => (),
            Action::Scalar(Scalar::Primitive {
                op: Op::U64Mul,
                operands,
                output,
            }) => {
                let v = powers
                    .get(&operands[0].get())?
                    .apply(Op::U64Mul, *powers.get(&operands[1].get())?)?;
                powers.insert(output.get(), v);
            }
            _ => break,
        }
        pos = jump(pos)?;
    }
    let Action::PrepareU64Range { iteration } = *plan.blocks()[pos as usize].action() else {
        return None;
    };
    let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else {
        return None;
    };
    let Input::U64Range(range) = generator.source() else {
        return None;
    };
    let [lo, hi] = *range.operands();
    if range.template().primitive() != Primitive::RangeExclusive
        || literals.get(&lo.get()) != Some(&0)
        || powers.get(&hi.get()) != Some(&Index::Power(3))
    {
        return None;
    }
    let init = jump(pos)?;
    sites.insert(init as usize);
    if !matches!(*plan.blocks()[init as usize].action(),Action::Initialize{iteration:i} if i==iteration)
    {
        return None;
    }
    let header = jump(init)?;
    (generator.header() == header && generator.initialize() == init).then_some(iteration)
}
struct Compression {
    transfer: Transfer,
    exponent: i64,
    result: u32,
    after: Block,
    retire: Vec<usize>,
}

#[derive(Clone, Copy, Debug)]
enum Node {
    Grid(u32),
    Constant(u32),
    Weight(u32, u64),
    Shift(usize, usize, i8),
    Binary(Op, usize, usize),
    Check(usize),
}

#[derive(Clone, Default)]
struct Graph {
    nodes: Vec<Node>,
    bindings: BTreeMap<u32, usize>,
    shapes: Vec<Operation>,
    maps: usize,
    sites: BTreeSet<usize>,
}
impl Graph {
    fn bind(&mut self, id: u32, node: Node) -> Option<usize> {
        let index = self.nodes.len();
        if index >= 256 || self.bindings.insert(id, index).is_some() {
            return None;
        }
        self.nodes.push(node);
        Some(index)
    }
    fn input(&mut self, layout: &Layout, id: u32) -> Option<usize> {
        if let Some(&node) = self.bindings.get(&id) {
            return Some(node);
        }
        let ty = layout.ty(id);
        match &ty.kind {
            LayoutKind::Scalar {
                float: true,
                bytes: 8,
                ..
            } => self.bind(id, Node::Constant(id)),
            LayoutKind::Array { element }
                if matches!(
                    element.kind,
                    LayoutKind::Scalar {
                        float: true,
                        bytes: 8,
                        ..
                    }
                ) =>
            {
                self.bind(id, Node::Grid(id))
            }
            _ => None,
        }
    }

    fn map(
        &mut self,
        plan: &Plan,
        layout: &Layout,
        r: &Region,
        powers: &BTreeMap<u32, Index>,
    ) -> Option<usize> {
        let c = &plan.collections()[r.collection as usize];
        if c.kind() != ComprehensionKind::Matrix
            || !r.range
            || !r.nested.is_empty()
            || r.reduction.is_some()
            || r.rectangle.is_some()
            || r.output_width != 8
            || r.reads.is_empty()
            || !r.body.iter().all(|&at| {
                matches!(
                    plan.blocks()[at as usize].terminator(),
                    Term::Scalar(Branch::Jump(_))
                )
            })
        {
            return None;
        }
        let mut indices = powers.clone();
        indices.insert(r.element, Index::Cursor);
        for &site in &r.steps {
            match plan.blocks()[site as usize].action() {
                Action::LibraryCall {
                    template,
                    operands,
                    output,
                } if template.primitive() == Primitive::MatrixScalarAccess => {
                    let [matrix, index] = operands.as_ref() else {
                        return None;
                    };
                    let base = self.input(layout, matrix.get())?;
                    let (axis, delta) = match indices.get(&index.get())? {
                        Index::OneBased => (0, 0),
                        &Index::Cell(a, d) => (usize::from(a), d),
                        _ => return None,
                    };
                    self.bind(output.get(), Node::Shift(base, axis, delta))?;
                }
                Action::Scalar(Scalar::Primitive {
                    op,
                    operands,
                    output,
                }) => {
                    let node = match (*op, operands.as_ref()) {
                        (Op::F64RequireFinite, [x]) => Node::Check(*self.bindings.get(&x.get())?),
                        (Op::F64Add | Op::F64Sub | Op::F64Mul, [x, y]) => {
                            let a = self.input(layout, x.get())?;
                            let b = self.input(layout, y.get())?;
                            Node::Binary(*op, a, b)
                        }
                        (_, [x, y]) => {
                            let v = indices.get(&x.get())?.apply(*op, *indices.get(&y.get())?)?;
                            indices.insert(output.get(), v);
                            continue;
                        }
                        _ => return None,
                    };
                    self.bind(output.get(), node)?;
                }
                Action::Scalar(Scalar::Copy { source, output }) => {
                    if let Some(&v) = indices.get(&source.get()) {
                        indices.insert(output.get(), v);
                    } else {
                        self.bindings
                            .insert(output.get(), *self.bindings.get(&source.get())?);
                    }
                }
                _ => return None,
            }
        }
        let root = *self.bindings.get(&r.result)?;
        if self.bindings.insert(r.output, root).is_some() {
            return None;
        }
        self.maps += 1;
        self.sites.extend(r.sites.iter().map(|&i| i as usize));
        self.sites.insert(r.exit as usize);
        self.sites.insert(c.finish() as usize);
        Some(root)
    }
}

pub(in crate::native_artifact::program::compact) struct Fusion {
    metal: bool,
    transfers: bool,
    workers: u8,
    cut: Option<sign::Cut>,
    ignore_fill_sign: bool,
    graph: Graph,
    checks: BTreeSet<usize>,
    side: u32,
    root: usize,
    output: usize,
    result: u32,
    after: Block,
    resume_site: usize,
    retire: Vec<usize>,
    reuse: Option<reuse::Reuse>,
    compression: Option<Compression>,
}
impl Fusion {
    pub(in crate::native_artifact::program::compact) fn derive(
        prepared: &PreparedNativeProgram,
        collections: &Collections,
        first: &Region,
        actions: &[Recipe],
        layout: &Layout,
        owners: &OwnerFlow,
        flow: &Flow,
        initial: &BTreeMap<usize, Initial>,
        metal: bool,
        available: impl Fn(usize) -> bool,
        resume: impl Fn(usize) -> Option<Block>,
    ) -> Option<Self> {
        let transfers = metal
            && prepared
                .compiler_inputs()
                .var("MECH_COMPACT_METAL_GRIDS")
                .as_deref()
                == Ok("transfers");
        let plan = prepared.plan();
        let entry = first.header as usize;
        let facts = plan.facts();
        let jump = |s: u32| jump(plan, s);
        let side = first.steps.iter().find_map(|&site| {
            let Action::Scalar(Scalar::Primitive {
                op: Op::U64Rem,
                operands,
                ..
            }) = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            let n = operands[1].get();
            first.captures.contains(&n).then_some(n)
        })?;
        let mut powers = BTreeMap::from([(side, Index::Power(1))]);
        let mut literals = BTreeMap::new();
        for c in plan.constants() {
            if let mech_core::ValueData::U64(v) = c.constant().data() {
                let id = c.value().get();
                if id == side {
                    return None;
                }
                literals.insert(id, *v);
                if *v == 1 {
                    powers.insert(id, Index::Power(0));
                }
            }
        }
        let end = |r: &Region| {
            let finish = plan.collections()[r.collection as usize].finish();
            if jump(r.exit)? != finish
                || !matches!(
                    plan.blocks()[r.exit as usize].action(),
                    Action::Scalar(Scalar::None)
                )
            {
                return None;
            }
            jump(finish)
        };
        let mut graph = Graph::default();
        graph.map(plan, layout, first, &powers)?;
        let mut site = end(first)?;
        let mut best: Option<Self> = None;
        let mut producer = None;
        let mut compression = None;
        // Grow just a straight-line sequence. A later unsupported operation
        // leaves the last complete prefix eligible.
        for _ in 0..128 {
            if compression.is_some() {
                break;
            }
            let mut step = || -> Option<(u32, Option<(u32, usize)>)> {
                let at = site as usize;
                if !graph.sites.insert(at) {
                    return None;
                }
                let next = jump(site)?;
                let output = match (&actions[at], plan.blocks()[at].action()) {
                    (_, Action::CollectionBegin { collection }) => {
                        let iteration =
                            cube_range(plan, next, &mut powers, &literals, &mut graph.sites)?;
                        let Loop::Collection(generator) = &plan.iterations()[iteration as usize]
                        else {
                            return None;
                        };
                        let header = generator.header();
                        // The same proven range may filter the last grid directly.
                        // Extend the candidate with all filter sites so the normal
                        // escape, owner and activation checks cover both loops.
                        if (!metal || transfers)
                            && let Some((id, root, begin)) = producer
                            && begin == site
                            && let Some(transfer) = Transfer::compression(
                                &indexed::Input {
                                    plan,
                                    layout,
                                    actions,
                                    flow,
                                    initial,
                                    owners,
                                },
                                iteration,
                                id,
                                side,
                                &mut graph.sites,
                            )
                            && (!metal || transfer.phase().is_some())
                        {
                            let def = &plan.collections()[*collection as usize];
                            let finish = def.finish();
                            if generator.collection() != *collection
                                || !matches!(
                                    plan.blocks()[generator.exit() as usize].action(),
                                    Action::Scalar(Scalar::None)
                                )
                                || jump(generator.exit())? != finish
                            {
                                return None;
                            }
                            for at in [header, generator.latch(), generator.exit(), finish] {
                                if !graph.sites.insert(at as usize) {
                                    return None;
                                }
                            }
                            compression = Some(transfer);
                            return Some((jump(finish)?, Some((def.output().get(), root))));
                        }
                        let r = collections.linear_region(prepared, header as usize, iteration)?;
                        if r.header != header
                            || r.collection != *collection
                            || r.iteration != iteration
                        {
                            return None;
                        }
                        let root = graph.map(plan, layout, r, &powers)?;
                        return Some((end(r)?, Some((r.output, root))));
                    }
                    (
                        _,
                        Action::Scalar(Scalar::Primitive {
                            op: Op::U64Mul,
                            operands,
                            output,
                        }),
                    ) => {
                        let v = powers
                            .get(&operands[0].get())?
                            .apply(Op::U64Mul, *powers.get(&operands[1].get())?)?;
                        powers.insert(output.get(), v);
                        None
                    }
                    (
                        Recipe::Read {
                            source,
                            index,
                            column: None,
                            output,
                        },
                        _,
                    ) => {
                        let k = *literals.get(&index.get())?;
                        if k == 0
                            || k > i32::MAX as u64 / 8
                            || graph.bindings.contains_key(&source.get())
                            || !matches!(&layout.ty(source.get()).kind,
                                LayoutKind::Array { element } if matches!(element.kind,
                                    LayoutKind::Scalar { float: true, bytes: 8, .. }))
                            || !matches!(
                                layout.ty(output.get()).kind,
                                LayoutKind::Scalar {
                                    float: true,
                                    bytes: 8,
                                    ..
                                }
                            )
                        {
                            return None;
                        }
                        graph.bind(output.get(), Node::Weight(source.get(), k))?;
                        None
                    }
                    (
                        Recipe::Numeric {
                            operation,
                            operands,
                            output,
                        },
                        _,
                    ) => {
                        let Kernel::Elementwise(op @ (Op::F64Add | Op::F64Sub | Op::F64Mul)) =
                            operation.kernel
                        else {
                            return None;
                        };
                        let [x, y] = operands.as_ref() else {
                            return None;
                        };
                        if ![x, y].iter().any(|v| {
                            graph.bindings.contains_key(&v.get())
                                && layout.ty(v.get()).owners == [ARRAY_OWNER]
                        }) {
                            return None;
                        }
                        let a = graph.input(layout, x.get())?;
                        let b = graph.input(layout, y.get())?;
                        graph.shapes.push(*operation);
                        Some((
                            output.get(),
                            graph.bind(output.get(), Node::Binary(op, a, b))?,
                        ))
                    }
                    (Recipe::FiniteMatrix { source, output }, _) => {
                        let x = *graph.bindings.get(&source.get())?;
                        Some((output.get(), graph.bind(output.get(), Node::Check(x))?))
                    }
                    _ => return None,
                };
                Some((next, output))
            };
            let Some((next, out)) = step() else { break };
            site = next;
            let Some((result, root)) = out else { continue };
            if graph.maps < 2 || graph.sites.contains(&(site as usize)) {
                continue;
            }
            let Some(after) = resume(site as usize) else {
                continue;
            };
            let output = layout.slot(result);
            let owner = output + ARRAY_OWNER;
            if layout.ty(result).owners != [ARRAY_OWNER] || owners.live_at_entry(entry, owner) {
                continue;
            }
            if graph
                .sites
                .iter()
                .any(|&at| !available(at) || plan.activation_boundary() == Some(at as u32))
            {
                break;
            }
            // Only the final matrix may escape. All external values have to
            // precede the entry and remain live there, even after bypass.
            let defs: BTreeSet<_> = graph
                .sites
                .iter()
                .flat_map(|&at| flow.defs[at].iter().copied())
                .collect();
            let private = |v: &u32| *v != result && defs.contains(v);
            if flow.outputs.iter().any(private)
                || flow
                    .uses
                    .iter()
                    .enumerate()
                    .any(|(i, u)| !graph.sites.contains(&i) && u.iter().any(private))
            {
                continue;
            }
            // A value chosen by a preceding conditional can have multiple
            // producers. Walk backwards to ensure every path crosses one.
            // A cycle without a definition is insufficient on its own.
            let ready = |id| {
                if defs.contains(&id) {
                    return false;
                }
                let Ok(sources) = facts.definition_sites(id) else {
                    return false;
                };
                if sources.iter().all(|d| {
                    d.site().is_none_or(|at| {
                        facts.strictly_dominates(at, first.header).unwrap_or(false)
                    })
                }) {
                    return true;
                }
                let mut seen = BTreeSet::new();
                let mut todo = vec![first.header];
                while let Some(at) = todo.pop() {
                    if !seen.insert(at) {
                        continue;
                    }
                    if at as usize == flow.entry {
                        return false;
                    }
                    let Ok(preds) = facts.predecessors(at) else {
                        return false;
                    };
                    if preds.is_empty() {
                        return false;
                    }
                    for &pred in preds {
                        if !flow.defs[pred as usize].contains(&id) {
                            todo.push(pred)
                        }
                    }
                }
                true
            };
            if !ready(side)
                || graph.nodes.iter().any(|op| match *op {
                    Node::Grid(id) | Node::Weight(id, _) => {
                        !ready(id) || !owners.live_at_entry(entry, layout.slot(id) + ARRAY_OWNER)
                    }
                    Node::Constant(id) => !ready(id),
                    _ => false,
                })
            {
                continue;
            }
            // Metal reserves four buffer slots for output, fault, side and
            // constants. The remaining 27 slots hold immutable input grids.
            if metal
                && graph
                    .nodes
                    .iter()
                    .filter(|node| matches!(node, Node::Grid(_)))
                    .count()
                    > 27
            {
                break;
            }
            if !emit::bounded(&graph, root) {
                continue;
            }
            let retire = owners.retire_bypass(entry, site as usize, &[owner]);
            if let Some(transfer) = compression.take() {
                if let (Some(original), Some(exponent)) = (&mut best, reuse::limit(&graph.nodes)) {
                    original.compression = Some(Compression {
                        transfer,
                        exponent,
                        result,
                        after,
                        retire,
                    });
                }
                break;
            }
            producer = Some((result, root, site));
            let reuse = if metal && !transfers {
                None
            } else {
                reuse::Reuse::derive(&graph, root, |id| {
                    let slot = layout.slot(id) + ARRAY_OWNER;
                    retire.contains(&slot) && owners.can_finish_consumed_source(entry, slot)
                })
                .filter(|r| !metal || !r.window)
            };
            best = Some(Self {
                cut: None,
                ignore_fill_sign: false,
                metal,
                transfers,
                workers: if metal {
                    1
                } else {
                    prepared
                        .compiler_inputs()
                        .var("MECH_COMPACT_GRID_WORKERS")
                        .ok()
                        .and_then(|s| s.parse().ok())
                        .filter(|v| (1..=8).contains(v))
                        .unwrap_or(1)
                },
                graph: graph.clone(),
                checks: checks::required(&graph.nodes),
                side,
                root,
                output,
                result,
                after,
                resume_site: site as usize,
                retire,
                reuse,
                compression: None,
            });
        }
        if let Some(f) = &mut best
            && (!metal || transfers)
            && f.compression.is_none()
        {
            f.cut = sign::Cut::derive(f, plan, actions, layout, flow);
        }
        best
    }
}
