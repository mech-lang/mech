//! Metadata-only native lowering of synchronous transitions, ordinary tail calls and
//! schema-directed structural observations. No source or resident evaluator.
use super::native_match_lowering::{Builder, Error, unsupported};
use crate::{
    CollectionPattern, ControlBlock, ControlOperationBody, ControlValue, MatchDeclaration,
    native_artifact::{
        NativeControlLoop, NativeIterationAction, NativeIterationTerminator,
        NativeIterationValueScope, NativeMatchAction, NativeMatchOrigin, NativeMatchTerminator,
        NativeMatchValue, NativeStructuralObservation, NativeStructuralStep, NativeTailLoop,
    },
};
use mech_core::{IntegerWidth, SchemaBody};
use std::collections::BTreeMap;

type ControlPattern = CollectionPattern<mech_core::SchemaId, crate::MatchPatternValue>;

pub(super) fn irrefutable_pattern(pattern: &ControlPattern) -> bool {
    match pattern {
        CollectionPattern::Wildcard | CollectionPattern::Bind { .. } => true,
        CollectionPattern::Tuple(items) => items.iter().all(irrefutable_pattern),
        _ => false,
    }
}

#[derive(Clone, Copy)]
pub(super) struct TailTarget {
    pub next: NativeMatchValue,
    pub latch: u32,
    pub ancestor: u8,
}
impl TailTarget {
    pub fn nested(self) -> Result<Self, Error> {
        Ok(Self {
            ancestor: self
                .ancestor
                .checked_add(1)
                .ok_or(Error::UnsupportedProgram {
                    feature: "native tail target depth",
                })?,
            ..self
        })
    }
}

/// Find calls to THIS lexical Match, including calls below child matches.
/// A child function's own recursion has a different ancestor and is not an
/// invitation to turn its caller into a loop.
pub(super) fn has_own_recur(declaration: &MatchDeclaration) -> bool {
    fn selected(declaration: &MatchDeclaration, ancestor: u8) -> bool {
        declaration.arms.iter().any(|arm| {
            arm.guard
                .iter()
                .chain(core::iter::once(&arm.body))
                .any(|block| {
                    block.operations.iter().any(|op| match &op.body {
                        ControlOperationBody::Recur(actual) => *actual == ancestor,
                        ControlOperationBody::Match(child) => ancestor
                            .checked_add(1)
                            .is_some_and(|ancestor| selected(child, ancestor)),
                        _ => false,
                    })
                })
        })
    }
    selected(declaration, 0)
}

/// A call that must resume its lexical body needs a frame. Matching a child
/// inherits tail position only when the parent returns its result directly.
pub(super) fn needs_return_frame(declaration: &MatchDeclaration) -> bool {
    fn selected(declaration: &MatchDeclaration, ancestor: u8, tail: bool) -> bool {
        declaration.arms.iter().any(|arm| {
            arm.guard.as_ref().is_some_and(|guard| block(guard, ancestor, false))
                || block(&arm.body, ancestor, tail)
        })
    }
    fn block(body: &ControlBlock, ancestor: u8, tail: bool) -> bool {
        body.operations.iter().enumerate().any(|(index, operation)| {
            let tail = tail && index + 1 == body.operations.len()
                && body.yield_value == (ControlValue::Local {
                    block: body.id,
                    node: operation.node,
                });
            match &operation.body {
                ControlOperationBody::Recur(depth) => *depth == ancestor && !tail,
                ControlOperationBody::Match(child) => ancestor.checked_add(1)
                    .is_some_and(|depth| selected(child, depth, tail)),
                _ => false,
            }
        })
    }
    selected(declaration, 0, true)
}

