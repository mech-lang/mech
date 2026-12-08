use super::super::{flow::Flow, layout::Layout, recipes::Recipe};
use super::{admission::bytes, provenance::LoopSites};
use crate::native_artifact::{
    NativeCompileError,
    program::prepare::{PreparedNativeProgram, numeric_phase::clipped_progress::ClippedProgress},
};
use mech_core::{IntegerWidth as I, SchemaBody as Body, ValueData};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Op, NativeControlLoop, NativeIterationAction as Action,
    NativeMatchAction as Scalar, NativeMatchValue as V, NativeProgramArtifactPlan as Plan,
    NativeScalarAggregateAction as Aggregate,
};
use std::collections::BTreeSet;

pub(super) struct Bounded {
    pub sites: LoopSites,
    pub proof: ClippedProgress,
    pub growth: u64,
}
pub(super) fn refuse(plan: &Plan, site: usize, reason: &'static str) -> NativeCompileError {
    NativeCompileError::InvalidPlan {
        node: Some(plan.blocks()[site].origin().node()),
        reason,
    }
}
pub(super) fn supported_layout(b: &Body) -> bool {
    match b {
        Body::Tuple(items) => items.iter().all(supported_layout),
        Body::Record(fields) => fields.iter().all(|f| supported_layout(&f.schema)),
        other => {
            bytes(other)
                || matches!(
                    other,
                    Body::Bool
                        | Body::UnsignedInteger(I::W8 | I::W16 | I::W32 | I::W64)
                        | Body::SignedInteger(I::W8 | I::W16 | I::W32 | I::W64)
                        | Body::Index
                        | Body::FloatingPoint(mech_core::FloatWidth::W64)
                )
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub(super) enum Operation {
    Scalar,
    Transport,
    Length,
    Read,
    Seed,
    Byte,
    LittleEndian,
    Span,
    Tail,
}
pub(super) fn classify(
    plan: &Plan,
    site: usize,
    action: &Recipe,
) -> Result<Operation, &'static str> {
    let b = &plan.blocks()[site];
    let body = |v: V| plan.values()[v.get() as usize].definition().body();
    let u8_ = Body::UnsignedInteger(I::W8);
    let u64_ = Body::UnsignedInteger(I::W64);
    Ok(match (b.action(), action) {
        (Action::Scalar(Scalar::None), Recipe::None) => Operation::Scalar,
        (
            Action::Scalar(Scalar::Primitive {
                operands, output, ..
            }),
            Recipe::None,
        ) if operands.iter().chain([output]).all(|v| {
            plan.values()[v.get() as usize].scalar_kind().is_some() && supported_layout(body(*v))
        }) =>
        {
            Operation::Scalar
        }
        (Action::Initialize { .. } | Action::Latch { .. }, Recipe::None) => Operation::Tail,
        (_, Recipe::Aggregate(Aggregate::Copy { source, output }))
            if supported_layout(body(*source)) && supported_layout(body(*output)) =>
        {
            Operation::Transport
        }
        (
            Action::LibraryCall {
                template, operands, ..
            },
            Recipe::Aggregate(Aggregate::Pack { output, .. }),
        ) if matches!(template.primitive(), Op::CompositePack(_))
            && operands.iter().all(|v| supported_layout(body(*v)))
            && supported_layout(body(*output)) =>
        {
            Operation::Transport
        }
        (
            _,
            Recipe::Aggregate(Aggregate::Project {
                source,
                output,
                guards,
                ..
            }),
        ) if guards.is_empty()
            && supported_layout(body(*source))
            && supported_layout(body(*output)) =>
        {
            Operation::Transport
        }
        (
            _,
            Recipe::Aggregate(Aggregate::Observe {
                source,
                output,
                guards,
                ordinal: None,
                ..
            }),
        ) if guards.is_empty()
            && supported_layout(body(*source))
            && plan.values()[output.get() as usize].scalar_kind().is_some() =>
        {
            Operation::Transport
        }
        (_, Recipe::Length { source, output })
            if bytes(body(*source)) && body(*output) == &u64_ =>
        {
            Operation::Length
        }
        (
            _,
            Recipe::Read {
                source,
                index,
                output,
            },
        ) if bytes(body(*source))
            && matches!(body(*index), Body::Index | Body::UnsignedInteger(I::W64))
            && body(*output) == &u8_ =>
        {
            Operation::Read
        }
        (
            _,
            Recipe::Buffer {
                operation,
                operands,
                output,
            },
        ) if bytes(body(*output)) => match (operation, operands.as_ref()) {
            (Op::SequenceWithCapacity, [element, cap])
                if body(*element) == &u8_ && body(*cap) == &u64_ =>
            {
                Operation::Seed
            }
            (Op::SequenceAppend, [dest, value]) if bytes(body(*dest)) && body(*value) == &u8_ => {
                Operation::Byte
            }
            (Op::SequenceAppendLeBytes, [dest, value, count])
                if bytes(body(*dest)) && body(*value) == &u64_ && body(*count) == &u8_ =>
            {
                Operation::LittleEndian
            }
            (Op::SequenceAppendSublist, [dest, input, at, count])
                if bytes(body(*dest))
                    && bytes(body(*input))
                    && body(*at) == &u64_
                    && body(*count) == &u64_ =>
            {
                Operation::Span
            }
            _ => return Err("unsupported bounded compact buffer operation or element type"),
        },
        _ => return Err("unsupported bounded compact action or internal layout"),
    })
}
fn constant(
    plan: &Plan,
    facts: &mech_engine::native_artifact::NativeProgramFacts<'_>,
    mut v: V,
) -> Option<u64> {
    let mut seen = BTreeSet::new();
    while seen.insert(v.get()) {
        if let Some(c) = plan.constants().iter().find(|c| c.value() == v) {
            return match c.constant().data() {
                ValueData::U8(n) => Some(u64::from(*n)),
                ValueData::U64(n) => Some(*n),
                _ => None,
            };
        }
        v = facts.unique_identity_copy(v)?;
    }
    None
}
impl Bounded {
    pub fn derive(
        prepared: &PreparedNativeProgram,
        iteration: u32,
        flow: &Flow,
        layout: &Layout,
        actions: &[Recipe],
    ) -> Result<Self, NativeCompileError> {
        let plan = prepared.plan();
        let meta = prepared.metadata();
        let facts = plan.facts();
        let proof = ClippedProgress::derive(
            &facts,
            &meta.buffer_frames,
            &meta.scalar_aggregates,
            iteration,
        )
        .map_err(|(s, r)| refuse(plan, s, r))?;
        let NativeControlLoop::Tail(tail) = &plan.iterations()[iteration as usize] else {
            unreachable!()
        };
        let mut seed = None;
        let mut growth = 0u64;
        let mut mutations = BTreeSet::new();
        for (s, recipe) in actions
            .iter()
            .enumerate()
            .filter(|(s, _)| flow.reachable[*s])
        {
            let op = classify(plan, s, recipe).map_err(|r| refuse(plan, s, r))?;
            let Recipe::Buffer { operands, .. } = recipe else {
                continue;
            };
            if op == Operation::Seed {
                if seed.replace(s).is_some()
                    || plan.blocks()[s].iteration().is_some()
                    || constant(plan, &facts, operands[1]) != Some(0)
                {
                    return Err(refuse(
                        plan,
                        s,
                        "bounded accumulator requires one outside-loop zero-capacity U8 seed",
                    ));
                }
            } else {
                if plan.blocks()[s].iteration() != Some(iteration) {
                    return Err(refuse(
                        plan,
                        s,
                        "accumulator growth outside the certified traversal",
                    ));
                }
                let extra = match op {
                    Operation::Byte => 1,
                    Operation::LittleEndian => constant(plan, &facts, operands[2])
                        .filter(|&n| n <= 8)
                        .unwrap_or(8),
                    Operation::Span if proof.spans.contains(&(s as u32)) => 0,
                    _ => return Err(refuse(plan, s, "uncertified payload span")),
                };
                mutations.insert(s as u32);
                growth = growth
                    .checked_add(extra)
                    .ok_or_else(|| refuse(plan, s, "fixed accumulator growth overflow"))?;
            }
        }
        let seed = seed.ok_or_else(|| {
            refuse(
                plan,
                proof.header,
                "bounded accumulator requires a zero-capacity U8 seed",
            )
        })?;
        let sites = LoopSites::new(
            iteration,
            proof.header,
            proof.latch,
            seed,
            proof.spans.clone(),
            mutations,
            actions.len(),
        )?;
        super::lineage::check(plan, flow, layout, actions, tail, &sites)?;
        Ok(Self {
            sites,
            proof,
            growth,
        })
    }
}
