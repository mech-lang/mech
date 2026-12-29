//! Current-visit definition proof for structurally owned counted loops.
//! Backedges are validated only through a declared loop. Each lexical body is
//! checked once as an acyclic graph, beginning with ancestors plus its carrier;
//! previous-visit body locals are never part of that initial definition set.
#[cfg(all(feature = "map_ops", feature = "convert"))]
use super::NativeScalarValue;
use super::{
    NativeControlLoopRef as Loop, NativeIterationAction as Action, NativeIterationArtifactPlan,
    NativeIterationTerminator as Terminator, NativeIterationValueScope as Scope,
    NativeMatchAction as Scalar, NativeMatchTerminator as Term, NativeMatchValue as Value,
    NativeScalarKind,
};
use std::collections::VecDeque;
#[path = "definition_set.rs"]
mod definitions;
use definitions::DefinitionSet;
#[path = "scope_graph.rs"]
mod scope_graph;

pub(crate) trait ControlType: Eq {
    fn scalar_kind(&self) -> Option<NativeScalarKind>;
    fn is_bool(&self) -> bool {
        self.scalar_kind() == Some(NativeScalarKind::Bool)
    }
    fn definition(&self) -> Option<&mech_core::Schema> {
        None
    }
}
impl ControlType for super::NativeScalarType {
    fn scalar_kind(&self) -> Option<NativeScalarKind> {
        Some(self.kind())
    }
}
impl ControlType for super::NativeProgramType {
    fn scalar_kind(&self) -> Option<NativeScalarKind> {
        super::NativeProgramType::scalar_kind(self)
    }
    fn definition(&self) -> Option<&mech_core::Schema> {
        Some(self.definition())
    }
}

/// One definition/ownership analysis for both legacy scalar and mixed-value
/// compiler views. Neither implementation evaluates values or chooses control.
pub(crate) trait ControlPlan {
    type Type: ControlType;
    fn values(&self) -> &[Self::Type];
    fn blocks(&self) -> &[super::NativeIterationBlock];
    fn iteration_count(&self) -> usize;
    fn iteration(&self, index: usize) -> Loop<'_>;
    fn collections(&self) -> &[super::NativeProgramCollection];
    fn block_row_source(&self, _collection: u32) -> Option<Value> {
        None
    }
    #[cfg(all(feature = "map_ops", feature = "convert"))]
    fn scalar_constant(&self, _value: Value) -> Option<NativeScalarValue> {
        None
    }
    fn lifecycle_barrier(&self, _block: usize) -> bool {
        false
    }
    fn definition_table_byte_limit(&self) -> u64 {
        super::DEFAULT_NATIVE_DEFINITION_TABLE_BYTES
    }
    fn cursor_cells(&self) -> usize {
        0
    }
    fn value_scopes(&self) -> &[Scope];
    fn entry(&self) -> u32;
    fn unavailable_before_turn(&self, _value: Value, _block: usize) -> bool {
        false
    }
    fn initialize(&self, initial: &mut DefinitionSet) -> Result<(), &'static str>;
    fn output_values(&self) -> Box<dyn Iterator<Item = (Value, &Self::Type)> + '_>;
    fn effect_values(&self) -> Box<dyn Iterator<Item = (Value, &Self::Type)> + '_> {
        Box::new(std::iter::empty())
    }
    fn library(
        &self,
        origin: super::NativeMatchOrigin,
        template: &super::NativeProgramLibraryTemplate,
        operands: &[Value],
        output: Value,
    ) -> Result<(), &'static str>;
}
macro_rules! common_plan_view {
    ($plan:ty, $ty:ty) => {
        type Type = $ty;
        fn values(&self) -> &[Self::Type] {
            <$plan>::values(self)
        }
        fn blocks(&self) -> &[super::NativeIterationBlock] {
            <$plan>::blocks(self)
        }
        fn iteration_count(&self) -> usize {
            <$plan>::iterations(self).len()
        }
        fn iteration(&self, index: usize) -> Loop<'_> {
            (&<$plan>::iterations(self)[index]).into()
        }
        fn value_scopes(&self) -> &[Scope] {
            <$plan>::value_scopes(self)
        }
        fn entry(&self) -> u32 {
            <$plan>::entry(self)
        }
        fn output_values(&self) -> Box<dyn Iterator<Item = (Value, &Self::Type)> + '_> {
            Box::new(
                self.outputs()
                    .iter()
                    .map(|output| (output.value(), output.ty())),
            )
        }
    };
}
fn initialize_value<P: ControlPlan>(
    plan: &P,
    value: Value,
    ty: &P::Type,
    initial: &mut DefinitionSet,
) -> Result<(), &'static str> {
    let id = value.get() as usize;
    if plan.values().get(id) != Some(ty)
        || plan.value_scopes().get(id) != Some(&Scope::Immutable { iteration: None })
        || *initial.get(id).ok_or(BAD)?
    {
        return Err(BAD);
    }
    initial.set(id, true)?;
    Ok(())
}
impl ControlPlan for NativeIterationArtifactPlan {
    common_plan_view!(NativeIterationArtifactPlan, super::NativeScalarType);
    fn collections(&self) -> &[super::NativeProgramCollection] {
        &[]
    }
    fn initialize(&self, initial: &mut DefinitionSet) -> Result<(), &'static str> {
        for input in self.inputs() {
            initialize_value(self, input.value(), input.declaration().ty(), initial)?;
        }
        for constant in self.constants() {
            let ty = self
                .values()
                .get(constant.value().get() as usize)
                .ok_or(BAD)?;
            let kind = constant.scalar().kind();
            if ty.kind() != kind {
                return Err(BAD);
            }
            initialize_value(self, constant.value(), ty, initial)?;
        }
        Ok(())
    }
    fn library(
        &self,
        _: super::NativeMatchOrigin,
        _: &super::NativeProgramLibraryTemplate,
        _: &[Value],
        _: Value,
    ) -> Result<(), &'static str> {
        Err(BAD) // Frozen scalar plans never acquire managed-call authority.
    }
}
impl ControlPlan for super::NativeProgramArtifactPlan {
    fn definition_table_byte_limit(&self) -> u64 {
        self.definition_table_byte_limit()
    }
    common_plan_view!(super::NativeProgramArtifactPlan, super::NativeProgramType);
    fn collections(&self) -> &[super::NativeProgramCollection] {
        self.collections()
    }
    fn block_row_source(&self, collection: u32) -> Option<Value> {
        self.block_row_source(collection)
    }
    #[cfg(all(feature = "map_ops", feature = "convert"))]
    fn scalar_constant(&self, value: Value) -> Option<NativeScalarValue> {
        let constant = self
            .constants()
            .iter()
            .find(|constant| constant.value() == value)?;
        match constant.constant().data() {
            mech_core::ValueData::Bool(value) => Some(NativeScalarValue::Bool(*value)),
            mech_core::ValueData::U64(value) => Some(NativeScalarValue::U64(*value)),
            _ => None,
        }
    }
    fn lifecycle_barrier(&self, block: usize) -> bool {
        self.activation_boundary() == Some(block as u32)
    }
    fn cursor_cells(&self) -> usize {
        self.iterations().len()
    }
    fn unavailable_before_turn(&self, value: Value, block: usize) -> bool {
        self.blocks()[block].terminator() != Terminator::Scalar(Term::Complete)
            && self
                .activation_nodes()
                .contains(&self.blocks()[block].origin().node())
            && (self.inputs().iter().any(|input| input.value() == value)
                || self
                    .observations()
                    .iter()
                    .any(|input| input.value() == value))
    }
    fn initialize(&self, initial: &mut DefinitionSet) -> Result<(), &'static str> {
        for input in self.inputs() {
            initialize_value(self, input.value(), input.ty(), initial)?;
        }
        if self
            .observations()
            .windows(2)
            .any(|pair| pair[0].slot().get() >= pair[1].slot().get())
        {
            return Err(BAD);
        }
        let plain_string = |ty: &super::NativeProgramType| {
            ty.scalar().is_none()
                && ty.definition().body() == &mech_core::SchemaBody::String
                && ty.definition().dimension_parameters().is_empty()
        };
        for (ordinal, observation) in self.observations().iter().enumerate() {
            if observation.ordinal() as usize != ordinal
                || self
                    .resource_requirements()
                    .get(observation.requirement().get() as usize)
                    != Some(observation.request())
                || !plain_string(observation.ty())
            {
                return Err(BAD);
            }
            initialize_value(self, observation.value(), observation.ty(), initial)?;
        }
        let mut seen_effect_ordinals = vec![false; self.effects().len()];
        for effect in self.effects() {
            let Some(seen) = seen_effect_ordinals.get_mut(effect.ordinal() as usize) else {
                return Err(BAD);
            };
            if std::mem::replace(seen, true)
                || self
                    .resource_requirements()
                    .get(effect.requirement().get() as usize)
                    != Some(effect.request())
                || !plain_string(effect.ty())
                || self.values().get(effect.value().get() as usize) != Some(effect.ty())
            {
                return Err(BAD);
            }
        }
        for constant in self.constants() {
            let ty = self
                .values()
                .get(constant.value().get() as usize)
                .ok_or(BAD)?;
            if ty.schema() != constant.constant().schema()
                || ty.schema_key() != constant.constant().schema_key()
            {
                return Err(BAD);
            }
            initialize_value(self, constant.value(), ty, initial)?;
        }
        Ok(())
    }
    fn effect_values(&self) -> Box<dyn Iterator<Item = (Value, &Self::Type)> + '_> {
        Box::new(
            self.effects()
                .iter()
                .map(|effect| (effect.value(), effect.ty())),
        )
    }
    fn library(
        &self,
        origin: super::NativeMatchOrigin,
        template: &super::NativeProgramLibraryTemplate,
        operands: &[Value],
        output: Value,
    ) -> Result<(), &'static str> {
        if template.origin() != origin || template.program_revision() != self.program_revision() {
            return Err(BAD);
        }
        crate::resident::general::native_match_lowering::validate_library_types(
            template,
            operands,
            output,
            self.values(),
        )
    }
}

