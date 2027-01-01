//! Compiler-private whole-root bounds for source-order numeric transactions.
//! These are admission envelopes, never source iteration caps or actual debits.
use super::numeric_phase::{Forest, Guard, fixed_state::Source};
use mech_engine::native_artifact::{
    NativeBufferFrames, NativeIterationTerminator as Term, NativeMatchTerminator as Branch,
    NativeMatchValue, NativeProgramFacts, NativeProgramProducerRole, NativeScalarAggregates,
    NativeScalarKind, NativeScalarOp, NativeTailLoop,
};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::native_artifact) enum RootLimit {
    Constant(u64),
    /// An immutable typed input word, not an unevaluated in-loop expression.
    Capture(u32),
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::native_artifact) struct RootBound {
    pub iteration: u32,
    /// Original payload coordinate; the enum ordinal is not a payload field.
    pub field: usize,
    pub guard: usize,
    pub predicate: u32,
    pub tag: Option<u32>,
    pub terminal_tags: Vec<Option<u32>>,
    pub limit: RootLimit,
    pub padding: u64,
}

impl RootBound {
    /// The caller supplies the sealed input word only for `Capture`.
    /// Overflow declines the optimization before any private mutation.
    #[cfg(test)]
    pub fn checked_maximum(&self, capture: u64) -> Option<u64> {
        let limit = match self.limit {
            RootLimit::Constant(limit) => limit,
            RootLimit::Capture(_) => capture,
        };
        limit.checked_add(self.padding)
    }
}

fn immutable_limit(
    facts: &NativeProgramFacts<'_>,
    mut value: NativeMatchValue,
) -> Option<RootLimit> {
    let plan = facts.plan();
    let mut seen = BTreeSet::new();
    loop {
        if !seen.insert(value.get())
            || plan.values().get(value.get() as usize)?.scalar_kind() != Some(NativeScalarKind::U64)
        {
            return None;
        }
        if let Some(constant) = plan.constants().iter().find(|c| c.value() == value) {
            let mech_core::ValueData::U64(n) = constant.constant().data() else {
                return None;
            };
            return Some(RootLimit::Constant(*n));
        }
        let [definition] = facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        if definition.role() == NativeProgramProducerRole::Input && definition.site().is_none() {
            return Some(RootLimit::Capture(value.get()));
        }
        // Normalize an identity copy to its immutable input/constant. In
        // particular, never read a scalar produced later inside the phase at
        // transaction entry merely because that expression is loop invariant.
        value = facts.unique_identity_copy(value)?;
    }
}

/// Prove one forward unit-step source recurrence, including terminal tags.
/// Maps and reductions do not change this control proof; their exact effects,
/// source order and work/payment certificates are separate prerequisites.
pub(in crate::native_artifact) fn derive_root(
    facts: &NativeProgramFacts<'_>,
    numeric_maps: &super::numeric_maps::Layout,
    frames: &NativeBufferFrames,
    aggregates: &NativeScalarAggregates,
    tail: &NativeTailLoop,
) -> Result<RootBound, &'static str> {
    derive_root_from(facts, numeric_maps, frames, aggregates, tail, None)
}

pub(in crate::native_artifact) fn derive_root_after_write(
    facts: &NativeProgramFacts<'_>,
    numeric_maps: &super::numeric_maps::Layout,
    frames: &NativeBufferFrames,
    aggregates: &NativeScalarAggregates,
    tail: &NativeTailLoop,
    prefix: &super::numeric_phase::post_write::PostWrite,
) -> Result<RootBound, &'static str> {
    derive_root_from(facts, numeric_maps, frames, aggregates, tail, Some(prefix))
}

