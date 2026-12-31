use super::*;
use crate::native_artifact::program::prepare::collection_progress::CollectionProgress;
use mech_core::ValueData;
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as FrameOp, NativeBufferFrames, NativeCollectionSource as Source,
    NativeProgramArtifactPlan as Plan, NativeStructuralObservation, NativeStructuralStep,
};

pub(super) type Site = u32;
pub(super) struct Shape<'a, 'p> {
    pub facts: &'a Facts<'p>,
    pub frames: Option<&'a NativeBufferFrames>,
    literals: BTreeMap<u32, &'p ValueData>,
    backedges: BTreeSet<(Site, Site)>,
    local_definitions: std::cell::RefCell<BTreeMap<(Site, Site), bool>>,
}
pub(super) struct Paths {
    pub rank: (Value, Value),
    pub terminal: Vec<Site>,
    pub active: [Vec<Site>; 2],
    pub branches: BTreeSet<Site>,
    pub read_test: Option<Value>,
}
#[derive(Serialize)]
pub(super) struct Initializer {
    pub(super) collection: u32,
    pub(super) cursor: u32,
    pub(super) begin: Site,
    pub(super) header: Site,
    pub(super) push: Site,
    pub(super) finish: Site,
    pub(super) open_row: Option<Site>,
    pub yields: u64,
    pub(super) visits: u64,
    pub(super) maximum_copy_bytes_per_push: u64,
    #[serde(skip)]
    pub(super) filter_sites: [usize; 2],
}

