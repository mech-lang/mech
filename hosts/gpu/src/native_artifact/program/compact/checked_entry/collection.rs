//! Checked admission for one ordinary materialized unsigned-row comprehension.
use super::{
    super::{flow::Flow, layout::Layout, recipes::Recipe},
    admission::{LayoutDomain, acyclic, element, port_in},
    bounded::{Operation, classify_in, refuse},
    extent,
    provenance::{LoopDomain, LoopSites},
};
use crate::native_artifact::{
    CompactPortKind, NativeCompileError,
    program::{
        compact_invocation::collection_work::Extent,
        prepare::collection_progress::CollectionProgress,
    },
};
use mech_engine::{
    ComprehensionKind,
    native_artifact::{
        NativeCollectionResult as ResultKind, NativeCollectionSource as Source,
        NativeControlLoop as Loop, NativeIterationAction as Action, NativeProgramFacts as Facts,
        NativeScalarKind,
    },
};
use std::collections::BTreeSet;

#[derive(Clone, Copy)]
pub(super) struct SingleCollection {
    pub cursor: CollectionProgress,
    pub collection: u32,
    pub element: CompactPortKind,
    domain: LayoutDomain,
}

impl SingleCollection {
    pub(super) fn unsigned(
        cursor: CollectionProgress,
        collection: u32,
        element: CompactPortKind,
    ) -> Self {
        Self {
            cursor,
            collection,
            element,
            domain: LayoutDomain::UnsignedRows,
        }
    }

    pub fn for_signature(mut self, wider: bool) -> Self {
        self.domain = if wider {
            LayoutDomain::UnsignedRows
        } else {
            LayoutDomain::Bytes
        };
        self
    }
}

pub(super) struct CheckedCollection {
    pub source: SingleCollection,
    pub extent: Extent,
    pub sites: LoopSites,
}

pub(super) fn builder_element(
    kind: ComprehensionKind,
    materialized: bool,
    result: &mech_core::Schema,
    yielded: Option<NativeScalarKind>,
) -> Result<CompactPortKind, &'static str> {
    if kind != ComprehensionKind::Matrix || !materialized {
        return Err("checked collection requires a materialized Matrix comprehension");
    }
    let port = port_in(result, LayoutDomain::UnsignedRows)
        .ok()
        .filter(|p| p.admits_row())
        .ok_or("checked collection builder must produce an unsigned row")?;
    if element(port.kind) != yielded {
        return Err("checked collection yield must match its result element kind");
    }
    Ok(port.kind)
}

pub(super) fn structure(
    facts: &Facts<'_>,
    iteration: u32,
) -> Result<SingleCollection, NativeCompileError> {
    let plan = facts.plan();
    let err = |site, reason| refuse(plan, site as usize, reason);
    let cursor = CollectionProgress::derive(facts, iteration).map_err(|(s, r)| err(s, r))?;
    let Loop::Collection(generator) = &plan.iterations()[iteration as usize] else {
        unreachable!("local collection proof")
    };
    let id = generator.collection();
    let definition = &plan.collections()[id as usize];
    if definition.generators() != [iteration] {
        return Err(err(
            cursor.header,
            "checked byte collection requires one generator",
        ));
    }
    if generator.parent().is_some()
        || definition.parent().is_some()
        || definition.parent_collection().is_some()
        || plan.iterations().iter().enumerate().any(|(i, l)| {
            i != iteration as usize
                && (l.as_ref().parent() == Some(iteration)
                    || facts.is_reachable(l.as_ref().header()) == Ok(true))
        })
        || plan
            .collections()
            .iter()
            .enumerate()
            .any(|(i, c)| i != id as usize && facts.is_reachable(c.begin()) == Ok(true))
    {
        return Err(err(
            cursor.header,
            "checked byte collection excludes additional or nested loops",
        ));
    }
    let at = |site| &plan.blocks()[site as usize];
    let begin = definition.begin();
    let push = definition.push();
    let finish = definition.finish();
    let element = verify_builder(plan, id)?;
    let dominates = |a, b| facts.strictly_dominates(a, b).unwrap_or(false);
    verify_lifetime(cursor, begin, finish, dominates).map_err(|(s, r)| err(s, r))?;
    let mut seen = BTreeSet::new();
    let mut edges = vec![Vec::new(); plan.blocks().len()];
    for (site, block) in plan.blocks().iter().enumerate() {
        let s = site as u32;
        if facts.is_reachable(s).map_err(|r| err(s, r))? {
            seen.insert(site);
            edges[site] = super::super::flow::successors(block.terminator());
            if block.terminator()
                == mech_engine::native_artifact::NativeIterationTerminator::Scalar(
                    mech_engine::native_artifact::NativeMatchTerminator::Complete,
                )
            {
                verify_completion(finish, s, dominates).map_err(|(s, r)| err(s, r))?;
            }
            if matches!(block.action(), Action::CollectionPush { .. }) && s != push {
                return Err(err(s, "checked byte collection has a second push site"));
            }
        }
    }
    let backedge = (cursor.latch as usize, cursor.header as usize);
    if !acyclic(&seen, &edges, backedge) {
        return Err(err(
            cursor.header,
            "checked collection contains a cycle beyond the cursor latch",
        ));
    }
    verify_body(cursor, push, &edges, |site| {
        at(site).iteration() == Some(iteration)
    })
    .map_err(|(s, r)| err(s, r))?;
    Ok(SingleCollection {
        cursor,
        collection: id,
        element,
        domain: LayoutDomain::Bytes,
    })
}

