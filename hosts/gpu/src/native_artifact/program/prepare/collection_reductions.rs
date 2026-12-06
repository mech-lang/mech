//! Recognize the complete nested collection, including both loop backedges and
//! the sole use of the filtered matrix. Names and source locations are irrelevant.
use mech_engine::ComprehensionKind;
use mech_engine::native_artifact::{
    NativeCollectionLoop, NativeCollectionPrimitive as P, NativeCollectionResult,
    NativeCollectionSource, NativeControlLoop, NativeIterationAction as A,
    NativeIterationTerminator as T, NativeMatchAction, NativeMatchTerminator as End,
    NativeMatchValue as V, NativeProgramArtifactPlan as Plan, NativeProgramFacts as Facts,
    NativeProgramReadRole as Read, NativeScalarOp, NativeStructuralObservation,
    NativeStructuralStep,
};
use mech_engine::resident::collection_reductions::{CountKeyKind, unrestricted_row};

#[derive(Debug, Clone, Copy)]
pub(in crate::native_artifact) struct Region {
    pub header: u32,
    pub iteration: u32,
    pub collection: u32,
    pub keys: V,
    pub operation: Operation,
}
#[derive(Debug, Clone, Copy)]
pub(in crate::native_artifact) enum Operation {
    Count(CountKeyKind),
    Repeat(u64),
    PresentU64,
    Gather,
    AdjacentChanges,
}
fn jump(plan: &Plan, site: u32) -> Option<u32> {
    match plan.blocks().get(site as usize)?.terminator() {
        T::Scalar(End::Jump(to)) => Some(to),
        _ => None,
    }
}
// Skip only empty unconditional bridges. A bounded walk declines cyclic CFGs.
pub(in crate::native_artifact) fn after(plan: &Plan, site: u32) -> Option<u32> {
    let mut to = jump(plan, site)?;
    for _ in 0..8 {
        let block = plan.blocks().get(to as usize)?;
        if !matches!(block.action(), A::Scalar(NativeMatchAction::None))
            || !matches!(block.terminator(), T::Scalar(End::Jump(_)))
        {
            return Some(to);
        }
        to = jump(plan, to)?;
    }
    None
}
pub(in crate::native_artifact) fn generator(plan: &Plan, id: u32) -> Option<(u32, &NativeCollectionLoop)> {
    let c = plan.collections().get(id as usize)?;
    let &[iteration] = c.generators() else {
        return None;
    };
    let NativeControlLoop::Collection(g) = plan.iterations().get(iteration as usize)? else {
        return None;
    };
    if c.kind() != ComprehensionKind::Matrix
        || !matches!(c.result(), NativeCollectionResult::Materialized)
        || g.collection() != id
        || after(plan, g.initialize())? != g.header()
        || after(plan, g.latch())? != g.header()
        || after(plan, g.exit())? != c.finish()
        || after(plan, c.push())? != g.latch()
        || !matches!(plan.blocks()[g.body() as usize].action(), A::CollectionElement { iteration: i } if *i == iteration)
    {
        return None;
    }
    Some((iteration, g))
}
/// Identity matrix comprehension over the canonical iteration order of a set or matrix.
pub(in crate::native_artifact) fn identity_source(plan: &Plan, id: u32) -> Option<V> {
    let c = plan.collections().get(id as usize)?;
    let (_, g) = generator(plan, id)?;
    let NativeCollectionSource::Value(source) = g.source() else { return None; };
    let element = g.element()?;
    if after(plan, c.begin())? != g.initialize()
        || after(plan, g.body())? != c.push()
        || !matches!(plan.blocks()[c.push() as usize].action(), A::CollectionPush { collection, value } if *collection == id && *value == element)
    {
        return None;
    }
    Some(*source)
}