impl<'a, 'p> Shape<'a, 'p> {
    pub(super) fn new(facts: &'a Facts<'p>, frames: Option<&'a NativeBufferFrames>) -> Self {
        Self {
            facts,
            frames,
            local_definitions: std::cell::RefCell::default(),
            backedges: facts
                .plan()
                .iterations()
                .iter()
                .map(|loop_| {
                    let loop_ = loop_.as_ref();
                    (loop_.latch(), loop_.header())
                })
                .collect(),
            literals: facts
                .plan()
                .constants()
                .iter()
                .map(|c| (c.value().get(), c.constant().data()))
                .collect(),
        }
    }
    pub(super) fn plan(&self) -> &'p Plan {
        self.facts.plan()
    }
    pub(super) fn action(&self, site: Site) -> &'p Action {
        self.plan().blocks()[site as usize].action()
    }
    pub(super) fn term(&self, site: Site) -> Term {
        self.plan().blocks()[site as usize].terminator()
    }
    pub(super) fn scope(&self, site: Site) -> Option<u32> {
        self.plan().blocks()[site as usize].iteration()
    }
    pub(super) fn is_backedge(&self, site: Site, next: Site) -> bool {
        self.backedges.contains(&(site, next))
    }

    pub(super) fn kind(&self, value: Value) -> Option<Kind> {
        self.plan().values()[value.get() as usize].scalar_kind()
    }
    pub(super) fn boolean(&self, value: Value) -> Option<bool> {
        match self.literals.get(&value.get())? {
            ValueData::Bool(bit) => Some(*bit),
            _ => None,
        }
    }
    pub(super) fn is_zero_u32(&self, value: Value) -> bool {
        matches!(self.literals.get(&value.get()), Some(ValueData::U32(0)))
    }

    pub(super) fn is_one_u32(&self, value: Value) -> bool {
        matches!(self.literals.get(&value.get()), Some(ValueData::U32(1)))
    }

    pub(super) fn is_zero_u8(&self, value: Value) -> bool {
        self.u8(value) == Some(0)
    }

    pub(super) fn u8(&self, value: Value) -> Option<u8> {
        match self.literals.get(&value.get())? {
            ValueData::U8(n) => Some(*n),
            _ => None,
        }
    }

    pub(super) fn u32(&self, v: Value) -> Option<u32> {
        match self.literals.get(&v.get())? {
            ValueData::U32(n) => Some(*n),
            _ => None,
        }
    }

    pub(super) fn u64(&self, v: Value) -> Option<u64> {
        match self.literals.get(&v.get())? {
            ValueData::U64(n) => Some(*n),
            _ => None,
        }
    }
    pub(super) fn site(&self, value: Value) -> Option<Site> {
        let [def] = self.facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        def.site()
    }
    pub(super) fn scalar_pack_width(&self, site: Site, output: Value) -> Option<usize> {
        use mech_engine::native_artifact::NativeScalarAggregateAction as Aggregate;
        let layout = self.facts.scalar_aggregates();
        let Aggregate::Pack { output: value, words } = layout.action(site as usize)? else {
            return None;
        };
        let (_, width) = layout.slot(*value)?;
        (*value == output && width == words.len()).then_some(width)
    }

    pub(super) fn branch(&self, site: Site) -> Option<(Value, Site, Site)> {
        let predicate = match self.term(site) {
            Term::Scalar(Branch::Branch { condition, .. }) => condition,
            Term::Scalar(Branch::LiteralBranch { left, right, .. }) => {
                if self.literals.contains_key(&right.get()) {
                    left
                } else {
                    right
                }
            }
            _ => return None,
        };
        let (no, yes) = self.facts.boolean_branch_edges(site, predicate)?;
        Some((predicate, no, yes))
    }
    pub(super) fn primitive(&self, value: Value, op: Op) -> Option<(Site, &'p [Value])> {
        let site = self.site(value)?;
        let Action::Scalar(Scalar::Primitive {
            op: actual,
            operands,
            output,
        }) = self.action(site)
        else {
            return None;
        };
        (*actual == op && *output == value).then_some((site, operands.as_ref()))
    }
    pub(super) fn scalar_in(
        &self,
        path: &[Site],
        value: Value,
        op: Op,
    ) -> Option<(Site, &'p [Value])> {
        let (site, args) = self.primitive(value, op)?;
        path.contains(&site).then_some((site, args))
    }
    pub(super) fn plus_one(&self, args: &[Value], source: Value) -> bool {
        matches!(args, &[a, b] if a == source && self.u64(b) == Some(1)
            || b == source && self.u64(a) == Some(1))
    }
    pub(super) fn lane(&self, carrier: Value, value: Value) -> Option<u32> {
        let (source, ordinal) = self.tuple_projection(value)?;
        (source == carrier).then_some(ordinal)
    }

    // Trace the data of a single, unguarded tuple field independently
    // of storage. Only frame_projection can establish frame ownership.
    fn tuple_projection(&self, value: Value) -> Option<(Value, u32)> {
        let site = self.site(value)?;
        let Action::Structural {
            source,
            path,
            output,
            observation:
                NativeStructuralObservation::CanonicalValue | NativeStructuralObservation::U64,
        } = self.action(site)
        else {
            return None;
        };
        let [NativeStructuralStep::TupleItem { ordinal }] = path.as_ref() else {
            return None;
        };
        if *output != value {
            return None;
        }
        // Reuse the exact frame projection where the generic owner analysis
        // supplied one. A raw canonical projection remains a checked alias.
        if let Some(frame) = self.frames.and_then(|frames| frames.action(site as usize))
            && let FrameOp::Project {
                source: origin,
                ordinal: framed,
                output,
            } = frame.operation()
            && (origin != source || *output != value || *framed != *ordinal as usize)
        {
            return None;
        }
        Some((*source, *ordinal))
    }
    fn pack_at(&self, site: Site, value: Value) -> Option<&'p [Value]> {
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.action(site)
        else {
            return None;
        };
        (*output == value && matches!(template.primitive(), Primitive::CompositePack(_)))
            .then_some(operands)
    }
    pub(super) fn pack(&self, mut value: Value, mut frontier: Site) -> Option<&'p [Value]> {
        let mut seen = BTreeSet::new();
        while seen.insert(value.get()) {
            let site = self.site(value)?;
            if !self.definition_precedes(site, frontier) {
                return None;
            }
            if let Some(args) = self.pack_at(site, value) {
                return Some(args);
            }
            value = self.facts.unique_identity_copy(value)?;
            frontier = site;
        }
        None
    }
    pub(super) fn path_pack(&self, path: &[Site], value: Value) -> Option<&'p [Value]> {
        let value = self.resolve(path, value);
        let site = self.site(value)?;
        if !path.contains(&site) {
            return None;
        }
        self.pack_at(site, value)
    }
    pub(super) fn resolve(&self, path: &[Site], mut value: Value) -> Value {
        for &site in path.iter().rev() {
            if let Action::Scalar(Scalar::Copy { source, output }) = self.action(site)
                && *output == value
            {
                value = *source;
            }
        }
        value
    }

    // Walk predecessors in one activation. A whole-graph dominator can be
    // stale after a parent backedge. An entry from another scope, a cycle or
    // an alternative that missed every producer invalidates the local fact.
    // Follow a field of a currently available pack through exact transports.
    // Stop at a carried field or other operation that has its own semantics.
    pub(super) fn packed_source(&self, mut value: Value, mut frontier: Site) -> Value {
        let mut seen = BTreeSet::new();
        while seen.insert(value.get()) {
            let Some(site) = self.site(value) else {
                break;
            };
            if !self.definition_precedes(site, frontier) {
                break;
            }
            if let Some(source) = self.facts.unique_identity_copy(value) {
                value = source;
                frontier = site;
                continue;
            }
            let Some((source, ordinal)) = self.data_projection(value) else {
                break;
            };
            let Some(field) = self.pack(source, site).and_then(|args| args.get(ordinal)) else {
                break;
            };
            value = *field;
            frontier = site;
        }
        value
    }

    pub(super) fn data_projection(&self, value: Value) -> Option<(Value, usize)> {
        self.frame_projection(value).or_else(|| {
            self.tuple_projection(value)
                .map(|(source, ordinal)| (source, ordinal as usize))
        })
    }

    pub(super) fn frame_projection(&self, value: Value) -> Option<(Value, usize)> {
        let site = self.site(value)?;
        let frame = self.frames?.action(site as usize)?;
        let FrameOp::Project {
            source,
            ordinal,
            output,
        } = frame.operation()
        else {
            return None;
        };
        (*output == value).then_some((*source, *ordinal))
    }

    /// An unguarded scalar observation has a field ordinal only for
    /// a flat record. Tagged payload offsets must keep their tag guards.
    pub(super) fn scalar_record_field(&self, value: Value) -> Option<(Value, usize)> {
        let (source, offset) = match_blocks::project(self, value)?;
        let schema = self.plan().values().get(source.get() as usize)?.definition().body();
        let mech_core::SchemaBody::Record(fields) = schema else { return None };
        if fields.iter().any(|field| Kind::from_schema_body(&field.schema).is_none()) {
            return None;
        }
        let kind = Kind::from_schema_body(&fields.get(offset)?.schema)?;
        (self.kind(value) == Some(kind)).then_some((source, offset))
    }

    /// A two-arm minimum bounds both operands. Unlike a literal-only cap,
    /// the relation requires the other arm of the same comparison as well.
    pub(super) fn clipped_limit(
        &self,
        value: Value,
        scope: Option<u32>,
        use_site: Site,
    ) -> Option<(Value, u64, Site)> {
        let (guard, predicate, [dynamic, literal]) = self.boolean_selection(value, use_site)?;
        let (compare, args) = self.primitive(predicate, Op::U64Lt)?;
        if args != [dynamic, literal] || !self.current_precedes(&[compare], guard, scope) {
            return None;
        }
        Some((dynamic, self.u64(literal)?, guard))
    }

    /// A value defined by the two outcomes of the same Bool in this visit.
    /// Lowering can retain a second literal test on the first test's fallthrough.
    pub(super) fn boolean_selection(
        &self,
        value: Value,
        use_site: Site,
    ) -> Option<(Site, Value, [Value; 2])> {
        let scope = self.scope(use_site);
        let [a, b] = self.facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        let at = [a.site()?, b.site()?];
        if !self.current_precedes(&at, use_site, scope) {
            return None;
        }
        let inspect = |site| {
            let Action::Scalar(Scalar::Copy { source, output }) = self.action(site) else {
                return None;
            };
            let (guard, edge) = self.parent_branch(site, scope)?;
            let (predicate, no, yes) = self.branch(guard)?;
            (*output == value && (edge == yes || edge == no)).then_some((
                guard,
                predicate,
                edge == yes,
                *source,
            ))
        };
        let a = inspect(at[0])?;
        let b = inspect(at[1])?;
        let [(yes, predicate, _, when_true), (no, reverse, _, when_false)] =
            if a.2 { [a, b] } else { [b, a] };
        if a.2 == b.2 || predicate != reverse {
            return None;
        }
        let (_, yes_fallthrough, _) = self.branch(yes)?;
        let (_, _, no_fallthrough) = self.branch(no)?;
        let first = if yes == no || self.corridor(yes_fallthrough, no, scope) {
            yes
        } else if self.corridor(no_fallthrough, yes, scope) {
            no
        } else {
            return None;
        };
        self.definition_precedes(self.site(predicate)?, first)
            .then_some((first, predicate, [when_true, when_false]))
    }

    /// Require the actual true edge, within the current loop activation.
    /// An instruction in the branch block executes before either edge.
    pub(super) fn true_edge_precedes(&self, branch: Site, site: Site) -> bool {
        self.branch_edge_precedes(branch, true, site)
    }

    pub(super) fn branch_edge_precedes(&self, branch: Site, truth: bool, site: Site) -> bool {
        let Some((_, no, yes)) = self.branch(branch) else { return false };
        let scope = self.scope(branch);
        let selected = if truth { yes } else { no };
        no != yes
            && self.scope(selected) == scope
            && self.scope(site) == scope
            && self.facts.predecessors(selected).ok() == Some(&[branch])
            && !self.backedges.contains(&(branch, selected))
            && self.current_precedes(&[selected], site, scope)
    }

    /// Recover a join when one of its arms has a straight-line path
    /// from the predicate. Validate both incoming definitions at the use.
    pub(super) fn conditional_copies(
        &self,
        value: Value,
        use_site: Site,
    ) -> Option<(Site, Value, [(Value, Site); 2])> {
        let scope = self.scope(use_site);
        let definitions = self.facts.definition_sites(value.get()).ok()?;
        if definitions.len() != 2 {
            return None;
        }
        definitions.iter().find_map(|definition| {
            let (branch, _) = self.parent_branch(definition.site()?, scope)?;
            let (test, _, _) = self.branch(branch)?;
            let (guard, arms) = self.values_selected_by(value, test, use_site)?;
            Some((guard, test, arms))
        })
    }

    /// The two definitions may occur after nested branches in either arm.
    pub(super) fn values_selected_by(
        &self,
        value: Value,
        predicate: Value,
        use_site: Site,
    ) -> Option<(Site, [(Value, Site); 2])> {
        let [a, b] = self.facts.definition_sites(value.get()).ok()? else { return None };
        let [a, b] = [a.site()?, b.site()?];
        let scope = self.scope(use_site);
        if !self.current_precedes(&[a, b], use_site, scope) {
            return None;
        }
        let source = |at| match self.action(at) {
            Action::Scalar(Scalar::Copy { source, output }) if *output == value => Some((*source, at)),
            _ => None,
        };
        for (branch, block) in self.plan().blocks().iter().enumerate() {
            let branch = branch as Site;
            if block.iteration() != scope || !self.branch(branch).is_some_and(|(test, _, _)| test == predicate) {
                continue;
            }
            if self.branch_edge_precedes(branch, true, a) && self.branch_edge_precedes(branch, false, b) {
                return Some((branch, [source(a)?, source(b)?]));
            }
            if self.branch_edge_precedes(branch, true, b) && self.branch_edge_precedes(branch, false, a) {
                return Some((branch, [source(b)?, source(a)?]));
            }
        }
        None
    }

    pub(super) fn definition_precedes(&self, definition: Site, use_site: Site) -> bool {
        // A selector often has several possible guards. They ask the
        // same availability question at each step of the affine address.
        // Cache only the exact sites in this immutable plan and activation.
        let key = (definition, use_site);
        if let Some(&known) = self.local_definitions.borrow().get(&key) {
            return known;
        }
        let available = self.current_precedes(&[definition], use_site, self.scope(use_site));
        self.local_definitions.borrow_mut().insert(key, available);
        available
    }

    fn parent_branch(&self, mut site: Site, scope: Option<u32>) -> Option<(Site, Site)> {
        let mut seen = BTreeSet::new();
        while self.scope(site) == scope && seen.insert(site) {
            let &[predecessor] = self.facts.predecessors(site).ok()? else {
                return None;
            };
            if self.scope(predecessor) != scope {
                return None;
            }
            if self.branch(predecessor).is_some() {
                return Some((predecessor, site));
            }
            if self.term(predecessor) != Term::Scalar(Branch::Jump(site)) {
                break;
            }
            site = predecessor;
        }
        None
    }

    pub(super) fn current_precedes(&self, producers: &[Site], frontier: Site, scope: Option<u32>) -> bool {
        let mut states = BTreeMap::new();
        let mut pending = vec![(frontier, false)];
        while let Some((site, after)) = pending.pop() {
            if producers.contains(&site) {
                continue;
            }
            if after {
                states.insert(site, true);
                continue;
            }
            if let Some(&done) = states.get(&site) {
                if !done {
                    return false;
                }
                continue;
            }
            let Ok(preds) = self.facts.predecessors(site) else {
                return false;
            };
            if !self.facts.lexical_ancestor(scope, self.scope(site)) || preds.is_empty() {
                return false;
            }
            if !preds.iter().copied().any(|p| {
                self.facts.is_reachable(p) == Ok(true) && !self.backedges.contains(&(p, site))
            }) {
                return false;
            }
            states.insert(site, false);
            pending.push((site, true));
            pending.extend(
                preds
                    .iter()
                    .copied()
                    .filter(|&p| {
                        self.facts.is_reachable(p) == Ok(true)
                            && !self.backedges.contains(&(p, site))
                    })
                    .map(|p| (p, false)),
            );
        }
        true
    }
    pub(super) fn upper_cap(&self, value: Value, scope: Option<u32>, init: Site) -> Option<u64> {
        if let Some(bound) = self.u64(value) {
            return Some(bound);
        }
        self.clamped_cap(value, scope, init)
            .or_else(|| self.guarded_cap(value, scope, init))
    }

    fn clamped_cap(&self, value: Value, scope: Option<u32>, init: Site) -> Option<u64> {
        let [a, b] = self.facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        let [mut a, mut b] = [a.site()?, b.site()?];
        let copy = |site| match self.action(site) {
            Action::Scalar(Scalar::Copy { source, output }) if *output == value => Some(*source),
            _ => None,
        };
        if self.u64(copy(a)?).is_none() {
            std::mem::swap(&mut a, &mut b);
        }
        let constant = copy(a)?;
        let bound = self.u64(constant)?;
        let other = copy(b)?;
        if !self.current_precedes(&[a, b], init, scope) {
            return None;
        }
        let mut next = b;
        let mut seen = BTreeSet::new();
        while seen.insert(next) && self.scope(next) == scope {
            let &[pred] = self.facts.predecessors(next).ok()? else {
                return None;
            };
            if let Some((predicate, _, yes)) = self.branch(pred) {
                let (test, operands) = self.primitive(predicate, Op::U64Lt)?;
                return (yes == next
                    && operands == [other, constant]
                    && self.current_precedes(&[test], pred, scope))
                .then_some(bound);
            }
            if self.term(pred) != Term::Scalar(Branch::Jump(next)) {
                break;
            }
            next = pred;
        }
        None
    }

    fn guarded_cap(&self, value: Value, scope: Option<u32>, init: Site) -> Option<u64> {
        if self.facts.definition_sites(value.get()).ok()?.len() != 1 {
            return None;
        }
        self.plan()
            .blocks()
            .iter()
            .enumerate()
            .filter_map(|(site, _)| {
                let site = site as Site;
                if self.scope(site) != scope {
                    return None;
                }
                let (condition, no, yes) = self.branch(site)?;
                let test = self.site(condition)?;
                let Action::Scalar(Scalar::Primitive { op, operands, .. }) = self.action(test)
                else {
                    return None;
                };
                let &[variable, limit] = operands.as_ref() else {
                    return None;
                };
                if variable != value {
                    return None;
                }
                let bound = self.u64(limit)?;
                let (edge, bound) = match op {
                    Op::U64Lt => (yes, bound.checked_sub(1)?),
                    Op::U64Ge => (no, bound.checked_sub(1)?),
                    Op::U64Le => (yes, bound),
                    Op::U64Gt => (no, bound),
                    _ => return None,
                };
                if self.facts.predecessors(edge).ok()? != [site]
                    || !self.definition_precedes(test, site)
                    || !self.current_precedes(&[edge], init, scope)
                {
                    return None;
                }
                Some(bound)
            })
            .min()
    }

    fn corridor(&self, mut site: Site, end: Site, scope: Option<u32>) -> bool {
        let mut visited = BTreeSet::new();
        while site != end {
            if self.scope(site) != scope || !visited.insert(site) {
                return false;
            }
            let Term::Scalar(Branch::Jump(next)) = self.term(site) else {
                return false;
            };
            if !matches!(
                self.action(site),
                Action::Scalar(Scalar::None)
                    | Action::CollectionBegin { .. }
                    | Action::PrepareU64Range { .. }
            ) {
                return false;
            }
            site = next;
        }
        true
    }
    pub(super) fn initializer(&self, seed: Value, tail: &Tail) -> Result<Initializer, Missing> {
        self.zero_initializer(seed, tail, CompactPortKind::U8)
    }

    pub(super) fn row_source(&self, seed: Value, tail: &Tail) -> Option<(Value, Site)> {
        self.row_input(seed, tail.initialize(), tail.parent())
    }

    /// A matrix view may forget the row extent at recursive entry or at a
    /// branch join. Require the same elements, independent open turn axes
    /// and a definition on this path. The caller must establish the input
    /// before the returned frontier and account for the view separately.
    pub(super) fn row_input(
        &self,
        seed: Value,
        at: Site,
        scope: Option<u32>,
    ) -> Option<(Value, Site)> {
        Some(match self.site(seed) {
            Some(site)
                if let Action::LibraryCall {
                    template,
                    operands,
                    output,
                } = self.action(site)
                    && template.primitive() == Primitive::MatrixConversion =>
            {
                use mech_core::{DimensionExpr as D, SchemaBody as Body};
                let [input] = operands.as_ref() else {
                    return None;
                };
                let from = self.plan().values()[input.get() as usize].definition();
                let to = self.plan().values()[seed.get() as usize].definition();
                let (
                    Body::Matrix {
                        element: a,
                        dimensions: rows,
                    },
                    Body::Matrix {
                        element: b,
                        dimensions: open,
                    },
                ) = (from.body(), to.body())
                else {
                    return None;
                };
                if *output != seed
                    || a != b
                    || !matches!(rows.as_ref(), [D::Constant(1), _])
                    || !matches!(open.as_ref(), [D::Parameter(m), D::Parameter(n)] if m != n)
                    || to.dimension_parameters().len() != 2
                    || !to.dimension_parameters().iter().all(|dim| {
                        dim.lifetime() == mech_core::DimensionLifetime::Turn
                            && dim.lower_bound() == &D::Constant(0)
                            && dim.upper_bound().is_none()
                    })
                    || template.inputs() != std::slice::from_ref(from)
                    || template.output() != to
                    || self.scope(site) != scope
                    || !self.current_precedes(&[site], at, scope)
                {
                    return None;
                }
                (*input, site)
            }
            _ => (seed, at),
        })
    }

    pub(super) fn zero_initializer(
        &self,
        seed: Value,
        tail: &Tail,
        kind: CompactPortKind,
    ) -> Result<Initializer, Missing> {
        let bad = (
            tail.initialize(),
            "checked byte-table seed must be a fresh zero row of known initialized length",
        );
        let (source, frontier) = self.row_source(seed, tail).ok_or(bad)?;
        let (id, builder) = self
            .plan()
            .collections()
            .iter()
            .enumerate()
            .find(|(_, builder)| builder.output() == source)
            .ok_or(bad)?;
        let [cursor] = builder.generators() else {
            return Err(bad);
        };
        let Loop::Collection(cursor) = &self.plan().iterations()[*cursor as usize] else {
            return Err(bad);
        };
        let Source::U64Range(range) = cursor.source() else {
            return Err(bad);
        };
        let last = self.u64(range.operands()[1]).ok_or(bad)?;
        let mut proof = self
            .zero_row(id, kind, tail.parent(), frontier, last)
            .ok_or(bad)?;
        proof.open_row = (frontier != tail.initialize()).then_some(frontier);
        Ok(proof)
    }

    pub(super) fn zero_row(
        &self,
        id: usize,
        kind: CompactPortKind,
        scope: Option<u32>,
        use_site: Site,
        last: u64,
    ) -> Option<Initializer> {
        let plan = self.plan();
        let builder = plan.collections().get(id)?;
        let &[id_of_cursor] = builder.generators() else { return None };
        let Loop::Collection(cursor) = &plan.iterations()[id_of_cursor as usize] else {
            return None;
        };
        let Source::U64Range(range) = cursor.source() else { return None };
        let end = range.operands()[1];
        self.bounded_zero_row(id, kind, scope, use_site, end, last)
    }

    /// One materialized element per visit. Element computation, including
    /// all nested reads and calls, remains subject to normal action coverage.
    pub(super) fn unfiltered_length(&self, index: usize) -> Option<u64> {
        let plan = self.plan();
        let builder = plan.collections().get(index)?;
        let &[id] = builder.generators() else { return None };
        let Loop::Collection(cursor) = &plan.iterations()[id as usize] else { return None };
        let Source::U64Range(range) = cursor.source() else { return None };
        let progress = CollectionProgress::derive(self.facts, id).ok()?;
        let [start, end] = *range.operands();
        let length = self.u64(end)?.checked_sub(self.u64(start)?)?.checked_add(1)?;
        let parent = builder.parent();
        if cursor.parent() != parent
            || range.template().primitive() != Primitive::RangeInclusive
            || length > crate::native_artifact::program::prepare::collection_progress::range_maximum()
            || !self.corridor(builder.begin(), range.prepare(), parent)
            || !self.corridor(range.prepare(), progress.initialize, parent)
            || !self.current_precedes(&[builder.begin()], progress.initialize, parent)
            || self.facts.predecessors(progress.exit).ok() != Some(&[progress.header])
            || !self.corridor(progress.exit, builder.finish(), parent)
            || !self.current_precedes(&[progress.exit], builder.finish(), parent)
            || self.scope(builder.push()) != Some(id)
            || !self.current_precedes(&[progress.body], builder.push(), Some(id))
            || !self.current_precedes(&[builder.push()], progress.latch, Some(id))
        {
            return None;
        }
        Some(length)
    }

    /// Validate the builder and actual range/filter identity under a proved cap.
    pub(super) fn bounded_zero_row(
        &self,
        id: usize,
        kind: CompactPortKind,
        scope: Option<u32>,
        use_site: Site,
        limit: Value,
        last: u64,
    ) -> Option<Initializer> {
        let plan = self.plan();
        let builder = plan.collections().get(id)?;
        let &[id_of_cursor] = builder.generators() else { return None };
        let Loop::Collection(cursor) = &plan.iterations()[id_of_cursor as usize] else {
            return None;
        };
        let Source::U64Range(range) = cursor.source() else { return None };
        let progress = CollectionProgress::derive(self.facts, id_of_cursor).ok()?;
        let [start, end] = *range.operands();
        if end != limit {
            return None;
        }
        let visits = last.checked_add(1)?;
        if self.u64(start) != Some(0)
            || range.template().primitive() != Primitive::RangeInclusive
            || visits
                > crate::native_artifact::program::prepare::collection_progress::range_maximum()
            || builder.parent() != scope
            || cursor.parent() != scope
            || collection::verify_builder(plan, id as u32).ok() != Some(kind)
            || !self.corridor(builder.begin(), range.prepare(), scope)
            || !self.corridor(range.prepare(), progress.initialize, scope)
            || self.facts.predecessors(progress.exit).ok() != Some(&[progress.header])
            || !self.current_precedes(&[builder.begin()], progress.initialize, scope)
            || !self.corridor(progress.exit, builder.finish(), scope)
            || !self.current_precedes(&[progress.exit], builder.finish(), scope)
            || !self.current_precedes(&[builder.finish()], use_site, scope)
        {
            return None;
        }
        let Action::CollectionPush { value, .. } = self.action(builder.push()) else {
            return None;
        };
        if !matches!(
            (kind, self.literals.get(&value.get())),
            (CompactPortKind::U8, Some(ValueData::U8(0))) |
            (CompactPortKind::U16Row, Some(ValueData::U16(0))) |
            (CompactPortKind::U32Row, Some(ValueData::U32(0))) |
            (CompactPortKind::U64Row, Some(ValueData::U64(0)))
        ) {
            return None;
        }
        let element = cursor.element()?;
        let mut yields = visits;
        let mut filter_sites = [0_usize; 2];
        for (path, emit) in [true, false].into_iter().enumerate() {
            let mut visited = BTreeSet::new();
            let mut site = progress.body;
            let mut saw_test = false;
            let mut saw_push = false;
            while site != progress.latch {
                if self.scope(site) != Some(id_of_cursor) || !visited.insert(site) {
                    return None;
                }
                match self.action(site) {
                    Action::CollectionElement { .. } if site == progress.body => {}
                    Action::CollectionPush { .. }
                        if site == builder.push() && emit && !saw_push =>
                    {
                        saw_push = true;
                    }
                    Action::Scalar(Scalar::None | Scalar::Primitive { op: Op::U64Lt, .. }) => {}
                    _ => return None,
                }
                if let Term::Scalar(Branch::Jump(next)) = self.term(site) {
                    site = next;
                } else {
                    let (test, no, yes) = self.branch(site)?;
                    let (comparison, args) = self.primitive(test, Op::U64Lt)?;
                    if args != [element, end] || !visited.contains(&comparison) {
                        return None;
                    }
                    saw_test = true;
                    filter_sites[path] += 1;
                    site = if emit { yes } else { no };
                }
            }
            if saw_push != emit || (!emit && !saw_test) {
                return None;
            }
            if !saw_test {
                break;
            }
            yields = last;
        }
        Some(Initializer {
            collection: id as u32,
            cursor: id_of_cursor,
            begin: builder.begin(),
            header: progress.header,
            push: builder.push(),
            finish: builder.finish(),
            open_row: None,
            visits,
            yields,
            filter_sites,
            maximum_copy_bytes_per_push: yields.checked_mul(kind.element_bytes()?)?,
        })
    }

    pub(super) fn rank_guard(&self, id: u32, tail: &Tail) -> Option<(Value, Value)> {
        let mut site = tail.body();
        let mut seen = BTreeSet::new();
        while self.scope(site) == Some(id) && seen.insert(site) {
            if let Term::Scalar(Branch::Jump(next)) = self.term(site) {
                site = next;
            } else {
                break;
            }
        }
        let (test, _, _) = self.branch(site)?;
        let (cmp, args) = self.primitive(test, Op::U64Lt)?;
        let &[index, cap] = args else {
            return None;
        };
        if self.lane(tail.carrier(), index).is_none()
            || (self.lane(tail.carrier(), cap).is_none() && self.u64(cap).is_none())
            || !seen.contains(&cmp)
        {
            return None;
        }
        Some((index, cap))
    }

    pub(super) fn tail_geometry(&self, id: u32, tail: &Tail) -> Option<()> {
        let jump_to = |end| Term::Scalar(Branch::Jump(end));
        let preds = self
            .facts
            .predecessors(tail.header())
            .ok()?;
        if preds.len() != 2
            || !preds.contains(&tail.initialize())
            || !preds.contains(&tail.latch())
            || self.term(tail.initialize()) != jump_to(tail.header())
            || self.term(tail.header())
                != (Term::TailHeader {
                    iteration: id,
                    body: tail.body(),
                })
            || self.term(tail.latch()) != jump_to(tail.header())
            || self.term(tail.finish()) != jump_to(tail.exit())
            || !matches!(self.action(tail.initialize()), Action::Initialize { iteration } if *iteration == id)
            || !matches!(self.action(tail.latch()), Action::Latch { iteration } if *iteration == id)
        {
            return None;
        }
        Some(())
    }

    pub(super) fn tail_paths(
        &self,
        id: u32,
        tail: &Tail,
        write: Option<Site>,
    ) -> Result<Paths, Missing> {
        let bad = (tail.header(), PROGRESS);
        self.tail_geometry(id, tail).ok_or(bad)?;
        let (index, cap) = self.rank_guard(id, tail).ok_or(bad)?;
        let mut branches = BTreeSet::new();
        let mut read_test = None;
        let mut visit = |active, readable| {
            let mut site = tail.body();
            let mut path = Vec::new();
            let mut seen = BTreeSet::new();
            let stop = if active { tail.latch() } else { tail.finish() };
            let mut guarded = false;
            while site != stop {
                if self.scope(site) != Some(id) || !seen.insert(site) {
                    return Err((site, PROGRESS));
                }
                path.push(site);
                match self.action(site) {
                    Action::Scalar(
                        Scalar::None
                        | Scalar::Copy { .. }
                        | Scalar::Primitive {
                            op: Op::U64Lt | Op::U64Add | Op::U8ToU64,
                            ..
                        },
                    ) => {}
                    Action::Structural { source, .. } if *source == tail.carrier() => {}
                    Action::LibraryCall { template, .. }
                        if matches!(
                            template.primitive(),
                            Primitive::SequenceLength
                                | Primitive::MatrixScalarAccess
                                | Primitive::CompositePack(_)
                        ) => {}
                    Action::LibraryCall { template, .. }
                        if template.primitive() == Primitive::MatrixIndexedReplace =>
                    {
                        if !active || write != Some(site) {
                            return Err((
                                site,
                                "indexed replacement is outside the certified active write",
                            ));
                        }
                    }
                    _ => return Err((site, OWNER)),
                }
                if let Term::Scalar(Branch::Jump(next)) = self.term(site) {
                    site = next;
                } else {
                    let (test, no, yes) = self.branch(site).ok_or((site, PROGRESS))?;
                    let (cmp, args) = self.primitive(test, Op::U64Lt).ok_or((site, PROGRESS))?;
                    if !seen.contains(&cmp) {
                        return Err((site, PROGRESS));
                    }
                    let truth = if args == [index, cap] {
                        branches.insert(site);
                        guarded = true;
                        active
                    } else {
                        if !active || read_test.replace(test).is_some_and(|old| old != test) {
                            return Err((site, READ));
                        }
                        readable
                    };
                    site = if truth { yes } else { no };
                }
            }
            if !guarded {
                return Err(bad);
            }
            Ok(path)
        };
        let terminal = visit(false, false)?;
        if terminal != visit(false, true)? {
            return Err((tail.finish(), PROGRESS));
        }
        let active = [visit(true, true)?, visit(true, false)?];
        if write.is_some() && read_test.is_none() {
            return Err((tail.header(), READ));
        }
        Ok(Paths {
            rank: (index, cap),
            terminal,
            active,
            branches,
            read_test,
        })
    }

    pub(super) fn before<'q>(&self, path: &'q [Site], site: Site) -> Option<&'q [Site]> {
        Some(&path[..path.iter().position(|&s| s == site)?])
    }

    pub(super) fn library_in(
        &self,
        path: &[Site],
        value: Value,
        op: Primitive,
    ) -> Option<(Site, &'p [Value])> {
        let site = self.site(value)?;
        let Action::LibraryCall {
            template,
            operands,
            output,
        } = self.action(site)
        else {
            return None;
        };
        (*output == value && template.primitive() == op && path.contains(&site))
            .then_some((site, operands.as_ref()))
    }

    pub(super) fn read_and_fallback(
        &self,
        read: &[Site],
        fallback: &[Site],
        test: Value,
        rank: Value,
        write: Site,
        selector: Value,
    ) -> Result<(Value, Value, Site), Missing> {
        let bad = (write, READ);
        let read = self.before(read, write).ok_or(bad)?;
        let fallback = self.before(fallback, write).ok_or(bad)?;
        let (selector_site, args) = self.scalar_in(read, selector, Op::U64Add).ok_or(bad)?;
        let &[a, b] = args else { return Err(bad) };
        let selected_byte = if self.u64(b) == Some(1) {
            a
        } else if self.u64(a) == Some(1) {
            b
        } else {
            return Err(bad);
        };
        let read = self.before(read, selector_site).ok_or(bad)?;
        let fallback = self.before(fallback, selector_site).ok_or(bad)?;
        let (input, offset, read_site) =
            self.guarded_byte(read, fallback, test, selected_byte, selected_byte, bad)?;
        let read_before_access = self.before(read, read_site).ok_or(bad)?;
        let (offset_add, &[a, b]) = self
            .scalar_in(read_before_access, offset, Op::U64Add)
            .ok_or(bad)?
        else {
            return Err(bad);
        };
        if !fallback.contains(&offset_add) {
            return Err(bad);
        }
        let start = if a == rank {
            b
        } else if b == rank {
            a
        } else {
            return Err(bad);
        };
        Ok((input, start, offset_add))
    }

    pub(super) fn guarded_byte(
        &self,
        read: &[Site],
        fallback: &[Site],
        test: Value,
        read_value: Value,
        fallback_value: Value,
        bad: Missing,
    ) -> Result<(Value, Value, Site), Missing> {
        let widened = self.resolve(read, read_value);
        let zero = self.resolve(fallback, fallback_value);
        if self.u64(zero) != Some(0) {
            return Err(bad);
        }
        let (input, offset, read_site) = self.byte_read(read, widened).ok_or(bad)?;
        let read_before_access = self.before(read, read_site).ok_or(bad)?;
        let (cmp, &[guarded_offset, len]) = self
            .scalar_in(read_before_access, test, Op::U64Lt)
            .ok_or(bad)?
        else {
            return Err(bad);
        };
        if guarded_offset != offset {
            return Err(bad);
        }
        let guard_before_access = read_before_access.iter().any(|&site| {
            self.branch(site).is_some_and(|(predicate, _, yes)| {
                predicate == test
                    && read
                        .iter()
                        .position(|&s| s == site)
                        .and_then(|p| read.get(p + 1))
                        == Some(&yes)
            })
        });
        let fallback_guard = fallback.iter().any(|&site| {
            self.branch(site).is_some_and(|(predicate, no, _)| {
                predicate == test
                    && fallback
                        .iter()
                        .position(|&s| s == site)
                        .and_then(|p| fallback.get(p + 1))
                        == Some(&no)
            })
        });
        if !guard_before_access || !fallback_guard {
            return Err(bad);
        }
        let before_cmp = self.before(read_before_access, cmp).ok_or(bad)?;
        let (_, len_args) = self
            .library_in(before_cmp, len, Primitive::SequenceLength)
            .ok_or(bad)?;
        if len_args != [input] || !fallback.contains(&cmp) {
            return Err(bad);
        }
        Ok((input, offset, read_site))
    }

    pub(super) fn only_row_effects(
        &self,
        id: u32,
        reads: &BTreeSet<Site>,
        writes: &BTreeSet<Site>,
        active: Option<Site>,
    ) -> bool {
        self
            .plan()
            .blocks()
            .iter()
            .enumerate()
            .all(|(site, block)| {
                let site = site as Site;
                if block.iteration() != Some(id) || self.facts.is_reachable(site) != Ok(true) {
                    return true;
                }
                let Action::LibraryCall { template, .. } = block.action() else {
                    return true;
                };
                let accounted = match template.primitive() {
                    Primitive::MatrixScalarAccess => reads.contains(&site),
                    Primitive::MatrixIndexedReplace => writes.contains(&site),
                    _ => return true,
                };
                accounted && active.is_none_or(|fork| self.true_edge_precedes(fork, site))
            })
    }

    pub(super) fn guarded_u32(&self, value: Value, use_site: Site) -> Option<(Value, Value, Site)> {
        self.guarded_integer(value, use_site, Kind::U32)
    }

    /// An exact unsigned widening may sit inside the selected arm or
    /// after the join. In either case the untaken read must contribute
    /// zero at the width of the join. Keep the actual arm and use site.
    pub(super) fn guarded_widening(
        &self,
        value: Value,
        guard: Value,
        at: Site,
        kind: Kind,
    ) -> Option<(Site, Value, Site)> {
        let op = match kind {
            Kind::U8 => Op::U8ToU64,
            Kind::U32 => Op::U32ToU64,
            _ => return None,
        };
        let widen = |value, at| {
            let (site, &[word]) = self.primitive(value, op)? else {
                return None;
            };
            self.definition_precedes(site, at).then_some((word, site))
        };
        if let Some((word, site)) = widen(value, at) {
            let (branch, [(live, before), (terminal, _)]) =
                self.values_selected_by(word, guard, site)?;
            self.zero_integer(terminal, kind)
                .then_some((branch, live, before))
        } else {
            let (branch, [(live, before), (terminal, _)]) =
                self.values_selected_by(value, guard, at)?;
            let (word, site) = widen(live, before)?;
            self.zero_integer(terminal, Kind::U64)
                .then_some((branch, word, site))
        }
    }

    fn zero_integer(&self, value: Value, kind: Kind) -> bool {
        match kind {
            Kind::U8 => self.is_zero_u8(value),
            Kind::U32 => self.is_zero_u32(value),
            Kind::U64 => self.u64(value) == Some(0),
            _ => false,
        }
    }

    /// Both the loop guard and the bounds guard must dominate the
    /// selected read. Widening may occur on either side of the join.
    pub(super) fn active_integer(
        &self,
        value: Value,
        guard: Value,
        at: Site,
        kind: Kind,
    ) -> Option<(Value, Value, Site)> {
        let (branch, word, site) = self.guarded_widening(value, guard, at, kind)?;
        let (row, rank, read) = self.guarded_integer(word, site, kind)?;
        self.true_edge_precedes(branch, read)
            .then_some((row, rank, read))
    }

    /// The guard and physical selector address the same initialized row.
    pub(super) fn guarded_integer(
        &self,
        value: Value,
        use_site: Site,
        kind: Kind,
    ) -> Option<(Value, Value, Site)> {
        let value = self.packed_source(value, use_site);
        let (guard, predicate, [word, zero]) = self.boolean_selection(value, use_site)?;
        if !self.zero_integer(zero, kind) || self.kind(word) != Some(kind) {
            return None;
        }
        let (compare, &[ordinal, length]) = self.primitive(predicate, Op::U64Lt)? else {
            return None;
        };
        let read = self.site(word)?;
        let length_site = self.site(length)?;
        let Action::LibraryCall { template, operands, output } = self.action(length_site) else {
            return None;
        };
        let &[row] = operands.as_ref() else { return None };
        if template.primitive() != Primitive::SequenceLength || *output != length {
            return None;
        }
        let Action::LibraryCall { template, operands, output } = self.action(read) else {
            return None;
        };
        let &[read_row, selector] = operands.as_ref() else { return None };
        let (at, args) = self.primitive(selector, Op::U64WrappingAdd)
            .or_else(|| self.primitive(selector, Op::U64Add))?;
        (template.primitive() == Primitive::MatrixScalarAccess
            && *output == word
            && read_row == row
            && self.plus_one(args, ordinal)
            && self.definition_precedes(at, read)
            && self.definition_precedes(length_site, compare)
            && self.definition_precedes(compare, guard)
            && self.true_edge_precedes(guard, read))
            .then(|| (self.packed_source(row, length_site), self.packed_source(ordinal, compare), read))
    }

    pub(super) fn byte_read(&self, path: &[Site], widened: Value) -> Option<(Value, Value, Site)> {
        let (widen, &[byte]) = self.scalar_in(path, widened, Op::U8ToU64)? else {
            return None;
        };
        if self.kind(byte) != Some(Kind::U8) {
            return None;
        }
        let (site, &[input, one_based]) = self.library_in(
            self.before(path, widen)?,
            byte,
            Primitive::MatrixScalarAccess,
        )?
        else {
            return None;
        };
        let (_, &[offset, unit]) =
            self.scalar_in(self.before(path, site)?, one_based, Op::U64Add)?
        else {
            return None;
        };
        if self.u64(unit) == Some(1) {
            Some((input, offset, site))
        } else if self.u64(offset) == Some(1) {
            Some((input, unit, site))
        } else {
            None
        }
    }

    pub(super) fn borrowed_row(&self, row: Value, frontier: Site) -> Option<Value> {
        self.row_origin(row, frontier, |row, _| {
            self.plan().inputs().iter().any(|port| {
                port.value() == row && admission::bytes(port.ty().definition().body())
            })
        })
    }

    pub(super) fn row_origin(
        &self,
        mut row: Value,
        mut frontier: Site,
        mut known: impl FnMut(Value, Site) -> bool,
    ) -> Option<Value> {
        let mut seen = BTreeSet::new();
        while seen.insert(row.get()) {
            if known(row, frontier) {
                return Some(row);
            }
            let definition = self.site(row)?;
            let scope = self.scope(frontier);
            if !self.current_precedes(&[definition], frontier, scope) {
                return None;
            }
            if let Some(source) = self.facts.unique_identity_copy(row) {
                row = source;
                frontier = definition;
                continue;
            }
            let (input, before) = self.row_input(row, frontier, scope)?;
            if input != row {
                row = input;
                frontier = before;
                continue;
            }
            let Loop::Tail(parent) = &self.plan().iterations()[scope? as usize] else {
                return None;
            };
            let lane = self.lane(parent.carrier(), row)? as usize;
            let mut next = *self.pack(parent.next(), parent.latch())?.get(lane)?;
            let mut before = parent.latch();
            let mut copies = BTreeSet::new();
            while next != row {
                if !copies.insert(next.get()) {
                    return None;
                }
                let site = self.site(next)?;
                if !self.current_precedes(&[site], before, scope) {
                    return None;
                }
                next = self.facts.unique_identity_copy(next)?;
                before = site;
            }
            row = *self.pack(parent.seed(), parent.initialize())?.get(lane)?;
            frontier = parent.initialize();
        }
        None
    }

    // Identity is established at entry, and then inductively at the unique
    // backedge. A definition skipped on any path is not available as a proof.
    pub(super) fn identity_before(
        &self,
        mut value: Value,
        mut frontier: Site,
        stop: Option<Value>,
    ) -> (Value, Site) {
        while Some(value) != stop
            && let Some(source) = self.facts.unique_identity_copy(value)
        {
            let Some(site) = self.site(value) else { break };
            if site == frontier || !self.current_precedes(&[site], frontier, self.scope(frontier)) {
                break;
            }
            (value, frontier) = (source, site);
        }
        (value, frontier)
    }

    pub(super) fn seed_matches(
        &self,
        tail: &Tail,
        value: Value,
        expected: Value,
        exit: Site,
    ) -> bool {
        let (pack, _) = self.identity_before(tail.seed(), tail.initialize(), None);
        let Some(site) = self.site(pack) else {
            return false;
        };
        let (source, frontier) = self.identity_before(value, site, Some(expected));
        source == expected && self.current_precedes(&[exit], frontier, self.scope(frontier))
    }

    pub(super) fn same_row(&self, carrier: Value, lane: u32, value: Value, use_site: Site) -> bool {
        let (row, frontier) = self.identity_before(value, use_site, None);
        self.lane(carrier, row) == Some(lane)
            && self.site(row).is_some_and(|definition| {
                definition != frontier
                    && self.current_precedes(&[definition], frontier, self.scope(frontier))
            })
    }

    pub(super) fn invariant_lane(&self, tail: &Tail, lane: u32) -> bool {
        let [init, latch] = [tail.initialize(), tail.latch()];
        if !self
            .facts
            .predecessors(tail.header())
            .is_ok_and(|p| p.len() == 2 && p.contains(&init) && p.contains(&latch))
            || !matches!(self.action(latch), Action::Latch { iteration } if Some(*iteration) == self.scope(tail.header()))
        {
            return false;
        }
        let (next, _) = self.identity_before(tail.next(), latch, None);
        self.site(next).is_some_and(|site| {
            self.pack(tail.next(), latch)
                .and_then(|args| args.get(lane as usize))
                .is_some_and(|&value| self.same_row(tail.carrier(), lane, value, site))
        })
    }

    pub(super) fn attributed_reads(
        &self,
        tail: &Tail,
        result: Value,
        exit: Site,
        candidates: &[Site],
    ) -> Option<BTreeSet<Site>> {
        let seed = self.pack(tail.seed(), tail.initialize())?;
        let mut consumes = false;
        let mut reads = BTreeSet::new();
        for (lane, &value) in seed.iter().enumerate() {
            if !self.seed_matches(tail, value, result, exit) {
                continue;
            }
            consumes = true;
            let lane = lane as u32;
            if !self.invariant_lane(tail, lane) {
                continue;
            }
            reads.extend(candidates.iter().copied().filter(|&site| {
                matches!(self.action(site), Action::LibraryCall { operands, .. }
                    if operands.first().is_some_and(|&row| self.same_row(tail.carrier(), lane, row, site)))
            }));
        }
        consumes.then_some(reads)
    }

    pub(super) fn first_uses(&self, result: Value, exit: Site) -> BTreeSet<Site> {
        let reads: BTreeSet<_> = self
            .facts
            .read_roles(result)
            .unwrap_or_default()
            .iter()
            .filter_map(|r| match *r {
                Read::Action(site) | Read::Terminator(site) if site != exit => Some(site),
                Read::LoopSeed(id) => {
                    Some(self.plan().iterations()[id as usize].as_ref().initialize())
                }
                _ => None,
            })
            .collect();
        let mut result = BTreeSet::new();
        let mut seen = BTreeSet::from([exit]);
        let mut pending: Vec<_> = self
            .facts
            .successors(exit)
            .into_iter()
            .flatten()
            .flatten()
            .collect();
        while let Some(site) = pending.pop() {
            if !seen.insert(site) {
                continue;
            }
            if reads.contains(&site) {
                result.insert(site);
            } else {
                pending.extend(
                    self.facts
                        .successors(site)
                        .into_iter()
                        .flatten()
                        .flatten()
                        .filter(|&next| !self.backedges.contains(&(site, next))),
                );
            }
        }
        result
    }
}

