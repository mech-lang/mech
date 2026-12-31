//! Follow the destination owner lane back to one public loan. The forward pass
//! separately checks the latest alias on every latch, mutation and result.
use super::super::{flow::Flow, layout::Layout, recipes::Recipe};
use super::{
    admission::bytes,
    bounded::{Operation, classify},
};
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeProgramArtifactPlan as Plan,
    NativeProgramProducerRole as Producer, NativeScalarAggregateAction as Aggregate,
    NativeTailLoop,
};
use std::collections::BTreeSet;

pub(super) fn role(
    plan: &Plan,
    flow: &Flow,
    layout: &Layout,
    actions: &[Recipe],
    tail: &NativeTailLoop,
    span: usize,
) -> Option<usize> {
    let Recipe::Buffer { operands, .. } = &actions[span] else {
        return None;
    };
    let start = operands.first()?.get();
    let [owner] = layout.ty(start).owners.as_slice() else {
        return None;
    };
    let facts = plan.facts();
    let mut work = vec![((start, *owner), false)];
    let mut active = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut prefix = None;
    while let Some((key @ (value, lane), leave)) = work.pop() {
        if leave {
            active.remove(&key);
            done.insert(key);
            continue;
        }
        if done.contains(&key) {
            continue;
        }
        if !active.insert(key) {
            return None;
        }
        work.push((key, true));
        let mut found = false;
        for def in facts.definition_sites(value).ok()? {
            if def.role() == Producer::Input {
                let port = plan.inputs().iter().position(|p| {
                    p.value().get() == value
                        && bytes(p.ty().definition().body())
                        && layout.ty(value).owners.as_slice() == [lane]
                })?;
                if prefix.replace(port).is_some_and(|p| p != port) {
                    return None;
                }
                found = true;
                continue;
            }
            let site = def.site()? as usize;
            if !flow.reachable[site] {
                continue;
            }
            let next = match (&actions[site], def.role()) {
                (_, Producer::InitializeCarrier | Producer::LatchCarrier)
                    if value == tail.carrier().get() =>
                {
                    (tail.seed().get(), lane)
                }
                (Recipe::Aggregate(Aggregate::Copy { source, output }), _)
                    if output.get() == value =>
                {
                    (source.get(), lane)
                }
                (Recipe::Aggregate(Aggregate::Pack { output, words }), _)
                    if output.get() == value =>
                {
                    let Word::Field(v, index) = words.get(lane)? else {
                        return None;
                    };
                    (v.get(), *index)
                }
                (
                    Recipe::Aggregate(Aggregate::Project {
                        source,
                        output,
                        offset,
                        ..
                    }),
                    _,
                ) if output.get() == value => (source.get(), offset.checked_add(lane)?),
                (
                    Recipe::Buffer {
                        operands, output, ..
                    },
                    _,
                ) if output.get() == value
                    && matches!(
                        classify(plan, site, &actions[site]),
                        Ok(Operation::Transport
                            | Operation::Reserve
                            | Operation::Byte
                            | Operation::LittleEndian
                            | Operation::Span)
                    ) =>
                {
                    let v = operands.first()?.get();
                    let [owner] = layout.ty(v).owners.as_slice() else {
                        return None;
                    };
                    (v, *owner)
                }
                _ => return None,
            };
            if !layout.ty(next.0).owners.contains(&next.1) {
                return None;
            }
            work.push((next, false));
            found = true;
        }
        if !found {
            return None;
        }
    }
    prefix
}