fn available_before(plan: &Plan, facts: &Facts<'_>, value: V, header: u32) -> Option<bool> {
    if let [definition] = facts.definition_sites(value.get()).ok()? {
        if definition.iteration().is_none()
            && (definition.site().is_none()
                || facts.strictly_dominates(definition.site()?, header).ok()?)
        {
            return Some(true);
        }
    }
    // A materialized collection publishes exactly once at its finish. The
    // element and builder writes belonging to its construction are not SSA
    // definitions of a location inside the consumer's loop.
    for producer in plan.collections() {
        if producer.output() == value
            && producer.parent().is_none()
            && producer.parent_collection().is_none()
            && facts.strictly_dominates(producer.finish(), header).ok()?
        {
            return Some(true);
        }
    }
    Some(false)
}
fn match_outer(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Region> {
    let outer = &plan.collections()[id as usize];
    let (iteration, g) = generator(plan, id)?;
    let NativeCollectionSource::Value(_) = g.source() else {
        return None;
    };
    if after(plan, outer.begin())? != g.initialize() {
        return None;
    }
    let probe = g.element()?;
    let inner_begin = after(plan, g.body())?;
    let A::CollectionBegin {
        collection: inner_id,
    } = plan.blocks()[inner_begin as usize].action()
    else {
        return None;
    };
    let inner = &plan.collections()[*inner_id as usize];
    let (_, h) = generator(plan, *inner_id)?;
    if after(plan, inner.begin())? != h.initialize()
        || inner.begin() != inner_begin
        || inner.parent_collection() != Some(id)
        || h.parent() != Some(iteration)
    {
        return None;
    }
    let NativeCollectionSource::Value(keys) = h.source() else {
        return None;
    };
    let key = h.element()?;
    let predicate = after(plan, h.body())?;
    let block = &plan.blocks()[predicate as usize];
    let (kind, operands, output) = match block.action() {
        A::LibraryCall {
            template,
            operands,
            output,
        } if template.primitive() == P::StringEqual => (CountKeyKind::String, operands, output),
        A::Scalar(NativeMatchAction::Primitive {
            op: NativeScalarOp::U64Eq,
            operands,
            output,
        }) => (CountKeyKind::U64, operands, output),
        _ => return None,
    };
    if !(operands.as_ref() == [key, probe] || operands.as_ref() == [probe, key])
        || !unrestricted_row(
            plan.values()[inner.output().get() as usize].definition(),
            kind,
        )
        || ![key, probe]
            .into_iter()
            .all(|value| kind.matches(plan.values()[value.get() as usize].definition().body()))
    {
        return None;
    }
    let T::Scalar(End::Branch { condition, yes, no }) = block.terminator() else {
        return None;
    };
    if condition != *output || no != h.latch() {
        return None;
    }
    let yes = if yes == inner.push() {
        yes
    } else if matches!(
        plan.blocks()[yes as usize].action(),
        A::Scalar(NativeMatchAction::None)
    ) {
        after(plan, yes)?
    } else {
        return None;
    };
    if yes != inner.push()
        || !matches!(plan.blocks()[yes as usize].action(), A::CollectionPush { collection, value } if *collection == *inner_id && *value == key)
    {
        return None;
    }
    let length = after(plan, inner.finish())?;
    let A::LibraryCall {
        template,
        operands,
        output: count,
    } = plan.blocks()[length as usize].action()
    else {
        return None;
    };
    if template.primitive() != P::SequenceLength
        || operands.as_ref() != [inner.output()]
        || after(plan, length)? != outer.push()
        || !matches!(plan.blocks()[outer.push() as usize].action(), A::CollectionPush {collection, value} if *collection == id && value == count)
    {
        return None;
    }
    if facts.read_roles(inner.output()).ok()? != [Read::Action(length)]
        || facts.read_roles(*count).ok()? != [Read::Action(outer.push())]
        || facts.read_roles(*output).ok()? != [Read::Terminator(predicate)]
        || facts
            .read_roles(probe)
            .ok()?
            .iter()
            .any(|r| *r != Read::Action(predicate))
        || facts
            .read_roles(key)
            .ok()?
            .iter()
            .any(|r| !matches!(r, Read::Action(s) if *s == predicate || *s == inner.push()))
    {
        return None;
    }
    // The inner sequence must exist before the outer iteration. A value
    // produced in its body cannot be hoisted to the collection header.
    if !available_before(plan, facts, *keys, g.header())? {
        return None;
    }
    Some(Region {
        header: g.header(),
        iteration,
        collection: id,
        keys: *keys,
        operation: Operation::Count(kind),
    })
}

// A matrix projection has a closed, single-generator CFG. Only a maintained
// scalar access on a String row can be implemented as a borrowed slice lookup.
fn string_read(plan: &Plan, site: u32, index: V) -> Option<(V, V)> {
    let A::LibraryCall {
        template,
        operands,
        output,
    } = plan.blocks()[site as usize].action()
    else {
        return None;
    };
    let &[matrix, subscript] = operands.as_ref() else {
        return None;
    };
    if template.primitive() != P::MatrixScalarAccess || subscript != index {
        return None;
    }
    let schema = plan.values()[matrix.get() as usize].definition();
    use mech_core::{DimensionExpr as D, SchemaBody as S};
    if !matches!(schema.body(), S::Matrix { element, dimensions }
        if element.as_ref() == &S::String && matches!(dimensions.as_ref(), [D::Constant(1), _] | [_, D::Constant(1)]))
    {
        return None;
    }
    Some((matrix, *output))
}
fn has_constant(plan: &Plan, value: V, expected: u64) -> bool {
    plan.constants().iter().any(|c| {
        c.value() == value
            && matches!(c.constant().data(), mech_core::ValueData::U64(n) if *n == expected)
    })
}
fn projection(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Region> {
    let (iteration, g) = generator(plan, id)?;
    let c = &plan.collections()[id as usize];
    let index = g.element()?;
    let first = after(plan, g.body())?;
    let (keys, current) = string_read(plan, first, index)?;
    let (operation, push, yielded) = match g.source() {
        NativeCollectionSource::Value(_) => {
            if after(plan, c.begin())? != g.initialize()
                || facts.read_roles(index).ok()? != [Read::Action(first)]
                || facts.read_roles(current).ok()? != [Read::Action(c.push())]
            {
                return None;
            }
            (Operation::Gather, after(plan, first)?, current)
        }
        NativeCollectionSource::U64Range(cursor) => {
            // The range and its length operation execute at their original sites.
            let sub = after(plan, first)?;
            let A::Scalar(NativeMatchAction::Primitive {
                op: mech_engine::native_artifact::NativeScalarOp::U64Sub,
                operands,
                output: previous_index,
            }) = plan.blocks()[sub as usize].action()
            else {
                return None;
            };
            let &[left, delta] = operands.as_ref() else {
                return None;
            };
            if left != index
                || !has_constant(plan, delta, 1)
                || !has_constant(plan, cursor.operands()[0], 2)
            {
                return None;
            }
            let previous_read = after(plan, sub)?;
            let (other, previous) = string_read(plan, previous_read, *previous_index)?;
            let predicate = after(plan, previous_read)?;
            let block = &plan.blocks()[predicate as usize];
            let A::LibraryCall {
                template,
                operands,
                output: pred,
            } = block.action()
            else {
                return None;
            };
            let T::Scalar(End::Branch { condition, yes, no }) = block.terminator() else {
                return None;
            };
            if keys != other
                || template.primitive() != P::StringNotEqual
                || !(operands.as_ref() == [current, previous]
                    || operands.as_ref() == [previous, current])
                || condition != *pred
                || no != g.latch()
            {
                return None;
            }
            let selected = if matches!(
                plan.blocks()[yes as usize].action(),
                A::Scalar(NativeMatchAction::None)
            ) {
                after(plan, yes)?
            } else {
                yes
            };
            let (push, value) = if selected == c.push() {
                (selected, current)
            } else {
                let (source, value) = string_read(plan, selected, index)?;
                if source != keys || facts.read_roles(value).ok()? != [Read::Action(c.push())] {
                    return None;
                }
                (after(plan, selected)?, value)
            };
            for (value, consumer) in [
                (*previous_index, Read::Action(previous_read)),
                (previous, Read::Action(predicate)),
                (*pred, Read::Terminator(predicate)),
            ] {
                if facts.read_roles(value).ok()? != [consumer] {
                    return None;
                }
            }
            if facts.read_roles(current).ok()?.iter().any(|r| {
                *r != Read::Action(predicate) && !(value == current && *r == Read::Action(c.push()))
            }) || facts.read_roles(index).ok()?.iter().any(
                |r| !matches!(r, Read::Action(s) if *s == first || *s == sub || *s == selected),
            ) {
                return None;
            }
            (Operation::AdjacentChanges, push, value)
        }
    };
    if push != c.push()
        || !matches!(plan.blocks()[push as usize].action(), A::CollectionPush { collection, value } if *collection == id && *value == yielded)
    {
        return None;
    }
    if !available_before(plan, facts, keys, g.header())? {
        return None;
    }
    Some(Region {
        header: g.header(),
        iteration,
        collection: id,
        keys,
        operation,
    })
}

fn repeat(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Region> {
    let (iteration, g) = generator(plan, id)?;
    let c = &plan.collections()[id as usize];
    let NativeCollectionSource::Value(keys) = g.source() else {
        return None;
    };
    let mech_core::SchemaBody::Matrix { element, .. } =
        plan.values()[keys.get() as usize].definition().body()
    else {
        return None;
    };
    let A::CollectionPush { collection, value } = plan.blocks()[c.push() as usize].action() else {
        return None;
    };
    if element.as_ref() != &mech_core::SchemaBody::String
        || *collection != id
        || after(plan, c.begin())? != g.initialize()
        || after(plan, g.body())? != c.push()
    {
        return None;
    }
    if let Some(local) = g.element()
        && !facts.read_roles(local).ok()?.is_empty()
    {
        return None;
    }
    let constant = plan
        .constants()
        .iter()
        .find(|entry| entry.value() == *value)?;
    let mech_core::ValueData::U64(word) = constant.constant().data() else {
        return None;
    };
    Some(Region {
        header: g.header(),
        iteration,
        collection: id,
        keys: *keys,
        operation: Operation::Repeat(*word),
    })
}

/// A typed binding of a present U64, followed only by yielding that payload.
fn present_u64(plan: &Plan, facts: &Facts<'_>, id: u32) -> Option<Region> {
    let (iteration, g) = generator(plan, id)?;
    let c = &plan.collections()[id as usize];
    let NativeCollectionSource::Value(keys) = g.source() else {
        return None;
    };
    let optional = g.element()?;
    let schema = |v: V| plan.values()[v.get() as usize].definition();
    if after(plan, c.begin())? != g.initialize()
        || !unrestricted_row(schema(c.output()), CountKeyKind::U64)
        || !matches!(schema(optional).body(), mech_core::SchemaBody::Option(payload)
            if CountKeyKind::U64.matches(payload))
    {
        return None;
    }
    let test = after(plan, g.body())?;
    let test_block = &plan.blocks()[test as usize];
    let A::Structural {
        source,
        path,
        observation: NativeStructuralObservation::OptionPresent,
        output: present,
    } = test_block.action()
    else {
        return None;
    };
    let T::Scalar(End::Branch { condition, yes, no }) = test_block.terminator() else {
        return None;
    };
    if *source != optional || !path.is_empty() || condition != *present || no != g.latch() {
        return None;
    }
    let load = if matches!(plan.blocks()[yes as usize].action(), A::Scalar(NativeMatchAction::None)) {
        after(plan, yes)?
    } else {
        yes
    };
    let A::Structural {
        source,
        path,
        observation: NativeStructuralObservation::U64,
        output: payload,
    } = plan.blocks()[load as usize].action()
    else {
        return None;
    };
    if *source != optional
        || path.as_ref() != [NativeStructuralStep::OptionPayload {}]
        || !CountKeyKind::U64.matches(schema(*payload).body())
        || after(plan, load)? != c.push()
        || !matches!(plan.blocks()[c.push() as usize].action(),
            A::CollectionPush { collection, value } if *collection == id && value == payload)
        || facts.read_roles(*present).ok()? != [Read::Terminator(test)]
        || facts.read_roles(*payload).ok()? != [Read::Action(c.push())]
        || facts
            .read_roles(optional)
            .ok()?
            .iter()
            .any(|role| !matches!(role, Read::Action(site) if *site == test || *site == load))
    {
        return None;
    }
    Some(Region {
        header: g.header(),
        iteration,
        collection: id,
        keys: *keys,
        operation: Operation::PresentU64,
    })
}

pub(in crate::native_artifact) fn derive(plan: &Plan) -> Box<[Region]> {
    let facts = plan.facts();
    (0..plan.collections().len())
        .filter_map(|i| {
            match_outer(plan, &facts, i as u32)
                .or_else(|| present_u64(plan, &facts, i as u32))
                .or_else(|| projection(plan, &facts, i as u32))
                .or_else(|| repeat(plan, &facts, i as u32))
        })
        .collect()
}
