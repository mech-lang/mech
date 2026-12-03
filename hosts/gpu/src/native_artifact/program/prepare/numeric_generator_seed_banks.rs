//! Move a generator-local matrix through its sole state-seed use. A separate
//! writable child bank remains the default for borrowed or shared values.
use super::{Region, banks::Layout, matrix, rows};
use crate::native_artifact::program::prepare::{
    PreparedNativeProgram, readonly_numeric::ArrayStorage,
};
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeMatchValue as Value, NativeProgramFacts,
    NativeProgramReadRole as Read,
};
use std::collections::BTreeMap;

fn sole_definition(
    prepared: &PreparedNativeProgram,
    facts: &NativeProgramFacts<'_>,
    mut value: Value,
    mut read: Read,
    mut use_site: u32,
) -> Option<(Value, u32)> {
    let frames = &prepared.metadata().buffer_frames;
    // Identity edges run backwards through strict dominance. They cannot
    // revisit a definition, carry an older value, or cross a loop backedge.
    loop {
        if facts.read_roles(value).ok()? != [read] {
            return None;
        }
        let [definition] = facts.definition_sites(value.get()).ok()? else {
            return None;
        };
        let site = definition.site()?;
        if !facts.strictly_dominates(site, use_site).ok()? {
            return None;
        }
        let structural = frames
            .action(site as usize)
            .and_then(|action| match action.operation() {
                Frame::Copy { source, output } if *output == value => Some(*source),
                _ => None,
            });
        if let Some(source) = structural.or_else(|| facts.unique_identity_copy(value)) {
            if facts.plan().values()[source.get() as usize].schema()
                != facts.plan().values()[value.get() as usize].schema()
            {
                return None;
            }
            value = source;
            use_site = site;
            read = Read::Action(site);
        } else {
            return Some((value, site));
        }
    }
}

fn seed_bank(
    prepared: &PreparedNativeProgram,
    facts: &NativeProgramFacts<'_>,
    root: &Region,
    layout: &Layout,
    child_region: usize,
    array: usize,
    private_bank: usize,
) -> Option<usize> {
    let m = prepared.metadata();
    let child = &m.closed_tails.regions[child_region];
    let Loop::Tail(tail) = &facts.plan().iterations()[child.iteration as usize] else {
        return None;
    };
    let storage = &child.numeric.as_ref()?.arrays.get(array)?.storage;
    let (tagged, field) = match storage {
        ArrayStorage::Carrier { field, .. } => (false, *field),
        ArrayStorage::TaggedCarrier { field, .. } => (true, *field),
        _ => return None,
    };
    let (mut seed, mut packing) = sole_definition(
        prepared,
        facts,
        tail.seed(),
        Read::LoopSeed(child.iteration),
        tail.initialize(),
    )?;
    if tagged {
        let Frame::EnumPack {
            payload, output, ..
        } = m.buffer_frames.action(packing as usize)?.operation()
        else {
            return None;
        };
        if *output != seed {
            return None;
        }
        (seed, packing) =
            sole_definition(prepared, facts, *payload, Read::Action(packing), packing)?;
    }
    let Frame::Pack { output } = m.buffer_frames.action(packing as usize)?.operation() else {
        return None;
    };
    let plan = facts.plan();
    let Action::LibraryCall { operands, .. } = plan.blocks()[packing as usize].action() else {
        return None;
    };
    // Match the original scalar/array leaves of a flat payload. Nested fields
    // can place a different value at the child bank's structural ordinal.
    if *output != seed
        || !operands.iter().all(|operand| {
            let ty = &plan.values()[operand.get() as usize];
            ty.scalar_kind().is_some() || matrix(ty.definition().body()).is_some()
        })
    {
        return None;
    }
    let input = *operands.get(field)?;
    if operands.iter().filter(|&&operand| operand == input).count() != 1 {
        return None;
    }
    let (value, producer) =
        sole_definition(prepared, facts, input, Read::Action(packing), packing)?;
    let bank = *layout.values.get(&value.get())?;
    // A vector-shaped map's raw result and shape-only transpose use the
    // same bank. The raw view cannot keep a previous value alive.
    let map = root.maps.iter().find(|map| map.output == value.get())?;
    let (raw, result) = rows::row_result(facts, map)?;
    (result == value
        && root.order.contains(&map.entry)
        && map.completion.contains(&producer)
        && map.extents.contains(&1)
        && layout.banks[bank].extents == layout.banks[private_bank].extents
        && layout
            .values
            .iter()
            .all(|(&name, &slot)| slot != bank || name == raw.get() || name == result.get()))
    .then_some(bank)
}

pub(in crate::native_artifact) fn derive(
    prepared: &PreparedNativeProgram,
    region: &Region,
    layout: &Layout,
) -> BTreeMap<usize, usize> {
    let facts = prepared.plan().facts();
    layout
        .children
        .iter()
        .filter_map(|&(child, array, bank)| {
            seed_bank(prepared, &facts, region, layout, child, array, bank)
                .map(|existing| (bank, existing))
        })
        .collect()
}