pub(super) fn verify_builder(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    id: u32,
) -> Result<CompactPortKind, NativeCompileError> {
    let definition = &plan.collections()[id as usize];
    let err = |site, reason| refuse(plan, site as usize, reason);
    let at = |site| &plan.blocks()[site as usize];
    let begin = definition.begin();
    let push = definition.push();
    let finish = definition.finish();
    if !matches!(at(begin).action(), Action::CollectionBegin { collection } if *collection == id)
        || !matches!(at(finish).action(), Action::CollectionFinish { collection } if *collection == id)
    {
        return Err(err(
            begin,
            "checked byte builder begin and finish must match the collection",
        ));
    }
    let Action::CollectionPush { collection, value } = at(push).action() else {
        return Err(err(
            push,
            "checked byte collection requires a U8 scalar push",
        ));
    };
    if *collection != id {
        return Err(err(push, "checked collection push names the wrong builder"));
    }
    builder_element(
        definition.kind(),
        matches!(definition.result(), ResultKind::Materialized),
        plan.values()[definition.output().get() as usize].definition(),
        plan.values()[value.get() as usize].scalar_kind(),
    )
    .map_err(|reason| err(push, reason))
}

fn verify_lifetime(
    cursor: CollectionProgress,
    begin: u32,
    finish: u32,
    dominates: impl Fn(u32, u32) -> bool,
) -> Result<(), extent::Refusal> {
    for (before, after, reason) in [
        (
            begin,
            cursor.initialize,
            "checked collection begin must dominate initialization",
        ),
        (
            begin,
            finish,
            "checked collection begin must dominate finish",
        ),
        (
            cursor.initialize,
            cursor.header,
            "checked collection initialization must dominate its header",
        ),
        (
            cursor.header,
            cursor.body,
            "checked collection header must dominate its body",
        ),
        (
            cursor.header,
            cursor.latch,
            "checked collection header must dominate its latch",
        ),
        (
            cursor.exit,
            finish,
            "checked collection finish must follow the cursor exit",
        ),
    ] {
        if !dominates(before, after) {
            return Err((after, reason));
        }
    }
    Ok(())
}

fn verify_completion(
    finish: u32,
    completion: u32,
    dominates: impl Fn(u32, u32) -> bool,
) -> Result<(), extent::Refusal> {
    if finish == completion || dominates(finish, completion) {
        Ok(())
    } else {
        Err((
            completion,
            "checked collection finish must dominate every normal return",
        ))
    }
}