const BAD: &str = "invalid counted-loop ownership or current-visit definitions";
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ValidationError {
    Invalid(&'static str),
    DefinitionTableLimit { required: u64, limit: u64 },
}
impl ValidationError {
    pub(crate) const fn reason(self) -> &'static str {
        match self {
            Self::Invalid(reason) => reason,
            Self::DefinitionTableLimit { .. } => {
                "current-visit definition table exceeds its configured byte limit"
            }
        }
    }
}
impl From<&'static str> for ValidationError {
    fn from(reason: &'static str) -> Self {
        Self::Invalid(reason)
    }
}
fn cursor_cell(plan: &impl ControlPlan, iteration: u32) -> Result<usize, &'static str> {
    if iteration as usize >= plan.cursor_cells()
        || !matches!(plan.iteration(iteration as usize), Loop::Collection(data)
            if matches!(data.source(), super::NativeCollectionSource::U64Range(_)))
    {
        return Err(BAD);
    }
    plan.values()
        .len()
        .checked_add(plan.collections().len())
        .and_then(|n| n.checked_add(iteration as usize))
        .ok_or(BAD)
}
fn result_cell(plan: &impl ControlPlan, collection: u32) -> Result<usize, &'static str> {
    if !matches!(
        plan.collections()
            .get(collection as usize)
            .map(|c| c.result()),
        Some(
            super::NativeCollectionResult::TextJoin(_)
                | super::NativeCollectionResult::Histogram(_)
                | super::NativeCollectionResult::GuardedHistogramQuery(_)
        )
    ) {
        return Err(BAD);
    }
    plan.values()
        .len()
        .checked_add(plan.collections().len())
        .and_then(|n| n.checked_add(plan.cursor_cells()))
        .and_then(|n| n.checked_add(collection as usize))
        .ok_or(BAD)
}
fn scalar_successors(term: Term) -> [Option<u32>; 2] {
    match term {
        Term::Jump(next) => [Some(next), None],
        Term::Branch { yes, no, .. } | Term::LiteralBranch { yes, no, .. } => [Some(yes), Some(no)],
        Term::Complete | Term::Reject | Term::IntegrityFailure => [None, None],
    }
}
/// Two disjoint analysis cells encode Empty -> SelectorReady -> SpanReady ->
/// Empty. Neither cell initializes an absent semantic language Value.
fn string_span_cells(plan: &impl ControlPlan, collection: u32) -> Result<[usize; 2], &'static str> {
    if plan
        .collections()
        .get(collection as usize)
        .and_then(|c| c.string_span_projection())
        .is_none()
    {
        return Err(BAD);
    }
    let first = plan
        .values()
        .len()
        .checked_add(plan.collections().len())
        .and_then(|n| n.checked_add(plan.cursor_cells()))
        .and_then(|n| n.checked_add(plan.collections().len()))
        .and_then(|n| {
            n.checked_add(
                plan.collections()[..collection as usize]
                    .iter()
                    .filter(|c| c.string_span_projection().is_some())
                    .count()
                    .checked_mul(2)?,
            )
        })
        .ok_or(BAD)?;
    Ok([first, first.checked_add(1).ok_or(BAD)?])
}
/// Separate Empty -> KeyReady -> EntryReady -> Empty cells. These never
/// initialize either absent semantic String's ordinary known-Value bit.
fn string_element_map_cells(
    plan: &impl ControlPlan,
    collection: u32,
) -> Result<[usize; 2], &'static str> {
    if plan
        .collections()
        .get(collection as usize)
        .and_then(|c| c.string_element_map_projection())
        .is_none()
    {
        return Err(BAD);
    }
    let first = plan
        .values()
        .len()
        .checked_add(plan.collections().len())
        .and_then(|n| n.checked_add(plan.cursor_cells()))
        .and_then(|n| n.checked_add(plan.collections().len()))
        .and_then(|n| {
            n.checked_add(
                plan.collections()
                    .iter()
                    .filter(|c| c.string_span_projection().is_some())
                    .count()
                    .checked_mul(2)?,
            )
        })
        .and_then(|n| {
            n.checked_add(
                plan.collections()[..collection as usize]
                    .iter()
                    .filter(|c| c.string_element_map_projection().is_some())
                    .count()
                    .checked_mul(2)?,
            )
        })
        .ok_or(BAD)?;
    Ok([first, first.checked_add(1).ok_or(BAD)?])
}
use super::fusion_semantics::lexical_ancestor as scope_ancestor;
fn readable(plan: &impl ControlPlan, value: Value, scope: Option<u32>, block: usize) -> bool {
    match plan.value_scopes().get(value.get() as usize) {
        Some(Scope::Immutable { iteration }) => scope_ancestor(plan, *iteration, scope),
        Some(Scope::Carrier { iteration }) => {
            scope_ancestor(plan, Some(*iteration), scope)
                || plan.iteration(*iteration as usize).exit() as usize == block
        }
        None => false,
    }
}

