use super::super::flow::Flow;
use super::{
    collection::{self, SingleCollection},
    invalid,
};
use crate::native_artifact::{
    CompactPort, CompactPortKind as Kind, CompactShape, NativeCompileError,
};
use mech_core::{
    DimensionExpr as D, FloatWidth, IntegerWidth as I, Schema, SchemaBody as Body, ValueData,
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Op, NativeIterationAction as Action,
    NativeIterationTerminator as Term, NativeMatchAction as Scalar,
    NativeMatchTerminator as Branch, NativeMatchValue, NativeScalarKind,
};
use std::collections::{BTreeSet, VecDeque};

pub(super) struct Admission {
    pub inputs: Vec<CompactPort>,
    pub output: CompactPort,
    pub cycle: Option<SourceLoop>,
    pub append_sites: BTreeSet<u32>,
}
pub(super) enum SourceLoop {
    Tail(u32),
    Collection(SingleCollection),
    Composition,
    Countdown(u32),
    Scans,
    FixedByteTables(super::nested_table::FixedEntry),
    Production(Box<super::production_entry::ProductionEntry>),
}
impl Admission {
    pub fn owns_backing(&self) -> bool {
        match &self.cycle {
            Some(SourceLoop::Production(entry)) => entry.owns_backing(),
            _ => !self.append_sites.is_empty(),
        }
    }

    pub fn uses_heap(&self) -> bool {
        self.output.kind.element_bytes().is_some() || self.owns_backing()
    }
}

fn dimension(schema: &Schema, d: &D) -> Option<(u64, u64)> {
    match d {
        D::Constant(v) => Some((*v, *v)),
        D::Parameter(id) => {
            let p = schema.dimension_parameters().get(id.get() as usize)?;
            let D::Constant(lo) = p.lower_bound() else {
                return None;
            };
            let hi = match p.upper_bound() {
                None => u64::MAX,
                Some(D::Constant(hi)) => *hi,
                _ => return None,
            };
            (*lo <= hi).then_some((*lo, hi))
        }
        _ => None,
    }
}
/// Shared scalar and transport recipes have an explicit row vocabulary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LayoutDomain {
    Bytes,
    UnsignedRows,
}

impl LayoutDomain {
    pub fn row(self, body: &Body) -> Option<Kind> {
        let Body::Matrix {
            element,
            dimensions,
        } = body
        else {
            return None;
        };
        if dimensions.len() != 2 {
            return None;
        }
        Some(match (self, element.as_ref()) {
            (_, Body::UnsignedInteger(I::W8)) => Kind::U8,
            (Self::UnsignedRows, Body::UnsignedInteger(I::W16)) => Kind::U16Row,
            (Self::UnsignedRows, Body::UnsignedInteger(I::W32)) => Kind::U32Row,
            (Self::UnsignedRows, Body::UnsignedInteger(I::W64)) => Kind::U64Row,
            _ => return None,
        })
    }
}

pub(super) fn element(kind: Kind) -> Option<NativeScalarKind> {
    Some(match kind {
        Kind::U8 => NativeScalarKind::U8,
        Kind::U16Row => NativeScalarKind::U16,
        Kind::U32Row => NativeScalarKind::U32,
        Kind::U64Row => NativeScalarKind::U64,
        _ => return None,
    })
}

pub(super) fn bytes(body: &Body) -> bool {
    LayoutDomain::Bytes.row(body).is_some()
}

pub(super) fn port(schema: &Schema) -> Result<CompactPort, NativeCompileError> {
    port_in(schema, LayoutDomain::Bytes)
}

pub(super) fn port_in(
    schema: &Schema,
    domain: LayoutDomain,
) -> Result<CompactPort, NativeCompileError> {
    let (kind, shape) = match schema.body() {
        Body::Bool => (Kind::Bool, None),
        Body::UnsignedInteger(I::W64) => (Kind::U64, None),
        Body::SignedInteger(I::W64) => (Kind::I64, None),
        Body::FloatingPoint(FloatWidth::W64) => (Kind::F64, None),
        body @ Body::Matrix { dimensions, .. } => {
            let kind = domain
                .row(body)
                .ok_or_else(|| invalid("unsupported checked compact public port type"))?;
            let bounds = |d: &D| {
                dimension(schema, d).ok_or_else(|| invalid("unsupported compact port dimension"))
            };
            let (row_min, row_max) = bounds(&dimensions[0])?;
            let (column_min, column_max) = bounds(&dimensions[1])?;
            let equal_extents =
                matches!((&dimensions[0],&dimensions[1]),(D::Parameter(a),D::Parameter(b)) if a==b);
            (
                kind,
                Some(CompactShape {
                    row_min,
                    row_max,
                    column_min,
                    column_max,
                    equal_extents,
                }),
            )
        }
        _ => return Err(invalid("unsupported checked compact public port type")),
    };
    Ok(CompactPort {
        kind,
        shape,
        word_offset: 0,
    })
}