fn derive_root_from(
    facts: &NativeProgramFacts<'_>,
    numeric_maps: &super::numeric_maps::Layout,
    frames: &NativeBufferFrames,
    aggregates: &NativeScalarAggregates,
    tail: &NativeTailLoop,
    prefix: Option<&super::numeric_phase::post_write::PostWrite>,
) -> Result<RootBound, &'static str> {
    let plan = facts.plan();
    let forest = Forest::derive(facts, numeric_maps, tail)?;
    let loop_ = forest
        .loops
        .first()
        .ok_or("transaction root lacks a source traversal")?;
    let source = Source {
        facts,
        frames,
        tail,
        iteration: loop_.iteration,
    };
    let next = source
        .constructors(tail.next())
        .ok_or("transaction next state lacks exact framed constructors")?;
    let seeds = source
        .constructors(tail.seed())
        .ok_or("transaction seed lacks exact framed constructors")?;
    let tags = seeds
        .iter()
        .chain(&next)
        .map(|state| state.tag)
        .collect::<BTreeSet<_>>();
    let recurring = tags
        .iter()
        .copied()
        .filter(|&tag| prefix.is_none_or(|initial| tag != Some(initial.seed_tag)))
        .filter(|&tag| source.reaches(&forest, aggregates, loop_.latch, tag))
        .collect::<Vec<_>>();
    let [tag] = recurring.as_slice() else {
        return Err("transaction root requires exactly one recurring state");
    };
    let tag = *tag;
    if prefix.is_some_and(|p| tag != Some(p.recurring_tag)) {
        return Err("post-write recurrence has a different continuing state");
    }
    for &site in &loop_.sites {
        let conditions = match plan.blocks()[site].terminator() {
            Term::Scalar(Branch::Branch { condition, .. }) => vec![condition],
            Term::Scalar(Branch::LiteralBranch { left, right, .. }) => vec![left, right],
            _ => Vec::new(),
        };
        for predicate in conditions {
            let Some((no, yes)) = facts.boolean_branch_edges(site as u32, predicate) else {
                continue;
            };
            let Some((op, args)) = source.primitive(predicate) else {
                continue;
            };
            if yes == no
                || args.len() != 2
                || !matches!(op, NativeScalarOp::U64Lt | NativeScalarOp::U64Le)
            {
                continue;
            }
            let Some(field) = source.carrier_field(aggregates, args[0], tag) else {
                continue;
            };
            if plan.values()[args[0].get() as usize].scalar_kind() != Some(NativeScalarKind::U64) {
                continue;
            }
            let Some(limit) = immutable_limit(facts, args[1]) else {
                continue;
            };
            let guard = Guard {
                site,
                predicate: predicate.get(),
                field,
                offset: 0,
                other: args[1].get(),
                op,
                yes,
                no,
            };
            let mut advanced = false;
            let valid = next.iter().filter(|state| state.tag == tag).all(|state| {
                if !source.reaches(&forest, aggregates, state.site, tag) {
                    return true;
                }
                if !source.guard_dominates(&forest, aggregates, &guard, state.site, tag) {
                    return false;
                }
                let Some(value) = source.field(state.payload, field) else {
                    return false;
                };
                let Some((op, args)) = source.primitive(value) else {
                    return false;
                };
                if !matches!(op, NativeScalarOp::U64Add | NativeScalarOp::U64WrappingAdd)
                    || args.len() != 2
                    || source.carrier_field(aggregates, args[0], tag) != Some(field)
                    || source.constant(args[1]) != Some(1)
                {
                    return false;
                }
                advanced = true;
                true
            });
            if !valid || !advanced {
                continue;
            }
            // For an arbitrary U64 entry coordinate, `< n` has at most n
            // active traversals and `<= n` at most n+1. Add the failed guard
            // traversal and at most one nonrecurring terminal-tag traversal.
            // Checked n+padding also proves the continuing +1 cannot wrap.
            let padding = if op == NativeScalarOp::U64Le { 3 } else { 2 };
            if matches!(limit, RootLimit::Constant(n) if n.checked_add(padding).is_none()) {
                continue;
            }
            return Ok(RootBound {
                iteration: loop_.iteration,
                field,
                guard: site,
                predicate: predicate.get(),
                tag,
                terminal_tags: tags
                    .iter()
                    .copied()
                    .filter(|&other| {
                        other != tag && prefix.is_none_or(|p| other != Some(p.seed_tag))
                    })
                    .collect(),
                limit,
                padding,
            });
        }
    }
    Err("transaction root lacks an immutable bounded unit recurrence")
}

/// Ephemeral compiler evidence for the existing private-bank state. No image
/// can supply this record, and it adds no runtime field or ownership grant.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact) struct FirstUseMapFacts {
    pub site: usize,
    pub target: usize,
    pub first: u64,
    pub last: u64,
    pub count: u64,
    pub elements: u64,
    pub extents: [u64; 2],
    pub width: u8,
    pub bytes: u32,
}