fn structural_body<'a>(
    plan: &'a impl ControlPlan,
    source: Value,
    path: &[super::NativeStructuralStep],
) -> Result<&'a mech_core::SchemaBody, &'static str> {
    use super::NativeStructuralStep as Step;
    use mech_core::SchemaBody;
    if path.len() > crate::MAX_CONTROL_DEPTH {
        return Err(BAD);
    }
    let schema = plan
        .values()
        .get(source.get() as usize)
        .and_then(ControlType::definition)
        .ok_or(BAD)?;
    let mut body = schema.body();
    for step in path {
        body = match (step, body) {
            (Step::OptionPayload {}, SchemaBody::Option(inner)) => inner,
            (Step::EnumPayload { ordinal }, SchemaBody::Enum { variants, .. }) => variants
                .get(*ordinal as usize)
                .and_then(|v| v.payload.as_ref())
                .ok_or(BAD)?,
            (Step::TupleItem { ordinal }, SchemaBody::Tuple(items)) => {
                items.get(*ordinal as usize).ok_or(BAD)?
            }
            _ => return Err(BAD),
        };
    }
    Ok(body)
}

/// Called before the opaque engine plan is returned, including runtime-only
/// same-Object rederivation. No caller can construct or mutate a certified plan.
pub(crate) fn validate(plan: &impl ControlPlan) -> Result<(), &'static str> {
    validate_detailed(plan).map_err(ValidationError::reason)
}

