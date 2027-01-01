//! Move a generator-local matrix through its sole state-seed use. A separate
//! writable child bank remains the default for borrowed or shared values.
use super::{Region, banks::Layout, matrix, numeric_phase, rows};
use crate::native_artifact::program::prepare::{
    PreparedNativeProgram,
    readonly_numeric::{ArrayStorage, Operation},
};
use mech_engine::native_artifact::{
    NativeBufferFrameOperation as Frame, NativeControlLoop as Loop,
    NativeIterationAction as Action, NativeIterationTerminator as Term,
    NativeMatchAction as Scalar, NativeMatchTerminator as Branch, NativeMatchValue as Value,
    NativeProgramFacts, NativeProgramReadRole as Read,
};
use std::collections::{BTreeMap, BTreeSet};

#[derive(serde::Serialize)]
pub(in crate::native_artifact) struct OverwrittenSeed {
    pub bank: usize,
    pub visits: u64,
    pub previous_limit: u64,
    #[serde(skip)]
    pub sites: BTreeSet<u32>,
}

#[derive(Default)]
pub(in crate::native_artifact) struct Seeds {
    pub reused: BTreeMap<usize, usize>,
    pub overwritten: BTreeMap<u32, OverwrittenSeed>,
}

pub(super) fn sole_definition(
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
) -> Option<(usize, usize)> {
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
    let map_index = root.maps.iter().position(|map| map.output == value.get())?;
    let map = &root.maps[map_index];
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
    .then_some((bank, map_index))
}

fn overwritten_seed(
    prepared: &PreparedNativeProgram,
    facts: &NativeProgramFacts<'_>,
    root: &Region,
    child_region: usize,
    array: usize,
    bank: usize,
    map_index: usize,
) -> Option<OverwrittenSeed> {
    let map = &root.maps[map_index];
    let inner = &map.region;
    let plan = facts.plan();
    // The entire removed map must be a literal fill. A checked producer
    // could fail even when none of its stored values are subsequently read.
    let Action::CollectionPush { value, .. } =
        plan.blocks()[plan.collections()[inner.collection as usize].push() as usize].action()
    else {
        return None;
    };
    let mut literal = *value;
    for _ in &inner.steps {
        let Some(source) = facts.unique_identity_copy(literal) else {
            break;
        };
        literal = source;
    }
    let constant = plan.constants().iter().find(|c| c.value() == literal)?;
    if (map.finite_site().is_some()
        && !matches!(constant.constant().data(), mech_core::ValueData::F64(bits)
            if f64::from_bits(bits.bits()).is_finite()))
        || inner.steps.iter().any(|&site| {
            !matches!(
                plan.blocks()[site as usize].action(),
                Action::Scalar(Scalar::Copy { .. })
            )
        })
        || inner.body.iter().any(|&site| {
            !matches!(
                plan.blocks()[site as usize].terminator(),
                Term::Scalar(Branch::Jump(_))
            )
        })
    {
        return None;
    }
    let m = prepared.metadata();
    let child = &m.closed_tails.regions[child_region];
    let proof = child.numeric.as_ref()?;
    if proof.result.direct_array() != Some(array) {
        return None;
    }
    let mut writes = None;
    for &(site, ref operation) in &proof.actions {
        match *operation {
            Operation::Read { array: at, .. } | Operation::CellRead { array: at, .. }
                if at == array =>
            {
                return None;
            }
            Operation::Write {
                array: at, index, ..
            } if at == array => {
                if writes.replace((site, index)).is_some() {
                    return None;
                }
            }
            _ if operation.replacement_array() == Some(array) => return None,
            _ => {}
        }
    }
    let (site, index) = writes?;
    if !numeric_phase::overwrites_vector(
        facts,
        &m.numeric_maps,
        &m.buffer_frames,
        &m.scalar_aggregates,
        &child.tail,
        numeric_phase::VectorWrite {
            site,
            index,
            count: map.count,
        },
    ) {
        return None;
    }

    let sites = rows::replacement_sites(facts, map, &root.map_bridges[map_index])?;
    let visits = map.count.checked_add(1)?;
    let previous_limit = root.count.checked_sub(1)?.checked_mul(visits)?;
    previous_limit.checked_add(visits)?;
    Some(OverwrittenSeed {
        bank,
        visits,
        previous_limit,
        sites,
    })
}

pub(in crate::native_artifact) fn derive(
    prepared: &PreparedNativeProgram,
    region: &Region,
    layout: &Layout,
    eliminate: bool,
) -> Seeds {
    let facts = prepared.plan().facts();
    let mut seeds = Seeds::default();
    for &(child, array, bank) in &layout.children {
        let Some((existing, map)) = seed_bank(prepared, &facts, region, layout, child, array, bank)
        else {
            continue;
        };
        seeds.reused.insert(bank, existing);
        if eliminate
            && let Some(seed) =
                overwritten_seed(prepared, &facts, region, child, array, existing, map)
        {
            seeds.overwritten.insert(region.maps[map].entry, seed);
        }
    }
    seeds
}