fn verify_body(
    cursor: CollectionProgress,
    push: u32,
    edges: &[Vec<usize>],
    in_visit: impl Fn(u32) -> bool,
) -> Result<(), extent::Refusal> {
    let mut body = BTreeSet::new();
    let mut pending = vec![cursor.body as usize];
    while let Some(site) = pending.pop() {
        if !body.insert(site) || site == cursor.latch as usize {
            continue;
        }
        if site == cursor.header as usize || !in_visit(site as u32) {
            return Err((
                site as u32,
                "checked collection visit leaves the body without its latch",
            ));
        }
        pending.extend(edges[site].iter().copied());
    }
    if !body.contains(&(push as usize)) || push == cursor.latch {
        return Err((
            push,
            "checked collection push must belong to a cursor visit",
        ));
    }
    Ok(())
}

pub(super) fn control_action(facts: &Facts<'_>, source: SingleCollection, site: u32) -> bool {
    let plan = facts.plan();
    let cursor = source.cursor;
    let Loop::Collection(generator) = &plan.iterations()[cursor.iteration as usize] else {
        unreachable!("local collection proof")
    };
    let builder = &plan.collections()[source.collection as usize];
    match plan.blocks()[site as usize].action() {
        Action::Initialize { iteration } => {
            *iteration == cursor.iteration && site == cursor.initialize
        }
        Action::Latch { iteration } => *iteration == cursor.iteration && site == cursor.latch,
        Action::CollectionElement { iteration } => {
            *iteration == cursor.iteration && site == cursor.body
        }
        Action::PrepareU64Range { iteration } => {
            *iteration == cursor.iteration
                && matches!(generator.source(), Source::U64Range(range) if site == range.prepare())
        }
        Action::CollectionBegin { collection } => {
            *collection == source.collection && site == builder.begin()
        }
        Action::CollectionPush { collection, .. } => {
            *collection == source.collection && site == builder.push()
        }
        Action::CollectionFinish { collection } => {
            *collection == source.collection && site == builder.finish()
        }
        _ => false,
    }
}

pub(super) fn body_operation(
    plan: &mech_engine::native_artifact::NativeProgramArtifactPlan,
    site: usize,
    recipe: &Recipe,
    domain: LayoutDomain,
) -> Result<Operation, &'static str> {
    if matches!(recipe, Recipe::Buffer { .. }) {
        return Err("checked byte collection excludes additional buffer mutation");
    }
    match classify_in(plan, site, recipe, domain)? {
        op @ (Operation::Scalar | Operation::Transport | Operation::Length | Operation::Read) => {
            Ok(op)
        }
        _ => Err("unsupported checked collection body operation"),
    }
}

impl CheckedCollection {
    pub fn derive(
        facts: &Facts<'_>,
        source: SingleCollection,
        flow: &Flow,
        layout: &Layout,
        actions: &[Recipe],
    ) -> Result<Self, NativeCompileError> {
        let plan = facts.plan();
        let refuse_at = |(s, reason)| refuse(plan, s as usize, reason);
        let cursor = source.cursor;
        let builder = &plan.collections()[source.collection as usize];
        let extent =
            extent::resolve(facts, layout, cursor, source.domain, None).map_err(refuse_at)?;
        let output = plan.outputs()[0].value();
        extent::publication(facts, layout, output, builder.finish(), source.domain)
            .map_err(refuse_at)?;
        for (site, recipe) in actions
            .iter()
            .enumerate()
            .filter(|(s, _)| flow.reachable[*s])
        {
            if matches!(recipe, Recipe::None) && control_action(facts, source, site as u32) {
                continue;
            }
            body_operation(plan, site, recipe, source.domain).map_err(|r| refuse(plan, site, r))?;
        }
        if source.domain == LayoutDomain::UnsignedRows {
            // Supported operations can only transport rows, read them, or
            // publish the builder. A wider literal would be a separate origin.
            let constants: BTreeSet<_> = plan
                .constants()
                .iter()
                .filter_map(|c| {
                    let id = c.value().get();
                    contains_wider_row(plan.values()[id as usize].definition().body()).then_some(id)
                })
                .collect();
            for (site, uses) in flow.uses.iter().enumerate() {
                if flow.reachable[site] && uses.iter().any(|id| constants.contains(id)) {
                    return Err(refuse(
                        plan,
                        site,
                        "wider rows must originate at a public loan or the collection builder",
                    ));
                }
            }
        }
        let sites = LoopSites::new(
            cursor.iteration,
            cursor.header as usize,
            cursor.latch as usize,
            LoopDomain::MaterializedCollection {
                typed_width: (source.domain == LayoutDomain::UnsignedRows)
                    .then(|| source.element.element_bytes().expect("certified row kind")),
            },
            BTreeSet::new(),
            BTreeSet::from([builder.push()]),
            actions.len(),
        )?;
        Ok(Self {
            source,
            extent,
            sites,
        })
    }
}