pub(super) fn derive_with_nested_tables(
    facts: &mech_engine::native_artifact::NativeProgramFacts<'_>,
    frames: &super::BufferFrames,
    report: &mut Option<serde_json::Value>,
) -> Result<(Admission, Flow), NativeCompileError> {
    let plan = facts.plan();
    if let Some(node) = plan
        .observations()
        .iter()
        .map(|p| p.node())
        .chain(plan.effects().iter().map(|p| p.node()))
        .next()
    {
        return Err(NativeCompileError::InvalidPlan {
            node: Some(node),
            reason: "checked compact invocation excludes providers and effects",
        });
    }
    if !plan.resource_requirements().is_empty() {
        return Err(invalid(
            "checked compact invocation excludes provider requirements",
        ));
    }
    let [result] = plan.outputs() else {
        return Err(invalid(
            "checked compact invocation requires one public output",
        ));
    };
    if let Some(mut planning) = super::nested_table::Planning::derive(facts, frames) {
        let (production, resources) = planning.production(facts, frames);
        if let Some(production) = production {
            let mut inventory = planning.report(facts, resources, None);
            if let Some(proof) = production.report().as_object_mut() {
                inventory.as_object_mut().expect("planning inventory object")
                    .append(proof);
            }
            *report = Some(inventory);
            let admission = Admission {
                inputs: plan.inputs().iter().map(|p| port(p.ty().definition())).collect::<Result<_, _>>()?,
                output: port(result.ty().definition())?,
                append_sites: BTreeSet::new(),
                cycle: Some(SourceLoop::Production(Box::new(production))),
            };
            return Ok((admission, Flow::derive(plan)?));
        }
        let entry = planning.admit(facts);
        *report = Some(planning.report(facts, resources, entry.as_ref().ok()));
        let entry = entry?;
        let admission = Admission {
            inputs: plan.inputs().iter().map(|p| port(p.ty().definition())).collect::<Result<_, _>>()?,
            output: port(result.ty().definition())?,
            append_sites: BTreeSet::from([entry.append]),
            cycle: Some(SourceLoop::FixedByteTables(entry)),
        };
        return Ok((admission, Flow::derive(plan)?));
    }
    let generator = plan
        .iterations()
        .iter()
        .enumerate()
        .find_map(|(id, loop_)| {
            (matches!(
                loop_,
                mech_engine::native_artifact::NativeControlLoop::Collection(_)
            ) && facts.is_reachable(loop_.as_ref().header()) == Ok(true))
            .then_some(id as u32)
        });
    let signature = if generator.is_some() {
        LayoutDomain::UnsignedRows
    } else {
        LayoutDomain::Bytes
    };
    let inputs = plan.inputs().iter()
        .map(|p| port_in(p.ty().definition(), signature))
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(entry) = super::production_entry::ProductionEntry::acyclic_join(facts, &inputs)? {
        *report = Some(entry.report());
        let admission = Admission {
            inputs,
            output: entry.output(),
            cycle: Some(SourceLoop::Production(Box::new(entry))),
            append_sites: BTreeSet::new(),
        };
        return Ok((admission, Flow::derive(plan)?));
    }
    let mut result = Admission {
        inputs,
        output: port_in(result.ty().definition(), signature)?,
        cycle: None,
        append_sites: BTreeSet::new(),
    };
    if let Some(id) = generator {
        use mech_engine::native_artifact::NativeControlLoop as Loop;
        let reachable_loops = plan
            .iterations()
            .iter()
            .enumerate()
            .filter(|(_, g)| facts.is_reachable(g.as_ref().header()) == Ok(true));
        let mut other = reachable_loops
            .clone()
            .filter(|(_, g)| !matches!(g, Loop::Collection(_)));
        if let Some((tail_id, control)) = other.next() {
            let Loop::Tail(tail) = control else {
                return Err(invalid(
                    "checked composition requires collection cursors or one outermost Tail",
                ));
            };
            if result.output.admits_byte_row()
                && result.inputs.iter().all(|port| port.admits_byte_row())
            {
                let tails = std::iter::once((tail_id, control)).chain(other);
                let mut roots = 0;
                for (_, control) in tails {
                    match control {
                        Loop::Tail(tail) if tail.parent().is_none() => roots += 1,
                        Loop::Tail(tail) => {
                            return Err(super::bounded::refuse(
                                plan,
                                tail.header() as usize,
                                "checked sequential scans cannot certify a nested Tail activation",
                            ));
                        }
                        _ => {
                            return Err(invalid(
                                "checked sequential scans require only Tail and collection loops",
                            ));
                        }
                    }
                }
                if roots >= 2 {
                    result.cycle = Some(SourceLoop::Scans);
                    return Ok((result, Flow::derive(plan)?));
                }
            } else if tail.parent().is_some() || other.next().is_some() {
                return Err(invalid(
                    "checked countdown composition admits only one outermost Tail",
                ));
            }
            if result.output.kind != Kind::U64
                || result
                    .inputs
                    .iter()
                    .any(|p| p.shape.is_some() && !p.admits_row())
            {
                return Err(invalid(
                    "checked Tail composition requires a U64 result and unsigned row loans",
                ));
            }
            result.cycle = Some(SourceLoop::Countdown(tail_id as u32));
            return Ok((result, Flow::derive(plan)?));
        }
        if reachable_loops.take(2).count() == 2 {
            if !result.output.admits_row()
                || result
                    .inputs
                    .iter()
                    .any(|p| p.shape.is_some() && !p.admits_row())
            {
                return Err(invalid(
                    "checked composition ports must admit unsigned row geometry",
                ));
            }
            result.cycle = Some(SourceLoop::Composition);
            return Ok((result, Flow::derive(plan)?));
        }
        let source = collection::structure(facts, id)?;
        if !result.output.admits_row() || result.output.kind != source.element {
            return Err(invalid(
                "checked collection requires the builder's public row kind",
            ));
        }
        let wider = result
            .inputs
            .iter()
            .chain([&result.output])
            .any(|p| p.kind.is_wider_row());
        if wider
            && result
                .inputs
                .iter()
                .any(|p| p.shape.is_some() && !p.admits_row())
        {
            return Err(invalid("checked collection inputs must admit row geometry"));
        }
        result.cycle = Some(SourceLoop::Collection(source.for_signature(wider)));
        return Ok((result, Flow::derive(plan)?));
    }
    // Reject unadmitted control at its source, before generic layout preparation.
    let mut todo = vec![plan.entry() as usize];
    let mut seen = BTreeSet::new();
    while let Some(site) = todo.pop() {
        if !seen.insert(site) {
            continue;
        }
        let block = &plan.blocks()[site];
        let refuse = |reason| NativeCompileError::InvalidPlan {
            node: Some(block.origin().node()),
            reason,
        };
        match block.terminator() {
            Term::Scalar(_) => {}
            Term::TailHeader { iteration, .. } => {
                if !result.inputs.iter().any(|port| port.admits_byte_row())
                    || !result.output.admits_byte_row()
                {
                    return Err(refuse(
                        "bounded iteration requires public byte input and a byte result",
                    ));
                }
                if result.cycle.replace(SourceLoop::Tail(iteration)).is_some() {
                    return Err(refuse(
                        "bounded iteration excludes additional or nested loops",
                    ));
                }
            }
            _ => return Err(refuse("checked compact invocation excludes non-Tail loops")),
        }
        if !matches!(
            block.action(),
            Action::Scalar(_)
                | Action::LibraryCall { .. }
                | Action::Initialize { .. }
                | Action::Latch { .. }
                | Action::Structural { .. }
        ) {
            return Err(refuse("unsupported checked compact action"));
        }
        todo.extend(super::super::flow::successors(block.terminator()));
    }
    let flow = Flow::derive(plan)?;
    if let Some(SourceLoop::Tail(iteration)) = result.cycle {
        let mech_engine::native_artifact::NativeControlLoop::Tail(tail) =
            &plan.iterations()[iteration as usize]
        else {
            return Err(invalid("expected canonical Tail"));
        };
        let edge = (tail.latch() as usize, tail.header() as usize);
        if !acyclic(&seen, &flow.successors, edge) {
            return Err(NativeCompileError::InvalidPlan {
                node: Some(plan.blocks()[edge.1].origin().node()),
                reason: "undeclared cycle in bounded compact source graph",
            });
        }
        return Ok((result, flow));
    }
    let body = |v: NativeMatchValue| plan.values()[v.get() as usize].definition().body();
    // Only definitely owned/empty byte values may cross a success boundary. Checked
    // initialization and the action whitelist establish every byte value's source.
    let mut initial = BTreeSet::new();
    for value in plan.constants() {
        let schema = &plan.values()[value.value().get() as usize];
        if let ValueData::Matrix(matrix) = value.constant().data() {
            let closed = schema
                .definition()
                .closed_body(value.constant().shape())
                .map_err(|_| invalid("invalid compact constant shape"))?;
            if !bytes(schema.definition().body())
                || matrix.elements().len() != 0
                || !matches!(closed,Body::Matrix{dimensions,..} if dimensions.as_ref()==[D::Constant(1),D::Constant(0)])
            {
                return Err(invalid(
                    "only canonical empty row byte constants are admitted",
                ));
            }
            initial.insert(value.value().get());
        } else if schema.scalar_kind().is_none() {
            return Err(invalid("unsupported compact constant"));
        }
    }
    let mut incoming = vec![None; flow.reachable.len()];
    incoming[flow.entry] = Some(initial);
    let mut degree = vec![0usize; flow.reachable.len()];
    for (_, children) in flow
        .successors
        .iter()
        .enumerate()
        .filter(|(s, _)| flow.reachable[*s])
    {
        for &child in children {
            degree[child] += 1
        }
    }
    let mut queue: VecDeque<_> = (0..degree.len())
        .filter(|&s| flow.reachable[s] && degree[s] == 0)
        .collect();
    let mut visited = 0;
    while let Some(site) = queue.pop_front() {
        visited += 1;
        let block = &plan.blocks()[site];
        let err = |reason| NativeCompileError::InvalidPlan {
            node: Some(block.origin().node()),
            reason,
        };
        let mut owned = incoming[site]
            .take()
            .ok_or_else(|| err("missing reachable predecessor"))?;
        match block.action() {
            Action::Scalar(Scalar::None) => {}
            Action::Scalar(Scalar::Primitive {
                operands, output, ..
            }) => {
                if operands
                    .iter()
                    .chain([output])
                    .any(|v| plan.values()[v.get() as usize].scalar_kind().is_none())
                {
                    return Err(err("unsupported compact scalar operation"));
                }
            }
            Action::Scalar(Scalar::Copy { source, output }) => {
                if bytes(body(*source)) && bytes(body(*output)) {
                    if owned.contains(&source.get()) {
                        owned.insert(output.get());
                    } else {
                        owned.remove(&output.get());
                    }
                } else if plan.values()[source.get() as usize].scalar_kind().is_none()
                    || plan.values()[output.get() as usize].scalar_kind().is_none()
                {
                    return Err(err("unsupported compact copy"));
                }
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } => match (template.primitive(), operands.as_ref()) {
                (Op::SequenceLength, [source])
                    if bytes(body(*source)) && body(*output) == &Body::UnsignedInteger(I::W64) => {}
                (Op::MatrixScalarAccess, [source, index])
                    if bytes(body(*source))
                        && matches!(body(*index), Body::UnsignedInteger(I::W64) | Body::Index)
                        && body(*output) == &Body::UnsignedInteger(I::W8) => {}
                (Op::SequenceAppend, [source, element])
                    if bytes(body(*source))
                        && bytes(body(*output))
                        && body(*element) == &Body::UnsignedInteger(I::W8) =>
                {
                    owned.insert(output.get());
                    result.append_sites.insert(
                        site.try_into()
                            .map_err(|_| err("compact site index overflow"))?,
                    );
                }
                _ => return Err(err("unsupported checked compact library operation")),
            },
            _ => return Err(err("unsupported checked compact action")),
        }
        if block.terminator() == Term::Scalar(Branch::Complete)
            && result.output.kind == Kind::U8
            && !owned.contains(&flow.outputs[0])
        {
            return Err(err(
                "checked compact byte output must be owned or empty on every successful path",
            ));
        }
        for &child in &flow.successors[site] {
            if let Some(facts) = &mut incoming[child] {
                facts.retain(|v| owned.contains(v))
            } else {
                incoming[child] = Some(owned.clone())
            }
            degree[child] -= 1;
            if degree[child] == 0 {
                queue.push_back(child)
            }
        }
    }
    if let Some(site) = (0..degree.len()).find(|&i| degree[i] != 0) {
        return Err(NativeCompileError::InvalidPlan {
            node: Some(plan.blocks()[site].origin().node()),
            reason: "cyclic checked compact source graph",
        });
    }
    debug_assert_eq!(visited, flow.reachable.iter().filter(|r| **r).count());
    Ok((result, flow))
}

/// Test the reachable graph with the one certified latch edge removed.
pub(super) fn acyclic(seen: &BTreeSet<usize>, edges: &[Vec<usize>], cut: (usize, usize)) -> bool {
    let mut degree = vec![0; edges.len()];
    for &i in seen {
        for &j in &edges[i] {
            if (i, j) != cut {
                degree[j] += 1;
            }
        }
    }
    let mut todo: Vec<_> = seen.iter().copied().filter(|&i| degree[i] == 0).collect();
    let mut count = 0;
    while let Some(i) = todo.pop() {
        count += 1;
        for &j in &edges[i] {
            if (i, j) != cut {
                degree[j] -= 1;
                if degree[j] == 0 {
                    todo.push(j);
                }
            }
        }
    }
    count == seen.len()
}