/// Inventories canonical scalar constants read by the outlined body.
pub(super) fn recursive_scalar_constants(
    declaration: &MatchDeclaration,
) -> std::collections::BTreeSet<mech_core::ConstantId> {
    use crate::{MatchPattern, MatchPatternValue};
    use mech_core::ConstantId;
    use std::collections::BTreeSet;
    fn collect(declaration: &MatchDeclaration, result: &mut BTreeSet<ConstantId>) {
        for arm in &declaration.arms {
            match &arm.pattern {
                MatchPattern::Literal(id)
                | MatchPattern::Structural(CollectionPattern::Equal(MatchPatternValue::Literal(id))) => {
                    result.insert(*id);
                }
                _ => {}
            }
            for block in arm.guard.iter().chain(core::iter::once(&arm.body)) {
                for operation in &block.operations {
                    if let ControlOperationBody::Match(child) = &operation.body {
                        collect(child, result);
                    }
                    for value in operation.inputs.iter() {
                        if let ControlValue::Constant(id) = value {
                            result.insert(*id);
                        }
                    }
                }
                if let ControlValue::Constant(id) = block.yield_value {
                    result.insert(id);
                }
            }
        }
    }
    let mut result = BTreeSet::new();
    collect(declaration, &mut result);
    result
}

/// Only the exact last operation and exact selected local result may be
/// replaced by a backedge. An unused/observable operation after recursion, a
/// different yield or a different lexical target stays unsupported.
/// This prefix is a compiler view of unchanged canonical operation identities;
/// leaf selection still rederives each site from the original artifact.
pub(super) fn tail_prefix(
    block: &ControlBlock,
    expected_ancestor: u8,
) -> Result<Option<ControlBlock>, Error> {
    let Some(last) = block.operations.last() else {
        return Ok(None);
    };
    let ControlOperationBody::Recur(ancestor) = &last.body else {
        return Ok(None);
    };
    if *ancestor != expected_ancestor
        || last.inputs.len() != 1
        || block.yield_value
            != (ControlValue::Local {
                block: block.id,
                node: last.node,
            })
        || block.operations[..block.operations.len() - 1]
            .iter()
            .any(|op| matches!(op.body, ControlOperationBody::Recur(_)))
    {
        return Err(Error::UnsupportedProgram {
            feature: "non-tail or foreign native Recur",
        });
    }
    Ok(Some(ControlBlock {
        id: block.id,
        parameters: block.parameters.clone(),
        operations: block.operations[..block.operations.len() - 1].into(),
        yield_value: last.inputs[0],
    }))
}