/// Follow one activation with consistent decisions for repeated lowered
/// literal tests of the same predicate. This shape has at most four distinct
/// decisions. Reaching another branch or a cycle withdraws the certificate.
pub(super) fn paths(
    shape: &Shape<'_, '_>,
    id: u32,
    tail: &Tail,
    truths: BTreeMap<u32, bool>,
    stop: u32,
    reason: &'static str,
) -> Result<Vec<Vec<u32>>, Missing> {
    let mut done = Vec::new();
    let mut pending = vec![(tail.body(), Vec::new(), truths)];
    while let Some((mut site, mut path, mut truths)) = pending.pop() {
        loop {
            if site == stop {
                done.push(path);
                break;
            }
            if shape.scope(site) != Some(id) || path.contains(&site) {
                return Err((site, reason));
            }
            path.push(site);
            if let Term::Scalar(Branch::Jump(next)) = shape.term(site) {
                site = next;
                continue;
            }
            let (predicate, no, yes) = shape.branch(site).ok_or((site, reason))?;
            let predicate = shape.resolve(&path, predicate);
            if let Some(truth) = truths
                .get(&predicate.get())
                .copied()
                .or_else(|| shape.boolean(predicate))
            {
                site = if truth { yes } else { no };
                continue;
            }
            if truths.len() == 4 || !path.contains(&shape.site(predicate).ok_or((site, reason))?) {
                return Err((site, reason));
            }
            truths.insert(predicate.get(), false);
            pending.push((no, path.clone(), truths.clone()));
            truths.insert(predicate.get(), true);
            site = yes;
        }
    }
    Ok(done)
}