pub(crate) fn validate_detailed(plan: &impl ControlPlan) -> Result<(), ValidationError> {
    let blocks = plan.blocks();
    let count = plan.values().len();
    let cells = count
        .checked_add(plan.collections().len())
        .and_then(|n| n.checked_add(plan.cursor_cells()))
        .and_then(|n| n.checked_add(plan.collections().len()))
        .and_then(|n| {
            n.checked_add(
                plan.collections()
                    .iter()
                    .filter(|c| c.string_span_projection().is_some())
                    .count()
                    .checked_mul(2)?,
            )
        })
        .and_then(|n| {
            n.checked_add(
                plan.collections()
                    .iter()
                    .filter(|c| c.string_element_map_projection().is_some())
                    .count()
                    .checked_mul(2)?,
            )
        })
        .ok_or(BAD)?;
    if plan.entry() as usize >= blocks.len() {
        return Err("current-visit entry is outside the control blocks".into());
    }
    if plan.value_scopes().len() != count {
        return Err("current-visit scope count differs from value count".into());
    }
    let table_bytes = DefinitionSet::storage_bytes(blocks.len(), cells)
        .ok_or("current-visit definition table size overflow")?;
    let required =
        u64::try_from(table_bytes).map_err(|_| "current-visit definition table size overflow")?;
    let limit = plan.definition_table_byte_limit();
    if required > limit {
        return Err(ValidationError::DefinitionTableLimit { required, limit });
    }
    let ty = |v: Value| plan.values().get(v.get() as usize).ok_or(BAD);
    let mut initial = DefinitionSet::new(cells).ok_or(BAD)?;
    plan.initialize(&mut initial)?;
    let mut roles = vec![None; blocks.len()];
    for id in 0..plan.iteration_count() {
        let iteration = plan.iteration(id);
        if iteration
            .parent()
            .is_some_and(|parent| parent as usize >= id)
        {
            return Err(BAD.into());
        }
        let mut depth = 0;
        let mut parent = iteration.parent();
        while let Some(p) = parent {
            depth += 1;
            if depth > crate::MAX_CONTROL_DEPTH {
                return Err(BAD.into());
            }
            parent = plan.iteration(p as usize).parent();
        }
        if let Loop::Iteration(fold) = iteration {
            if ty(fold.seed())? != ty(fold.carrier())?
                || ty(fold.next())? != ty(fold.carrier())?
                || ty(fold.result())? != ty(fold.carrier())?
                || plan.value_scopes()[fold.carrier().get() as usize]
                    != (Scope::Carrier {
                        iteration: id as u32,
                    })
            {
                return Err(BAD.into());
            }
        }
        if let Loop::Tail(tail) = iteration {
            if ty(tail.seed())? != ty(tail.carrier())?
                || ty(tail.next())? != ty(tail.carrier())?
                || ty(tail.returned())? != ty(tail.result())?
                || plan.value_scopes()[tail.carrier().get() as usize]
                    != (Scope::Carrier {
                        iteration: id as u32,
                    })
                || plan.value_scopes()[tail.next().get() as usize]
                    != (Scope::Immutable {
                        iteration: Some(id as u32),
                    })
                || plan.value_scopes()[tail.returned().get() as usize]
                    != (Scope::Immutable {
                        iteration: Some(id as u32),
                    })
            {
                return Err(BAD.into());
            }
            let finish = blocks.get(tail.finish() as usize).ok_or(BAD)?;
            if finish.iteration() != Some(id as u32)
                || !matches!(finish.action(), Action::Scalar(Scalar::None))
                || finish.terminator() != Terminator::Scalar(Term::Jump(tail.exit()))
                || roles
                    .get_mut(tail.finish() as usize)
                    .ok_or(BAD)?
                    .replace((id as u32, 4))
                    .is_some()
            {
                return Err(BAD.into());
            }
        }
        for (block, role) in [
            (iteration.initialize(), 0),
            (iteration.header(), 1),
            (iteration.latch(), 2),
            (iteration.exit(), 3),
        ] {
            let entry = roles.get_mut(block as usize).ok_or(BAD)?;
            if entry.replace((id as u32, role)).is_some() {
                return Err(BAD.into());
            }
        }
        let init = &blocks[iteration.initialize() as usize];
        let header = &blocks[iteration.header() as usize];
        let latch = &blocks[iteration.latch() as usize];
        let exit = &blocks[iteration.exit() as usize];
        if init.iteration() != iteration.parent()
            || !matches!(init.action(),Action::Initialize { iteration: n } if *n == id as u32)
            || init.terminator() != Terminator::Scalar(Term::Jump(iteration.header()))
            || header.iteration() != Some(id as u32)
            || !matches!(header.action(), Action::Scalar(Scalar::None))
            || header.terminator()
                != match iteration {
                    Loop::Tail(_) => Terminator::TailHeader {
                        iteration: id as u32,
                        body: iteration.body(),
                    },
                    _ => Terminator::Header {
                        iteration: id as u32,
                        body: iteration.body(),
                        exit: iteration.exit(),
                    },
                }
            || latch.iteration() != Some(id as u32)
            || !matches!(latch.action(),Action::Latch { iteration:n } if *n == id as u32)
            || latch.terminator() != Terminator::Scalar(Term::Jump(iteration.header()))
            || exit.iteration() != iteration.parent()
            || !match iteration {
                Loop::Iteration(fold) => {
                    matches!(exit.action(), Action::Scalar(Scalar::Copy { source,output })
                    if *source==fold.carrier() && *output==fold.result())
                }
                Loop::Collection(collection) => {
                    matches!(exit.action(), Action::Scalar(Scalar::None))
                        && matches!(blocks.get(collection.body() as usize).map(|block| block.action()),
                        Some(Action::CollectionElement { iteration }) if *iteration == id as u32)
                }
                Loop::Tail(tail) => {
                    matches!(exit.action(), Action::Scalar(Scalar::Copy { source, output })
                        if *source == tail.returned() && *output == tail.result())
                }
            }
            || blocks
                .get(iteration.body() as usize)
                .ok_or(BAD)?
                .iteration()
                != Some(id as u32)
        {
            return Err(BAD.into());
        }
    }
    for (id, scope) in plan.value_scopes().iter().enumerate() {
        let owner = match scope {
            Scope::Immutable { iteration } => *iteration,
            Scope::Carrier { iteration } => Some(*iteration),
        };
        if owner.is_some_and(|n| n as usize >= plan.iteration_count()) {
            return Err(BAD.into());
        }
        if let Scope::Carrier { iteration } = scope {
            if !match plan.iteration(*iteration as usize) {
                Loop::Iteration(fold) => fold.carrier().get() as usize == id,
                Loop::Tail(tail) => tail.carrier().get() as usize == id,
                Loop::Collection(_) => false,
            } {
                return Err(BAD.into());
            }
        }
    }
    // Check every structural edge, including dormant literal arms. Entry into
    // a child scope is exclusively its initializer; exit is exclusively header.
    for (id, block) in blocks.iter().enumerate() {
        if block
            .iteration()
            .is_some_and(|n| n as usize >= plan.iteration_count())
        {
            return Err(BAD.into());
        }
        let successors = match block.terminator() {
            Terminator::Scalar(term) => scalar_successors(term),
            Terminator::Header { body, exit, .. } => [Some(body), Some(exit)],
            Terminator::TailHeader { body, .. } => [Some(body), None],
        };
        for next in successors.into_iter().flatten() {
            let next_block = blocks.get(next as usize).ok_or(BAD)?;
            let special = match roles.get(next as usize).copied().flatten() {
                Some((loop_id, 1)) => {
                    id == plan.iteration(loop_id as usize).initialize() as usize
                        || id == plan.iteration(loop_id as usize).latch() as usize
                }
                Some((loop_id, 3)) => match plan.iteration(loop_id as usize) {
                    Loop::Tail(tail) => id == tail.finish() as usize,
                    data => id == data.header() as usize,
                },
                _ => block.iteration() == next_block.iteration(),
            };
            if !special {
                return Err(BAD.into());
            }
        }
        if let Terminator::Header { iteration, .. } = block.terminator() {
            if roles[id] != Some((iteration, 1)) {
                return Err(BAD.into());
            }
        }
        if let Terminator::TailHeader { iteration, .. } = block.terminator()
            && (roles[id] != Some((iteration, 1))
                || !matches!(plan.iteration(iteration as usize), Loop::Tail(_)))
        {
            return Err(BAD.into());
        }
        match block.action() {
            Action::Structural {
                source,
                path,
                observation,
                output,
            } => {
                use super::NativeStructuralObservation as Observation;
                use mech_core::{IntegerWidth, SchemaBody};
                let body = structural_body(plan, *source, path)?;
                let target = ty(*output)?.definition().ok_or(BAD)?;
                if !match observation {
                    Observation::CanonicalValue => {
                        super::structural_values::carrier_component_matches(target.body(), body)
                            && super::structural_values::supported(body)
                    }
                    Observation::U64 => {
                        target.dimension_parameters().is_empty()
                            && body == &SchemaBody::UnsignedInteger(IntegerWidth::W64)
                            && target.body() == body
                    }
                    Observation::OptionPresent => {
                        target.dimension_parameters().is_empty()
                            && matches!(body, SchemaBody::Option(_))
                            && target.body() == &SchemaBody::Bool
                    }
                    Observation::SequenceLength { length } => {
                        (!matches!(body, SchemaBody::Set { .. }) || *length == 1)
                            && target.dimension_parameters().is_empty()
                            && super::structural_values::sequence_pattern_element(body).is_some()
                            && target.body() == &SchemaBody::Bool
                    }
                    Observation::SequenceElement { ordinal } => {
                        (!matches!(body, SchemaBody::Set { .. }) || *ordinal == 0)
                            && target.dimension_parameters().is_empty()
                            && super::structural_values::sequence_pattern_element(body)
                                == Some(target.body())
                    }
                    Observation::EnumOrdinal { ordinal } => {
                        target.dimension_parameters().is_empty()
                            && matches!(body, SchemaBody::Enum { variants, .. } if (*ordinal as usize) < variants.len())
                            && target.body() == &SchemaBody::Bool
                    }
                    Observation::StringEqual { peer } => {
                        target.dimension_parameters().is_empty()
                            && path.is_empty()
                            && body == &SchemaBody::String
                            && ty(*peer)? == ty(*source)?
                            && target.body() == &SchemaBody::Bool
                    }
                } {
                    return Err(BAD.into());
                }
            }
            Action::CollectionBegin { collection }
            | Action::CollectionFinish { collection }
            | Action::CollectionPush { collection, .. } => {
                let collection = plan.collections().get(*collection as usize).ok_or(BAD)?;
                let expected = match block.action() {
                    Action::CollectionBegin { .. } => collection.begin(),
                    Action::CollectionFinish { .. } => collection.finish(),
                    _ => collection.push(),
                };
                if expected as usize != id {
                    return Err(BAD.into());
                }
                if let Action::CollectionBegin { collection: index } = block.action() {
                    use crate::{ComprehensionKind, MatrixBlockRows};
                    let uses_lexical_rows = matches!(collection.kind(),
                        ComprehensionKind::MatrixHorizontalBlocks {
                            rows: MatrixBlockRows::InputMatrixElements { .. },
                        });
                    if uses_lexical_rows {
                        let source = plan.block_row_source(*index).ok_or(BAD)?;
                        if !matches!(ty(source)?.definition().map(|schema| schema.body()),
                            Some(mech_core::SchemaBody::Matrix { dimensions, .. }) if dimensions.len() == 2)
                        {
                            return Err(BAD.into());
                        }
                    } else if collection.block_row_source.is_some() {
                        return Err(BAD.into());
                    }
                }
            }
            Action::CollectionElement { iteration } => {
                if *iteration as usize >= plan.iteration_count()
                    || !matches!(plan.iteration(*iteration as usize), Loop::Collection(data) if data.body() as usize == id)
                {
                    return Err(BAD.into());
                }
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } => {
                plan.library(block.origin(), template, operands, *output)?;
            }
            Action::RecursiveCall { frame, operands, output } => {
                if frame.parameters().is_empty() || frame.parameters().len() != operands.len()
                    || frame.entry() == frame.exit()
                    || ty(frame.result())? != ty(*output)?
                {
                    return Err(BAD.into());
                }
                for boundary in [frame.entry(), frame.exit()] {
                    let action = plan.blocks().get(boundary as usize).ok_or(BAD)?.action();
                    if !matches!(action, Action::Scalar(super::NativeMatchAction::None)) {
                        return Err(BAD.into());
                    }
                }
                for (i, (&formal, &actual)) in frame.parameters().iter().zip(operands.iter()).enumerate() {
                    if ty(formal)? != ty(actual)? || (i != 0 && formal != actual) {
                        return Err(BAD.into());
                    }
                }
            }
            Action::RecursiveScalar { function, operands, output } => {
                if function.arguments().len() != operands.len() {
                    return Err(BAD.into());
                }
                for (&argument, &operand) in function.arguments().iter().zip(operands.iter()) {
                    if ty(operand)?.scalar_kind() != Some(function.kinds()[argument.get() as usize]) {
                        return Err(BAD.into());
                    }
                }
                if ty(*output)?.scalar_kind() != Some(function.kinds()[function.result().get() as usize]) {
                    return Err(BAD.into());
                }
            }
            Action::TextJoinFinish { collection } => {
                let data = plan.collections().get(*collection as usize).ok_or(BAD)?;
                let super::NativeCollectionResult::TextJoin(sink) = data.result() else {
                    return Err(BAD.into());
                };
                if sink.consumer() as usize != id || block.iteration() != data.parent() {
                    return Err(BAD.into());
                }
                plan.library(
                    block.origin(),
                    sink.template(),
                    &[data.output(), sink.separator()],
                    sink.output(),
                )?;
            }
            Action::HistogramFinish { collection } => {
                let data = plan.collections().get(*collection as usize).ok_or(BAD)?;
                let super::NativeCollectionResult::Histogram(sink) = data.result() else {
                    return Err(BAD.into());
                };
                if sink.consumer() as usize != id || block.iteration() != data.parent() {
                    return Err(BAD.into());
                }
                plan.library(
                    block.origin(),
                    sink.template(),
                    &[data.output()],
                    sink.output(),
                )?;
            }
            Action::HistogramQueryStep { collection, step } => {
                let data = plan.collections().get(*collection as usize).ok_or(BAD)?;
                let super::NativeCollectionResult::GuardedHistogramQuery(sink) = data.result()
                else {
                    return Err(BAD.into());
                };
                let step = sink.steps().get(*step as usize).ok_or(BAD)?;
                if step.site() as usize != id || block.iteration() != data.parent() {
                    return Err(BAD.into());
                }
                if let Some(template) = step.template() {
                    plan.library(
                        block.origin(),
                        template,
                        step.operands(),
                        step.output().ok_or(BAD)?,
                    )?;
                } else {
                    use super::NativeHistogramQueryStepKind as K;
                    match step.kind() {
                        K::Alias { .. } => {
                            let [source] = step.operands() else {
                                return Err(BAD.into());
                            };
                            if ty(*source)? != ty(step.output().ok_or(BAD)?)? {
                                return Err(BAD.into());
                            }
                        }
                        K::Cleanup if step.operands().is_empty() && step.output().is_none() => {}
                        _ => return Err(BAD.into()),
                    }
                }
            }
            Action::PrepareU64Range { iteration } => {
                cursor_cell(plan, *iteration)?;
                let Loop::Collection(data) = plan.iteration(*iteration as usize) else {
                    return Err(BAD.into());
                };
                let super::NativeCollectionSource::U64Range(cursor) = data.source() else {
                    return Err(BAD.into());
                };
                if cursor.prepare() as usize != id {
                    return Err(BAD.into());
                }
                plan.library(
                    block.origin(),
                    cursor.template(),
                    cursor.operands(),
                    cursor.semantic_output(),
                )?;
            }
            Action::PrepareStringSpanSelector { collection } => {
                string_span_cells(plan, *collection)?;
                let data = &plan.collections()[*collection as usize];
                let p = data.string_span_projection().ok_or(BAD)?;
                if p.range_site() as usize != id {
                    return Err(BAD.into());
                }
                plan.library(
                    block.origin(),
                    p.range_template(),
                    p.operands(),
                    p.selector(),
                )?;
            }
            Action::ProjectStringSpan { collection } => {
                string_span_cells(plan, *collection)?;
                let data = &plan.collections()[*collection as usize];
                let p = data.string_span_projection().ok_or(BAD)?;
                if p.selection_site() as usize != id {
                    return Err(BAD.into());
                }
                plan.library(
                    block.origin(),
                    p.selection_template(),
                    &[p.source(), p.selector()],
                    p.output(),
                )?;
            }
            Action::ProjectStringMapEntry { collection } => {
                string_element_map_cells(plan, *collection)?;
                let p = plan.collections()[*collection as usize]
                    .string_element_map_projection()
                    .ok_or(BAD)?;
                if p.selection_site() as usize != id {
                    return Err(BAD.into());
                }
                plan.library(
                    block.origin(),
                    p.selection_template(),
                    &[p.map(), p.element()],
                    p.output(),
                )?;
            }
            Action::Initialize { iteration } if roles[id] != Some((*iteration, 0)) => {
                return Err(BAD.into());
            }
            Action::Latch { iteration } if roles[id] != Some((*iteration, 2)) => {
                return Err(BAD.into());
            }
            Action::Scalar(Scalar::Primitive {
                operands, output, ..
            }) => {
                ty(*output)?;
                if operands.iter().any(|v| ty(*v).is_err()) {
                    return Err(BAD.into());
                }
            }
            Action::Scalar(Scalar::Copy { source, output }) if ty(*source)? != ty(*output)? => {
                return Err(BAD.into());
            }
            _ => {}
        }
        match block.terminator() {
            Terminator::Scalar(Term::Branch { condition, .. }) if !ty(condition)?.is_bool() => {
                return Err(BAD.into());
            }
            Terminator::Scalar(Term::LiteralBranch { left, right, .. })
                if ty(left)? != ty(right)? =>
            {
                return Err(BAD.into());
            }
            Terminator::Scalar(Term::Complete) if block.iteration().is_some() => {
                return Err(BAD.into());
            }
            _ => {}
        }
    }
    super::collection_validation::validate(plan)?;
    validate_fusions(plan)?;
    let mut visited = vec![false; blocks.len()];
    let mut scope_scratch = scope_graph::Scratch::new(blocks.len());
    check_scope(
        plan,
        None,
        plan.entry(),
        initial,
        &roles,
        &mut visited,
        &mut scope_scratch,
    )?;
    // Unreachable fail-closed Reject blocks still have checked structure/types;
    // no operation with a read or write is silently omitted from the proof.
    for (id, block) in blocks.iter().enumerate() {
        if !visited[id]
            && !(matches!(block.action(), Action::Scalar(Scalar::None))
                && matches!(block.terminator(), Terminator::Scalar(Term::Reject)))
        {
            return Err(BAD.into());
        }
    }
    Ok(())
}