impl Builder<'_> {
    fn native_bool_value(&mut self, owner: mech_core::NodeId) -> Result<NativeMatchValue, Error> {
        let id = self
            .artifact
            .schemas()
            .entries()
            .enumerate()
            .find(|(_, entry)| {
                entry.schema().body() == &SchemaBody::Bool
                    && entry.schema().dimension_parameters().is_empty()
            })
            .and_then(|(index, _)| u32::try_from(index).ok())
            .map(mech_core::SchemaId::new)
            .ok_or(Error::InvalidBinding { node: Some(owner) })?;
        self.value(self.type_for_schema(id)?)
    }

    pub(super) fn managed_literal_branch(
        &mut self,
        at: NativeMatchOrigin,
        source: NativeMatchValue,
        peer: NativeMatchValue,
        entry: u32,
        yes: u32,
        no: u32,
    ) -> Result<(), Error> {
        if self.ty(source) == self.ty(peer)
            && matches!(self.ty(source).definition().body(), SchemaBody::Option(_))
            && self.constants.iter().any(|(id, value)| {
                *value == peer
                    && self
                        .artifact
                        .constants()
                        .get(*id)
                        .is_some_and(|v| matches!(v.data(), mech_core::ValueData::Option(None)))
            })
        {
            let present = self.structural_guard(
                at,
                source,
                &[],
                entry,
                yes,
                NativeStructuralObservation::OptionPresent,
            )?;
            self.link(present, no);
            return Ok(());
        }
        if self.ty(source) != self.ty(peer)
            || self.ty(source).definition().body() != &SchemaBody::String
            || !self
                .ty(source)
                .definition()
                .dimension_parameters()
                .is_empty()
        {
            return Err(unsupported(at.node(), "non-String managed literal pattern"));
        }
        let condition = self.native_bool_value(at.node())?;
        let test = self.block(at, NativeMatchAction::None)?;
        self.blocks[test as usize].action = NativeIterationAction::Structural {
            source,
            path: Box::new([]),
            observation: NativeStructuralObservation::StringEqual { peer },
            output: condition,
        };
        self.blocks[test as usize].terminator =
            NativeMatchTerminator::Branch { condition, yes, no }.into();
        self.link(entry, test);
        Ok(())
    }

    pub(super) fn tail_match(
        &mut self,
        at: NativeMatchOrigin,
        declaration: &MatchDeclaration,
        arguments: &[NativeMatchValue],
        output: NativeMatchValue,
    ) -> Result<(u32, u32), Error> {
        let owner = at.node();
        if self.loop_depth >= crate::MAX_CONTROL_DEPTH {
            return Err(unsupported(owner, "native tail-loop depth"));
        }
        let seed = *arguments
            .get(declaration.scrutinee as usize)
            .ok_or(Error::InvalidBinding { node: Some(owner) })?;
        // A sticky/partial Match is not silently turned into a stateless
        // failure. Prove each enum state or an ordinary argument value has an
        // unguarded irrefutable arm, independently of descriptive source notes.
        let total = match self.ty(seed).definition().body() {
            SchemaBody::Enum { variants, .. } => (0..variants.len()).all(|ordinal|
                declaration.arms.iter().any(|arm| arm.guard.is_none() && matches!(&arm.pattern,
                    crate::MatchPattern::Structural(CollectionPattern::Enum { ordinal: actual, payload })
                        if *actual as usize == ordinal && payload.as_deref().is_none_or(irrefutable_pattern)))),
            // Ordinary tail-recursive functions carry their actual argument
            // tuple/scalar. An unguarded irrefutable arm proves the same total
            // match contract without manufacturing a nominal enum in source.
            _ => declaration.arms.iter().any(|arm| arm.guard.is_none() && match &arm.pattern {
                crate::MatchPattern::Wildcard | crate::MatchPattern::Bind => true,
                crate::MatchPattern::Structural(pattern) => crate::artifact::structurally_irrefutable_for_schema(self.artifact.schemas(), pattern, self.ty(seed).definition()),
                _ => false,
            }),
        };
        if !total {
            return Err(unsupported(
                owner,
                "native tail Match is not structurally total",
            ));
        }
        for arm in &declaration.arms {
            let _ = tail_prefix(&arm.body, 0)?;
        }
        let id = u32::try_from(self.iterations.len())
            .map_err(|_| Error::InvalidBinding { node: Some(owner) })?;
        let parent = self.current_iteration;
        self.iterations.push(None);
        let initialize = self.block(at, NativeMatchAction::None)?;
        self.blocks[initialize as usize].action =
            NativeIterationAction::Initialize { iteration: id };
        self.current_iteration = Some(id);
        self.loop_depth += 1;
        let lowered: Result<_, Error> = (|| {
            let carrier = self.value(self.ty(seed).clone())?;
            self.value_scopes[carrier.get() as usize] =
                NativeIterationValueScope::Carrier { iteration: id };
            let next = self.value(self.ty(seed).clone())?;
            let returned = self.value(self.ty(output).clone())?;
            let header = self.block(at, NativeMatchAction::None)?;
            let latch = self.block(at, NativeMatchAction::None)?;
            self.blocks[latch as usize].action = NativeIterationAction::Latch { iteration: id };
            let mut args = arguments.to_vec();
            args[declaration.scrutinee as usize] = carrier;
            let (body, finish) = self.matched_body(
                at,
                declaration,
                &args,
                returned,
                Some(TailTarget {
                    next,
                    latch,
                    ancestor: 0,
                }),
            )?;
            self.blocks[header as usize].terminator = NativeIterationTerminator::TailHeader {
                iteration: id,
                body,
            };
            self.link(latch, header);
            Ok((carrier, next, returned, header, body, latch, finish))
        })();
        self.loop_depth -= 1;
        self.current_iteration = parent;
        let (carrier, next, returned, header, body, latch, finish) = lowered?;
        let exit = self.block(
            at,
            NativeMatchAction::Copy {
                source: returned,
                output,
            },
        )?;
        self.link(finish, exit);
        self.link(initialize, header);
        self.iterations[id as usize] = Some(NativeControlLoop::Tail(NativeTailLoop {
            origin: at,
            parent,
            seed,
            carrier,
            next,
            returned,
            result: output,
            initialize,
            header,
            body,
            latch,
            finish,
            exit,
        }));
        Ok((initialize, exit))
    }

    /// Return a success block, with every failed tag test branching directly
    /// to the next ordered arm. Projection runs only after its owning tag test.
    pub(super) fn structural_pattern(
        &mut self,
        at: NativeMatchOrigin,
        pattern: &ControlPattern,
        source: NativeMatchValue,
        entry: u32,
        failed: u32,
        bindings: &mut BTreeMap<u32, NativeMatchValue>,
    ) -> Result<u32, Error> {
        let body = self.ty(source).definition().body().clone();
        self.structural_walk(
            at,
            pattern,
            source,
            &body,
            &mut Vec::new(),
            entry,
            failed,
            bindings,
            0,
        )
    }

    fn structural_guard(
        &mut self,
        at: NativeMatchOrigin,
        source: NativeMatchValue,
        path: &[NativeStructuralStep],
        entry: u32,
        failed: u32,
        observation: NativeStructuralObservation,
    ) -> Result<u32, Error> {
        let condition = self.native_bool_value(at.node())?;
        let test = self.block(at, NativeMatchAction::None)?;
        self.blocks[test as usize].action = NativeIterationAction::Structural {
            source,
            path: path.into(),
            observation,
            output: condition,
        };
        self.link(entry, test);
        let success = self.block(at, NativeMatchAction::None)?;
        self.blocks[test as usize].terminator = NativeMatchTerminator::Branch {
            condition,
            yes: success,
            no: failed,
        }
        .into();
        Ok(success)
    }

    fn structural_walk(
        &mut self,
        at: NativeMatchOrigin,
        pattern: &ControlPattern,
        source: NativeMatchValue,
        body: &SchemaBody,
        path: &mut Vec<NativeStructuralStep>,
        mut tail: u32,
        failed: u32,
        bindings: &mut BTreeMap<u32, NativeMatchValue>,
        depth: usize,
    ) -> Result<u32, Error> {
        let owner = at.node();
        if depth > crate::MAX_CONTROL_DEPTH {
            return Err(unsupported(owner, "native structural pattern depth"));
        }
        match pattern {
            CollectionPattern::Wildcard => {}
            CollectionPattern::Bind { local, schema } => {
                let ty = self.type_for_schema(*schema)?;
                if let SchemaBody::Option(payload) = body
                    && ty.definition().body() == payload.as_ref()
                {
                    let present = self.structural_guard(at, source, path, tail, failed,
                        NativeStructuralObservation::OptionPresent)?;
                    path.push(NativeStructuralStep::OptionPayload {});
                    let result = self.structural_walk(at, pattern, source, payload, path, present,
                        failed, bindings, depth + 1);
                    path.pop();
                    return result;
                }
                if !crate::native_artifact::structural_values::carrier_component_matches(
                    ty.definition().body(),
                    body,
                ) {
                    return Err(unsupported(owner, "incompatible structural native binding"));
                }
                if *body != SchemaBody::UnsignedInteger(IntegerWidth::W64)
                    && !crate::native_artifact::structural_values::supported(body)
                {
                    return Err(unsupported(
                        owner,
                        "structural child requires a native draft expansion witness",
                    ));
                }
                let output = self.value(ty)?;
                if bindings.insert(*local, output).is_some() {
                    return Err(Error::InvalidBinding { node: Some(owner) });
                }
                let block = self.block(at, NativeMatchAction::None)?;
                self.blocks[block as usize].action = NativeIterationAction::Structural {
                    source,
                    path: path.clone().into(),
                    observation: if *body == SchemaBody::UnsignedInteger(IntegerWidth::W64) {
                        NativeStructuralObservation::U64
                    } else {
                        NativeStructuralObservation::CanonicalValue
                    },
                    output,
                };
                self.link(tail, block);
                tail = block;
            }
            CollectionPattern::Tuple(items) => {
                let SchemaBody::Tuple(fields) = body else {
                    return Err(Error::InvalidBinding { node: Some(owner) });
                };
                if fields.len() != items.len() {
                    return Err(Error::InvalidBinding { node: Some(owner) });
                }
                for (ordinal, (item, field)) in items.iter().zip(fields).enumerate() {
                    path.push(NativeStructuralStep::TupleItem {
                        ordinal: u32::try_from(ordinal)
                            .map_err(|_| Error::InvalidBinding { node: Some(owner) })?,
                    });
                    tail = self.structural_walk(
                        at,
                        item,
                        source,
                        field,
                        path,
                        tail,
                        failed,
                        bindings,
                        depth + 1,
                    )?;
                    path.pop();
                }
            }
            CollectionPattern::Equal(value) => {
                let peer = match value {
                    crate::MatchPatternValue::Literal(id) => self.constants.get(id),
                    crate::MatchPatternValue::Binding(local) => bindings.get(local),
                    crate::MatchPatternValue::Input(_) => None,
                }
                .copied()
                .ok_or_else(|| unsupported(owner, "native structural equality source"))?;
                let scalar = self.ty(peer).scalar().is_some();
                if (!scalar && body != &SchemaBody::String) || self.ty(peer).definition().body() != body {
                    return Err(unsupported(owner, "native non-scalar structural equality"));
                }
                let projected = self.value(self.ty(peer).clone())?;
                let select = self.block(at, NativeMatchAction::None)?;
                self.blocks[select as usize].action = NativeIterationAction::Structural {
                    source,
                    path: path.clone().into(),
                    observation: if *body == SchemaBody::UnsignedInteger(IntegerWidth::W64) {
                        NativeStructuralObservation::U64
                    } else {
                        NativeStructuralObservation::CanonicalValue
                    },
                    output: projected,
                };
                self.link(tail, select);
                let success = self.block(at, NativeMatchAction::None)?;
                if scalar {
                    self.blocks[select as usize].terminator = NativeMatchTerminator::LiteralBranch {
                        left: projected,
                        right: peer,
                        yes: success,
                        no: failed,
                    }
                    .into();
                } else {
                    self.managed_literal_branch(at, projected, peer, select, success, failed)?;
                }
                tail = success;
            }
            CollectionPattern::Enum { ordinal, payload } => {
                let SchemaBody::Enum { variants, .. } = body else {
                    return Err(Error::InvalidBinding { node: Some(owner) });
                };
                let variant = variants
                    .get(*ordinal as usize)
                    .ok_or(Error::InvalidBinding { node: Some(owner) })?;
                tail = self.structural_guard(at, source, path, tail, failed,
                    NativeStructuralObservation::EnumOrdinal { ordinal: *ordinal })?;
                match (payload.as_deref(), variant.payload.as_ref()) {
                    (None, None) => {}
                    (Some(pattern), Some(expected)) => {
                        path.push(NativeStructuralStep::EnumPayload { ordinal: *ordinal });
                        tail = self.structural_walk(
                            at,
                            pattern,
                            source,
                            expected,
                            path,
                            tail,
                            failed,
                            bindings,
                            depth + 1,
                        )?;
                        path.pop();
                    }
                    _ => return Err(Error::InvalidBinding { node: Some(owner) }),
                }
            }
            CollectionPattern::Array { prefix, rest: None, suffix } => {
                let element = crate::native_artifact::structural_values::sequence_pattern_element(body)
                    .ok_or_else(|| unsupported(owner, "native array pattern element kind"))?;
                let length = prefix.len().checked_add(suffix.len())
                    .and_then(|length| u32::try_from(length).ok())
                    .ok_or(Error::InvalidBinding { node: Some(owner) })?;
                tail = self.structural_guard(
                    at, source, path, tail, failed,
                    NativeStructuralObservation::SequenceLength { length },
                )?;
                for (ordinal, item) in prefix.iter().chain(suffix.iter()).enumerate() {
                    if matches!(item, CollectionPattern::Wildcard) {
                        continue;
                    }
                    let value = self.value(self.fixed_element_type(element, at)?)?;
                    let select = self.block(at, NativeMatchAction::None)?;
                    self.blocks[select as usize].action = NativeIterationAction::Structural {
                        source,
                        path: path.clone().into(),
                        observation: NativeStructuralObservation::SequenceElement {
                            ordinal: ordinal as u32,
                        },
                        output: value,
                    };
                    self.link(tail, select);
                    tail = self.structural_walk(
                        at, item, value, element, &mut Vec::new(), select, failed, bindings, depth + 1,
                    )?;
                }
            }
            _ => return Err(unsupported(owner, "native array pattern requires a fixed extent")),
        }
        Ok(tail)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ControlBlockId, ControlOperation};
    use mech_core::{ConstantId, SchemaId};

    fn terminal() -> ControlBlock {
        let id = ControlBlockId(3);
        ControlBlock {
            id,
            parameters: Box::new([]),
            operations: vec![ControlOperation {
                node: 0,
                body: ControlOperationBody::Recur(0),
                inputs: vec![ControlValue::Constant(ConstantId::new(0))].into(),
                schema: SchemaId::new(1),
            }]
            .into(),
            yield_value: ControlValue::Local { block: id, node: 0 },
        }
    }

    #[test]
    fn exact_final_recur_prefix_preserves_the_real_canonical_argument() {
        let block = terminal();
        let prefix = tail_prefix(&block, 0).unwrap().unwrap();
        assert_eq!(prefix.id, block.id);
        assert!(prefix.operations.is_empty());
        assert_eq!(prefix.yield_value, block.operations[0].inputs[0]);
        assert_eq!(block.operations.len(), 1);
    }

    #[test]
    fn recur_cannot_discard_a_different_selected_result_or_call_a_foreign_ancestor() {
        let mut wrong_yield = terminal();
        wrong_yield.yield_value = ControlValue::Constant(ConstantId::new(0));
        assert!(tail_prefix(&wrong_yield, 0).is_err());
        let mut foreign = terminal();
        foreign.operations[0].body = ControlOperationBody::Recur(1);
        assert!(tail_prefix(&foreign, 0).is_err());
        let nested = tail_prefix(&foreign, 1).unwrap().unwrap();
        assert_eq!(nested.yield_value, foreign.operations[0].inputs[0]);
        assert!(tail_prefix(&foreign, 2).is_err());
        let mut malformed = terminal();
        malformed.operations[0].inputs = Box::new([]);
        assert!(tail_prefix(&malformed, 0).is_err());
    }

    #[test]
    fn a_previous_recursive_call_is_not_swallowed_by_a_later_tail_call() {
        let mut block = terminal();
        let mut last = block.operations[0].clone();
        last.node = 1;
        block.operations = vec![block.operations[0].clone(), last].into();
        block.yield_value = ControlValue::Local {
            block: block.id,
            node: 1,
        };
        assert!(tail_prefix(&block, 0).is_err());
    }
}