/// Only a unique carried-root map may establish this state. Entry evidence is
/// the set of shadow homes actually initialized to zero by the current emitter.
/// Frame/identity copies and reductions do not write normalized view/bank/flag
/// homes; the sole map changes only its pointer/flag after checked success.
/// Both the ordinary and transactional versions of that site validate the
/// same immutable facts before establishing private state. Rollback restores
/// the original snapshot, and the next invocation initializes afresh.
pub(in crate::native_artifact) fn derive_map_first_use(
    facts: &NativeProgramFacts<'_>,
    proof: &super::readonly_numeric::Proof,
    site: usize,
    replacement: &super::numeric_phase::matrix_maps::Replacement,
    entry_zero_words: &BTreeSet<usize>,
) -> Option<FirstUseMapFacts> {
    use super::{numeric_plan::Operation, readonly_numeric::ArrayStorage};
    use mech_engine::native_artifact::{
        NativeCollectionPrimitive as Primitive, NativeCollectionSource as CollectionSource,
        NativeControlLoop,
    };
    let source = &replacement.source;
    let target = replacement.target;
    let array = proof.arrays.get(target)?;
    if !array.writable
        || array.appends
        || !matches!(
            array.storage,
            ArrayStorage::Carrier { .. } | ArrayStorage::TaggedCarrier { .. }
        )
        || !matches!(array.width, 1 | 2 | 4 | 8)
        || array.width != source.region.output_width
        || !entry_zero_words.contains(&proof.private_flag(target))
        || proof.arrays.iter().any(|array| array.appends)
        || !proof.actions.iter().all(|(_, action)| {
            matches!(
                action,
                Operation::Frame
                    | Operation::ArrayCopy
                    | Operation::Reduce { .. }
                    | Operation::Map { .. }
                    | Operation::Fallback
            )
        })
    {
        return None;
    }
    let mut owners = proof
        .actions
        .iter()
        .filter_map(|(at, action)| match action {
            Operation::Map { replacement } if replacement.target == target => {
                Some((*at, replacement))
            }
            _ => None,
        });
    let (owner, current) = owners.next()?;
    if owners.next().is_some() || owner != site || current.as_ref() != replacement {
        return None;
    }
    let mut banks = proof.map_banks.iter().filter(|bank| bank.array == target);
    let bank = banks.next()?;
    if banks.next().is_some()
        || bank.elements != source.elements
        || bank.extents != source.extents
        || proof.map_bank(target).is_none()
    {
        return None;
    }
    let plan = facts.plan();
    let NativeControlLoop::Collection(control) =
        plan.iterations().get(source.region.iteration as usize)?
    else {
        return None;
    };
    let CollectionSource::U64Range(cursor) = control.source() else {
        return None;
    };
    let [first_value, last_value] = cursor.operands();
    if [first_value.get(), last_value.get()] != [source.first, source.last] {
        return None;
    }
    let inclusive = match cursor.template().primitive() {
        Primitive::RangeInclusive => true,
        Primitive::RangeExclusive => false,
        _ => return None,
    };
    if inclusive != source.inclusive {
        return None;
    }
    let RootLimit::Constant(first) = immutable_limit(facts, *first_value)? else {
        return None;
    };
    let RootLimit::Constant(last) = immutable_limit(facts, *last_value)? else {
        return None;
    };
    let count = last.checked_sub(first)?.checked_add(u64::from(inclusive))?;
    let elements = source.extents[0].checked_mul(source.extents[1])?;
    let bytes = elements.checked_mul(u64::from(array.width))?;
    if first != 1
        || count == 0
        || count != source.count
        || source.extents[0] == 0
        || source.extents[1] != count
        || elements != source.elements
        || bytes == 0
        || bytes > 65536
    {
        return None;
    }
    Some(FirstUseMapFacts {
        site,
        target,
        first,
        last,
        count,
        elements,
        extents: source.extents,
        width: array.width,
        bytes: u32::try_from(bytes).ok()?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bound(limit: RootLimit, inclusive: bool) -> RootBound {
        RootBound {
            iteration: 0,
            field: 0,
            guard: 0,
            predicate: 0,
            tag: Some(0),
            terminal_tags: vec![Some(1)],
            limit,
            padding: if inclusive { 3 } else { 2 },
        }
    }

    #[test]
    fn transaction_root_envelopes_cover_zero_seed_failed_guard_and_terminal() {
        for inclusive in [false, true] {
            for n in 0..=33 {
                let proof = bound(RootLimit::Capture(0), inclusive);
                for start in 0..=n + 3 {
                    let mut coordinate = start;
                    let mut traversals = 0;
                    loop {
                        traversals += 1; // The failed guard is a paid traversal.
                        if if inclusive {
                            coordinate <= n
                        } else {
                            coordinate < n
                        } {
                            coordinate += 1;
                        } else {
                            break;
                        }
                    }
                    traversals += 1; // The one nonrecurring terminal tag.
                    assert!(traversals <= proof.checked_maximum(n).unwrap());
                }
            }
        }
    }

    #[test]
    fn transaction_root_envelopes_decline_u64_overflow_without_wrapping() {
        for inclusive in [false, true] {
            let proof = bound(RootLimit::Capture(0), inclusive);
            let maximum = u64::MAX - proof.padding;
            assert_eq!(proof.checked_maximum(maximum), Some(u64::MAX));
            assert_eq!(proof.checked_maximum(maximum + 1), None);
            assert_eq!(proof.checked_maximum(u64::MAX), None);
            let constant = bound(RootLimit::Constant(maximum), inclusive);
            assert_eq!(constant.checked_maximum(0), Some(u64::MAX));
        }
    }
}