pub(super) fn validate_fusions(plan: &impl ControlPlan) -> Result<(), &'static str> {
    // Reuse only descriptive scratch within this immutable validation call.
    // Counts and actions retain their original first-demand/failure order;
    // all selected proofs run before the ordinary current-scope traversal.
    let inputs = super::fusion_semantics::ValidationInputs::new(plan)?;
    super::text_join_sink::validate(&inputs)?;
    super::guarded_histogram_query::validate(&inputs)?;
    super::histogram_sink::validate(&inputs)?;
    super::string_span_projection::validate(&inputs)?;
    super::string_element_map_projection::validate(&inputs)
}
fn check_scope(
    plan: &impl ControlPlan,
    scope: Option<u32>,
    entry: u32,
    initial: DefinitionSet,
    roles: &[Option<(u32, u8)>],
    visited: &mut [bool],
    scratch: &mut scope_graph::Scratch,
) -> Result<(), &'static str> {
    let mut graph = scratch
        .discover(entry, |id| {
            if plan.blocks()[id].iteration() != scope {
                return Err(BAD);
            }
            Ok(collapsed_successors(plan, roles, id))
        })
        .map_err(|_| BAD)?;
    // Only this scope's reachable blocks own definition rows and edge lists.
    // Keep the old initial source-ID ordering and subsequent edge-ready order.
    let mut ends = vec![DefinitionSet::empty(); graph.len()];
    let mut ready = (0..graph.len())
        .filter(|&i| graph[i].degree == 0)
        .collect::<Vec<_>>();
    ready.sort_unstable_by_key(|&i| graph[i].site);
    let mut ready = VecDeque::from(ready);
    let mut seen = 0;
    while let Some(ordinal) = ready.pop_front() {
        seen += 1;
        let id = graph[ordinal].site;
        visited[id] = true;
        let block = &plan.blocks()[id];
        let mut known = if let Some(&first) = graph[ordinal].incoming.first() {
            ends[first].clone()
        } else {
            initial.clone()
        };
        for &previous in graph[ordinal].incoming.iter().skip(1) {
            known.intersect(&ends[previous])?;
        }
        let read = |v: Value, known: &DefinitionSet| -> Result<(), &'static str> {
            let tail_return = roles[id].is_some_and(|(loop_id, role)|
                role == 3 && matches!(plan.iteration(loop_id as usize), Loop::Tail(tail) if tail.returned() == v));
            if !plan.unavailable_before_turn(v, id)
                && known.get(v.get() as usize).copied().unwrap_or(false)
                && (readable(plan, v, scope, id) || tail_return)
            {
                Ok(())
            } else {
                Err(BAD)
            }
        };
        match block.action() {
            Action::Structural {
                source,
                observation,
                output,
                ..
            } => {
                read(*source, &known)?;
                if let super::NativeStructuralObservation::StringEqual { peer } = observation {
                    read(*peer, &known)?;
                }
                let ordinal = output.get() as usize;
                if known[ordinal]
                    || plan.value_scopes()[ordinal] != (Scope::Immutable { iteration: scope })
                {
                    return Err(BAD);
                }
                known.set(ordinal, true)?;
            }
            Action::LibraryCall {
                operands, output, ..
            }
            | Action::RecursiveCall { operands, output, .. }
            | Action::RecursiveScalar { operands, output, .. } => {
                for &value in operands {
                    read(value, &known)?;
                }
                let ordinal = output.get() as usize;
                if known[ordinal]
                    || plan.value_scopes()[ordinal] != (Scope::Immutable { iteration: scope })
                {
                    return Err(BAD);
                }
                known.set(ordinal, true)?;
            }
            Action::PrepareU64Range { iteration } => {
                let Loop::Collection(data) = plan.iteration(*iteration as usize) else {
                    return Err(BAD);
                };
                let super::NativeCollectionSource::U64Range(cursor) = data.source() else {
                    return Err(BAD);
                };
                for &value in cursor.operands() {
                    read(value, &known)?;
                }
                let cell = cursor_cell(plan, *iteration)?;
                if known[cell] || known[cursor.semantic_output().get() as usize] {
                    return Err(BAD);
                }
                known.set(cell, true)?;
            }
            Action::PrepareStringSpanSelector { collection } => {
                let p = plan.collections()[*collection as usize]
                    .string_span_projection()
                    .ok_or(BAD)?;
                for &value in p.operands() {
                    read(value, &known)?;
                }
                let [selector, span] = string_span_cells(plan, *collection)?;
                if known[selector]
                    || known[span]
                    || known[p.selector().get() as usize]
                    || known[p.output().get() as usize]
                    || known.last_set(
                        plan.values().len()..plan.values().len() + plan.collections().len(),
                    ) != Some(*collection as usize)
                {
                    return Err(BAD);
                }
                known.set(selector, true)?;
            }
            Action::ProjectStringSpan { collection } => {
                let p = plan.collections()[*collection as usize]
                    .string_span_projection()
                    .ok_or(BAD)?;
                read(p.source(), &known)?;
                let [selector, span] = string_span_cells(plan, *collection)?;
                if !known[selector]
                    || known[span]
                    || known[p.selector().get() as usize]
                    || known[p.output().get() as usize]
                {
                    return Err(BAD);
                }
                known.set(selector, false)?;
                known.set(span, true)?;
            }
            Action::ProjectStringMapEntry { collection } => {
                let p = plan.collections()[*collection as usize]
                    .string_element_map_projection()
                    .ok_or(BAD)?;
                read(p.map(), &known)?;
                let [key, entry] = string_element_map_cells(plan, *collection)?;
                if !known[key]
                    || known[entry]
                    || known[p.element().get() as usize]
                    || known[p.output().get() as usize]
                {
                    return Err(BAD);
                }
                known.set(key, false)?;
                known.set(entry, true)?;
            }
            Action::Initialize { iteration } => {
                let child = plan.iteration(*iteration as usize);
                let mut body_initial = known.clone();
                match child {
                    Loop::Iteration(fold) => {
                        read(fold.seed(), &known)?;
                        body_initial.set(fold.carrier().get() as usize, true)?;
                    }
                    Loop::Collection(collection) => match collection.source() {
                        super::NativeCollectionSource::Value(value) => read(*value, &known)?,
                        super::NativeCollectionSource::U64Range(_) => {
                            if !known[cursor_cell(plan, *iteration)?] {
                                return Err(BAD);
                            }
                        }
                    },
                    Loop::Tail(tail) => {
                        read(tail.seed(), &known)?;
                        body_initial.set(tail.carrier().get() as usize, true)?;
                    }
                }
                // The header is not part of the body DAG; it owns the only
                // backedge and always dispatches before a fresh body visit.
                visited[child.header() as usize] = true;
                check_scope(
                    plan,
                    Some(*iteration),
                    child.body(),
                    body_initial,
                    roles,
                    visited,
                    scratch,
                )?;
                if let Loop::Iteration(fold) = child {
                    known.set(fold.carrier().get() as usize, true)?;
                }
                if let Loop::Tail(tail) = child {
                    // Reaching the parent exit implies the unique child return
                    // endpoint proved the returned value in this invocation.
                    known.set(tail.returned().get() as usize, true)?;
                }
                if let Loop::Collection(data) = child
                    && matches!(data.source(), super::NativeCollectionSource::U64Range(_))
                {
                    // The unique loop exit consumes the prepared source. Body
                    // backedges preserve it; a later lexical invocation starts empty.
                    known.set(cursor_cell(plan, *iteration)?, false)?;
                }
            }
            Action::Latch { iteration } => {
                if let Loop::Iteration(fold) = plan.iteration(*iteration as usize) {
                    read(fold.next(), &known)?;
                }
                if let Loop::Tail(tail) = plan.iteration(*iteration as usize) {
                    read(tail.next(), &known)?;
                }
                if !known.same_suffix(&initial, plan.values().len()) {
                    return Err(BAD);
                }
            }
            Action::CollectionElement { iteration } => {
                let Loop::Collection(collection) = plan.iteration(*iteration as usize) else {
                    return Err(BAD);
                };
                match collection.source() {
                    super::NativeCollectionSource::Value(value) => read(*value, &known)?,
                    super::NativeCollectionSource::U64Range(_) => {
                        if !known[cursor_cell(plan, *iteration)?] {
                            return Err(BAD);
                        }
                    }
                }
                if let Some(element) = collection.element() {
                    let ordinal = element.get() as usize;
                    if known[ordinal]
                        || plan.value_scopes()[ordinal] != (Scope::Immutable { iteration: scope })
                    {
                        return Err(BAD);
                    }
                    if let Some(p) = plan.collections()[collection.collection() as usize]
                        .string_element_map_projection()
                    {
                        let [key, entry] = string_element_map_cells(plan, collection.collection())?;
                        if p.iteration() != *iteration
                            || p.element() != element
                            || known[key]
                            || known[entry]
                            || known[p.output().get() as usize]
                            || known.last_set(
                                plan.values().len()..plan.values().len() + plan.collections().len(),
                            ) != Some(collection.collection() as usize)
                        {
                            return Err(BAD);
                        }
                        known.set(key, true)?;
                    } else {
                        known.set(ordinal, true)?;
                    }
                }
            }
            Action::CollectionBegin { collection } => {
                let data = &plan.collections()[*collection as usize];
                if let Some(source) = plan.block_row_source(*collection) {
                    read(source, &known)?;
                }
                match data.result() {
                    super::NativeCollectionResult::TextJoin(sink) => {
                        read(sink.separator(), &known)?
                    }
                    super::NativeCollectionResult::GuardedHistogramQuery(sink) => {
                        read(sink.query(), &known)?
                    }
                    _ => {}
                }
                if !matches!(data.result(), super::NativeCollectionResult::Materialized)
                    && known[result_cell(plan, *collection)?]
                {
                    return Err(BAD);
                }
                let offset = plan.values().len();
                let active = known
                    .last_set(offset..offset + plan.collections().len())
                    .map(|id| id as u32);
                if active != data.parent_collection() || known[offset + *collection as usize] {
                    return Err(BAD);
                }
                known.set(offset + *collection as usize, true)?;
            }
            Action::CollectionPush { collection, value } => {
                if known
                    .last_set(plan.values().len()..plan.values().len() + plan.collections().len())
                    != Some(*collection as usize)
                {
                    return Err(BAD);
                }
                if let Some(p) = plan.collections()[*collection as usize].string_span_projection() {
                    let [selector, span] = string_span_cells(plan, *collection)?;
                    if *value != p.output()
                        || known[selector]
                        || !known[span]
                        || known[p.selector().get() as usize]
                        || known[p.output().get() as usize]
                    {
                        return Err(BAD);
                    }
                    known.set(span, false)?;
                } else if let Some(p) =
                    plan.collections()[*collection as usize].string_element_map_projection()
                {
                    let [key, entry] = string_element_map_cells(plan, *collection)?;
                    if *value != p.output()
                        || known[key]
                        || !known[entry]
                        || known[p.element().get() as usize]
                        || known[p.output().get() as usize]
                    {
                        return Err(BAD);
                    }
                    known.set(entry, false)?;
                } else {
                    read(*value, &known)?;
                }
            }
            Action::CollectionFinish { collection } => {
                let offset = plan.values().len();
                if known.last_set(offset..offset + plan.collections().len())
                    != Some(*collection as usize)
                {
                    return Err(BAD);
                }
                known.set(offset + *collection as usize, false)?;
                if !matches!(
                    plan.collections()[*collection as usize].result(),
                    super::NativeCollectionResult::Materialized
                ) {
                    let cell = result_cell(plan, *collection)?;
                    if known[cell] {
                        return Err(BAD);
                    }
                    known.set(cell, true)?;
                    // No Matrix Value exists. The original semantic result is
                    // deliberately NOT marked known.
                } else {
                    let output = plan.collections()[*collection as usize].output().get() as usize;
                    if known[output]
                        || plan.value_scopes()[output] != (Scope::Immutable { iteration: scope })
                    {
                        return Err(BAD);
                    }
                    known.set(output, true)?;
                }
            }
            Action::TextJoinFinish { collection } => {
                let data = &plan.collections()[*collection as usize];
                let super::NativeCollectionResult::TextJoin(sink) = data.result() else {
                    return Err(BAD);
                };
                let cell = result_cell(plan, *collection)?;
                if !known[cell] || known[data.output().get() as usize] {
                    return Err(BAD);
                }
                read(sink.separator(), &known)?;
                let output = sink.output().get() as usize;
                if known[output]
                    || plan.value_scopes()[output] != (Scope::Immutable { iteration: scope })
                {
                    return Err(BAD);
                }
                known.set(cell, false)?;
                known.set(output, true)?;
            }
            Action::HistogramFinish { collection } => {
                let data = &plan.collections()[*collection as usize];
                let super::NativeCollectionResult::Histogram(sink) = data.result() else {
                    return Err(BAD);
                };
                let cell = result_cell(plan, *collection)?;
                if !known[cell] || known[data.output().get() as usize] {
                    return Err(BAD);
                }
                let output = sink.output().get() as usize;
                if known[output]
                    || plan.value_scopes()[output] != (Scope::Immutable { iteration: scope })
                {
                    return Err(BAD);
                }
                known.set(cell, false)?;
                known.set(output, true)?;
            }
            Action::HistogramQueryStep { collection, step } => {
                use super::NativeHistogramQueryStepKind as K;
                let data = &plan.collections()[*collection as usize];
                let super::NativeCollectionResult::GuardedHistogramQuery(sink) = data.result()
                else {
                    return Err(BAD);
                };
                let step = sink.steps().get(*step as usize).ok_or(BAD)?;
                let cell = result_cell(plan, *collection)?;
                if !known[cell] || known[data.output().get() as usize] {
                    return Err(BAD);
                }
                read(sink.query(), &known)?;
                for value in step
                    .operands()
                    .iter()
                    .filter(|value| **value != sink.query())
                {
                    if known[value.get() as usize] {
                        return Err(BAD);
                    }
                }
                if let Some(output) = step.output() {
                    let output = output.get() as usize;
                    if known[output]
                        || plan.value_scopes()[output] != (Scope::Immutable { iteration: scope })
                    {
                        return Err(BAD);
                    }
                    if matches!(step.kind(), K::Membership | K::Lookup) {
                        known.set(output, true)?;
                    }
                    // Every other semantic result is deliberately left absent.
                }
                if matches!(step.kind(), K::Cleanup) {
                    known.set(cell, false)?;
                }
            }
            Action::Scalar(action) => {
                let output = match action {
                    Scalar::Primitive {
                        operands, output, ..
                    } => {
                        for &value in operands {
                            read(value, &known)?;
                        }
                        Some(*output)
                    }
                    Scalar::Copy { source, output } => {
                        read(*source, &known)?;
                        Some(*output)
                    }
                    Scalar::None => None,
                };
                if let Some(output) = output {
                    let ordinal = output.get() as usize;
                    if known[ordinal]
                        || plan.value_scopes()[ordinal] != (Scope::Immutable { iteration: scope })
                    {
                        return Err(BAD);
                    }
                    known.set(ordinal, true)?;
                }
            }
        }
        if let Some((loop_id, 4)) = roles[id] {
            let Loop::Tail(tail) = plan.iteration(loop_id as usize) else {
                return Err(BAD);
            };
            read(tail.returned(), &known)?;
            if !known.same_suffix(&initial, plan.values().len()) {
                return Err(BAD);
            }
        }
        if let Terminator::Scalar(term) = block.terminator() {
            match term {
                Term::Branch { condition, .. } => read(condition, &known)?,
                Term::LiteralBranch { left, right, .. } => {
                    read(left, &known)?;
                    read(right, &known)?;
                }
                Term::Complete => {
                    if known.any_suffix(plan.values().len()) {
                        return Err(BAD);
                    }
                    for (output, ty) in plan.output_values().chain(plan.effect_values()) {
                        read(output, &known)?;
                        if plan.values()[output.get() as usize] != *ty {
                            return Err(BAD);
                        }
                    }
                }
                _ => {}
            }
        }
        ends[ordinal] = known;
        for next in graph[ordinal].successors.into_iter().flatten() {
            graph[next].degree -= 1;
            if graph[next].degree == 0 {
                ready.push_back(next);
            }
        }
    }
    if seen != graph.len() {
        return Err(BAD);
    }
    Ok(())
}
fn collapsed_successors(
    plan: &impl ControlPlan,
    roles: &[Option<(u32, u8)>],
    id: usize,
) -> [Option<u32>; 2] {
    // Role 4 is assigned only to a checked tail finish. Role validation has
    // completed before either scope traversal asks for collapsed successors.
    if roles[id].is_some_and(|(_, role)| role == 4) {
        return [None, None];
    }
    match plan.blocks()[id].action() {
        Action::Initialize { iteration } => {
            [Some(plan.iteration(*iteration as usize).exit()), None]
        }
        Action::Latch { .. } => [None, None],
        _ => match plan.blocks()[id].terminator() {
            Terminator::Scalar(term) => scalar_successors(term),
            Terminator::Header { .. } => [None, None],
            Terminator::TailHeader { .. } => [None, None],
        },
    }
}