fn contains_wider_row(body: &mech_core::SchemaBody) -> bool {
    use mech_core::SchemaBody;
    if LayoutDomain::UnsignedRows
        .row(body)
        .is_some_and(CompactPortKind::is_wider_row)
    {
        return true;
    }
    match body {
        SchemaBody::Tuple(items) => items.iter().any(contains_wider_row),
        SchemaBody::Record(fields) => fields.iter().any(|field| contains_wider_row(&field.schema)),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cursor() -> CollectionProgress {
        CollectionProgress {
            iteration: 0,
            initialize: 1,
            header: 2,
            body: 3,
            latch: 5,
            exit: 6,
        }
    }

    #[test]
    fn builder_rejects_mismatched_yield_and_shape_preservation() {
        use mech_core::{DimensionExpr, IntegerWidth, SchemaBody, SchemaDraft};
        let result = SchemaDraft {
            dimension_parameters: Box::new([]),
            body: SchemaBody::Matrix {
                element: Box::new(SchemaBody::UnsignedInteger(IntegerWidth::W32)),
                dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Constant(5)]),
            },
        }
        .finalize()
        .unwrap();
        assert_eq!(
            builder_element(
                ComprehensionKind::Matrix,
                true,
                &result,
                Some(NativeScalarKind::U32)
            ),
            Ok(CompactPortKind::U32Row)
        );
        assert_eq!(
            builder_element(
                ComprehensionKind::Matrix,
                true,
                &result,
                Some(NativeScalarKind::U16)
            ),
            Err("checked collection yield must match its result element kind")
        );
        assert_eq!(
            builder_element(
                ComprehensionKind::MatrixPreserveShape,
                true,
                &result,
                Some(NativeScalarKind::U32)
            ),
            Err("checked collection requires a materialized Matrix comprehension")
        );
    }

    #[test]
    fn one_push_per_visit_and_no_reentry() {
        let c = cursor();
        let mut edges = vec![
            vec![1],
            vec![2],
            vec![3, 6],
            vec![4, 5],
            vec![5],
            vec![2],
            vec![7],
            vec![],
        ];
        let live = (0..edges.len()).collect();
        let backedge = (c.latch as usize, c.header as usize);
        assert!(acyclic(&live, &edges, backedge));
        assert!(verify_body(c, 4, &edges, |s| (2..=5).contains(&s)).is_ok());
        edges[4].push(3);
        assert!(
            !acyclic(&live, &edges, backedge),
            "repeated push in one visit"
        );
        edges[4].pop();
        edges[4].push(6);
        assert!(verify_body(c, 4, &edges, |s| (2..=5).contains(&s)).is_err());
    }

    #[test]
    fn initialization_and_finish_require_their_canonical_dominators() {
        let c = cursor();
        assert!(verify_lifetime(c, 0, 7, |_, _| true).is_ok());
        assert!(verify_completion(7, 7, |_, _| false).is_ok());
        assert!(verify_completion(7, 8, |before, after| (before, after) == (7, 8)).is_ok());
        assert_eq!(
            verify_completion(7, 8, |_, _| false),
            Err((
                8,
                "checked collection finish must dominate every normal return"
            ))
        );
        for (a, b, reason) in [
            (
                0,
                1,
                "checked collection begin must dominate initialization",
            ),
            (
                1,
                2,
                "checked collection initialization must dominate its header",
            ),
            (
                6,
                7,
                "checked collection finish must follow the cursor exit",
            ),
        ] {
            assert_eq!(
                verify_lifetime(c, 0, 7, |p, q| (p, q) != (a, b)),
                Err((b, reason))
            );
        }
    }
}
