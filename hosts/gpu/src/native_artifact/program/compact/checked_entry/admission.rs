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
    NativeMatchTerminator as Branch, NativeMatchValue, NativeProgramArtifactPlan as Plan,
};
use std::collections::{BTreeSet, VecDeque};

pub(super) struct Admission {
    pub inputs: Vec<CompactPort>,
    pub output: CompactPort,
    pub cycle: Option<SourceLoop>,
    pub append_sites: BTreeSet<u32>,
}
#[derive(Clone, Copy)]
pub(super) enum SourceLoop {
    Tail(u32),
    Collection(SingleCollection),
}
impl Admission {
    pub fn uses_heap(&self) -> bool {
        self.output.kind == Kind::U8 || !self.append_sites.is_empty()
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
pub(super) fn bytes(body: &Body) -> bool {
    matches!(body,Body::Matrix{element,dimensions} if **element==Body::UnsignedInteger(I::W8) && dimensions.len()==2)
}
pub(super) fn port(schema: &Schema) -> Result<CompactPort, NativeCompileError> {
    let (kind, shape) = match schema.body() {
        Body::Bool => (Kind::Bool, None),
        Body::UnsignedInteger(I::W64) => (Kind::U64, None),
        Body::SignedInteger(I::W64) => (Kind::I64, None),
        Body::FloatingPoint(FloatWidth::W64) => (Kind::F64, None),
        body @ Body::Matrix { dimensions, .. } if bytes(body) => {
            let bounds = |d: &D| {
                dimension(schema, d).ok_or_else(|| invalid("unsupported compact port dimension"))
            };
            let (row_min, row_max) = bounds(&dimensions[0])?;
            let (column_min, column_max) = bounds(&dimensions[1])?;
            let equal_extents =
                matches!((&dimensions[0],&dimensions[1]),(D::Parameter(a),D::Parameter(b)) if a==b);
            (
                Kind::U8,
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

pub(super) fn derive(plan: &Plan) -> Result<(Admission, Flow), NativeCompileError> {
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
    let mut result = Admission {
        inputs: plan
            .inputs()
            .iter()
            .map(|p| port(p.ty().definition()))
            .collect::<Result<_, _>>()?,
        output: port(result.ty().definition())?,
        cycle: None,
        append_sites: BTreeSet::new(),
    };
    let facts = plan.facts();
    if let Some((id, _)) = plan.iterations().iter().enumerate().find(|(_, loop_)| {
        matches!(
            loop_,
            mech_engine::native_artifact::NativeControlLoop::Collection(_)
        ) && facts.is_reachable(loop_.as_ref().header()) == Ok(true)
    }) {
        let source = collection::structure(&facts, id as u32)?;
        if !result.output.admits_byte_row() {
            return Err(invalid(
                "checked byte collection requires a public byte row result",
            ));
        }
        result.cycle = Some(SourceLoop::Collection(source));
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
