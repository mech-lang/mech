//! Source-only proof for complete range comprehensions inside numeric phases.
//! Eligibility grants no owner, mutable view, source visit, or resource credit.
use super::super::numeric_maps::{Layout, RectangleBounds, Region};
use super::reductions::constant;
use super::*;
#[path = "matrix_map_budget.rs"]
mod budget;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeCollectionSource as Source,
};

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::native_artifact) struct MatrixMap {
    pub region: Region,
    pub prefix: Vec<u32>,
    pub completion: Vec<u32>,
    pub entry: u32,
    pub after: u32,
    pub first: u32,
    pub last: u32,
    pub inclusive: bool,
    /// Cardinality of the exact outer source range.
    pub count: u64,
    /// Complete initialized output cardinality, including rectangular rows.
    pub elements: u64,
    pub output: u32,
    pub extents: [u64; 2],
    /// Exact range endpoints to check before using the schema-sized layout.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub shape_guards: Vec<(u32, u64)>,
}
impl MatrixMap {
    pub fn requires_private_bank(&self) -> bool {
        self.elements > SCRATCH_LIMIT / u64::from(self.region.output_width.max(1))
    }

    pub fn source_sites(&self) -> impl Iterator<Item = u32> + '_ {
        self.prefix
            .iter()
            .chain(&self.region.sites)
            .chain(&self.completion)
            .copied()
    }
    pub fn scalar_values(&self) -> impl Iterator<Item = u32> + '_ {
        [self.first, self.last]
            .into_iter()
            .chain(self.shape_guards.iter().map(|(value, _)| *value))
            .chain(self.region.captures.iter().copied())
    }

    fn admitted_bound(&self, plan: &Plan, word: u32) -> Option<u64> {
        constant(plan, word).or_else(|| {
            self.shape_guards
                .iter()
                .find_map(|&(value, bound)| (value == word).then_some(bound))
        })
    }
}

fn declared_rectangle(plan: &Plan, output: u32) -> Option<[u64; 2]> {
    let mech_core::SchemaBody::Matrix { dimensions, .. } =
        plan.values().get(output as usize)?.definition().body()
    else {
        return None;
    };
    let [
        mech_core::DimensionExpr::Constant(rows),
        mech_core::DimensionExpr::Constant(columns),
    ] = dimensions.as_ref()
    else {
        return None;
    };
    Some([*rows, *columns])
}

fn range(
    plan: &Plan,
    first: u32,
    last: u32,
    inclusive: bool,
    expected: Option<u64>,
    guards: &mut BTreeMap<u32, u64>,
) -> Option<[u64; 3]> {
    let first = constant(plan, first)?;
    let adjustment = u64::from(inclusive);
    let end = if let Some(end) = constant(plan, last) {
        end
    } else {
        let end = first.checked_add(expected?.checked_sub(adjustment)?)?;
        if guards
            .insert(last, end)
            .is_some_and(|previous| previous != end)
        {
            return None;
        }
        end
    };
    let count = end.checked_sub(first)?.checked_add(adjustment)?;
    Some([first, end, count])
}

pub(in crate::native_artifact) const SCRATCH_LIMIT: u64 = 65_536;

fn candidate(plan: &Plan, region: Region, guarded: bool) -> Option<MatrixMap> {
    inspect(plan, region, guarded, |_, _| {})
}

fn inspect(
    plan: &Plan,
    mut region: Region,
    guarded: bool,
    mut geometry: impl FnMut([u64; 2], u64),
) -> Option<MatrixMap> {
    if !region.range || region.reduction.is_some() {
        return None;
    }
    let NativeControlLoop::Collection(child) = &plan.iterations()[region.iteration as usize] else {
        return None;
    };
    let Source::U64Range(cursor) = child.source() else {
        return None;
    };
    let definition = &plan.collections()[region.collection as usize];
    if !matches!(
        (definition.kind(), region.rectangle.as_ref()),
        (mech_engine::ComprehensionKind::Matrix, None)
            | (
                mech_engine::ComprehensionKind::MatrixHorizontalBlocks { .. },
                Some(_)
            )
    ) {
        return None;
    }
    let [first, last] = cursor.operands();
    let inclusive = match cursor.template().primitive() {
        Primitive::RangeExclusive => false,
        Primitive::RangeInclusive => true,
        _ => return None,
    };
    let declared = (guarded && region.rectangle.is_some())
        .then(|| declared_rectangle(plan, region.output))
        .flatten();
    let mut shape_guards = BTreeMap::new();
    let [_, _, count] = range(
        plan,
        first.get(),
        last.get(),
        inclusive,
        declared.map(|shape| shape[1]),
        &mut shape_guards,
    )?;
    let rows = if let Some(rectangle) = &mut region.rectangle {
        match rectangle.bounds {
            RectangleBounds::Fixed { rows, .. } => rows,
            RectangleBounds::Current {
                operands: [first, last],
            } => {
                let [expected_rows, _] = declared?;
                let NativeControlLoop::Collection(inner) =
                    plan.iterations().get(rectangle.inner_iteration as usize)?
                else {
                    return None;
                };
                let Source::U64Range(cursor) = inner.source() else {
                    return None;
                };
                let inclusive = match cursor.template().primitive() {
                    Primitive::RangeExclusive => false,
                    Primitive::RangeInclusive => true,
                    _ => return None,
                };
                let [start, end, rows] = range(
                    plan,
                    first,
                    last,
                    inclusive,
                    Some(expected_rows),
                    &mut shape_guards,
                )?;
                // This is the private map's admitted geometry. The original
                // region keeps its current endpoints for checked replay.
                rectangle.bounds = RectangleBounds::Fixed { start, end, rows };
                rows
            }
        }
    } else {
        1
    };
    let elements = count.checked_mul(rows)?;
    let bytes = elements.checked_mul(u64::from(region.output_width))?;
    geometry([rows, count], bytes);
    // Only a complete guarded tagged prefix can later obtain an exclusive
    // destination from the compact runtime. Ordinary maps retain their
    // original scratch contract. Native bank byte offsets must fit the ABI.
    if count == 0
        || rows == 0
        || u32::try_from(bytes).is_err()
        || (bytes > SCRATCH_LIMIT && !guarded)
    {
        return None;
    }
    mech_core::shape_for_resolved_extents(cursor.template().output(), &[1, count]).ok()?;
    mech_core::shape_for_resolved_extents(
        plan.values()[region.output as usize].definition(),
        &[rows, count],
    )
    .ok()?;
    let mut completion = vec![definition.finish()];
    let (terminal, output, extents) = if let Some(t) = &region.transpose {
        // Rectangular DAGs already emit their final row-major layout. The
        // existing transpose proof only admits scalar rows.
        if region.rectangle.is_some() {
            return None;
        }
        let Action::LibraryCall { template, .. } = plan.blocks()[t.transpose as usize].action()
        else {
            return None;
        };
        mech_core::shape_for_resolved_extents(&template.inputs()[0], &[1, count]).ok()?;
        mech_core::shape_for_resolved_extents(template.output(), &[count, 1]).ok()?;
        completion.extend(&t.continuation);
        (t.transpose, t.output, [count, 1])
    } else {
        (definition.finish(), region.output, [rows, count])
    };
    mech_core::shape_for_resolved_extents(plan.values()[output as usize].definition(), &extents)
        .ok()?;
    if completion
        .iter()
        .any(|&at| plan.activation_boundary() == Some(at))
    {
        return None;
    }
    let Term::Scalar(Branch::Jump(after)) = plan.blocks()[terminal as usize].terminator() else {
        return None;
    };
    let entry = if cursor.before_collection_begin() {
        cursor.prepare()
    } else {
        definition.begin()
    };
    let mut prefix = Vec::new();
    let mut seen = BTreeSet::new();
    let mut at = entry;
    while at != child.header() {
        if prefix.len() == 32 || !seen.insert(at) || plan.activation_boundary() == Some(at) {
            return None;
        }
        let block = &plan.blocks()[at as usize];
        if block.iteration() != child.parent() {
            return None;
        }
        match block.action() {
            Action::PrepareU64Range { iteration }
                if *iteration == region.iteration && at == cursor.prepare() => {}
            Action::CollectionBegin { collection }
                if *collection == region.collection && at == definition.begin() => {}
            Action::Initialize { iteration }
                if *iteration == region.iteration && at == child.initialize() => {}
            Action::Scalar(Scalar::None) => {}
            _ => return None,
        }
        let Term::Scalar(Branch::Jump(next)) = block.terminator() else {
            return None;
        };
        prefix.push(at);
        at = next;
    }
    if ![cursor.prepare(), definition.begin(), child.initialize()]
        .iter()
        .all(|s| prefix.contains(s))
    {
        return None;
    }
    Some(MatrixMap {
        region,
        prefix,
        completion,
        entry,
        after,
        first: first.get(),
        last: last.get(),
        inclusive,
        count,
        elements,
        output,
        extents,
        shape_guards: shape_guards.into_iter().collect(),
    })
}

pub(in crate::native_artifact) fn inventory(plan: &Plan) -> Result<Vec<MatrixMap>, &'static str> {
    inventory_with_shapes(plan, false)
}

pub(super) fn inventory_with_shapes(
    plan: &Plan,
    guarded: bool,
) -> Result<Vec<MatrixMap>, &'static str> {
    Ok(Layout::derive(plan)?
        .regions
        .into_iter()
        .filter_map(|r| candidate(plan, r, guarded))
        .collect())
}

/// Reconstruct destination identities from the canonical next-state fields.
/// Read operands never choose a destination. Conflicting state roots, swaps,
/// unknown producers, and cycles decline; functional freshness is a separate
/// enclosing phase obligation.
pub(in crate::native_artifact) fn destinations(
    facts: &NativeProgramFacts<'_>,
    tail: &NativeTailLoop,
    frames: &NativeBufferFrames,
    calls: &[Option<NativePreparedLibraryCall>],
    maps: &[MatrixMap],
) -> Result<BTreeMap<u32, usize>, &'static str> {
    struct Bindings<'a, 'p> {
        facts: &'a NativeProgramFacts<'p>,
        tail: &'a NativeTailLoop,
        frames: &'a NativeBufferFrames,
        calls: &'a [Option<NativePreparedLibraryCall>],
        maps: &'a [MatrixMap],
        active: BTreeSet<(u32, Option<usize>)>,
        found: BTreeMap<u32, usize>,
    }
    impl Bindings<'_, '_> {
        fn bind(&mut self, value: u32, field: Option<usize>, root: usize) -> Option<()> {
            use mech_engine::native_artifact::NativeBufferFrameOperation as Frame;
            if value == self.tail.carrier().get() {
                return (field == Some(root)).then_some(());
            }
            if field.is_none() && self.maps.iter().any(|m| m.output == value) {
                return match self.found.insert(value, root) {
                    Some(previous) if previous != root => None,
                    _ => Some(()),
                };
            }
            let key = (value, field);
            if !self.active.insert(key) {
                return None;
            }
            let definitions = self.facts.definition_sites(value).ok()?.to_vec();
            if definitions.is_empty() {
                return None;
            }
            for definition in definitions {
                let site = definition.site()? as usize;
                let action = self.facts.plan().blocks()[site].action();
                if let Some(frame) = self.frames.action(site) {
                    match (frame.operation(), field) {
                        (Frame::Pack { output }, Some(ordinal)) if output.get() == value => {
                            let Action::LibraryCall { operands, .. } = action else {
                                return None;
                            };
                            self.bind(operands.get(ordinal)?.get(), None, root)?;
                        }
                        (Frame::Copy { source, output }, Some(ordinal))
                            if output.get() == value =>
                        {
                            if super::super::readonly_numeric::numeric_fields::direct_pack(
                                self.facts.plan(),
                                self.frames,
                                *source,
                                *output,
                            ) {
                                if ordinal == 0 {
                                    self.bind(source.get(), None, root)?;
                                } else if ordinal != root {
                                    return None;
                                }
                                // This terminal direct pack carries only field zero.
                                // The padded suffix has no source payload to bind.
                            } else {
                                self.bind(source.get(), Some(ordinal), root)?;
                            }
                        }
                        (
                            Frame::Project {
                                source,
                                ordinal,
                                output,
                            },
                            None,
                        ) if output.get() == value => {
                            self.bind(source.get(), Some(*ordinal), root)?;
                        }
                        _ => return None,
                    }
                } else {
                    match (action, field) {
                        (Action::Scalar(Scalar::Copy { source, output }), None)
                            if output.get() == value =>
                        {
                            self.bind(source.get(), None, root)?;
                        }
                        (
                            Action::LibraryCall {
                                operands, output, ..
                            },
                            None,
                        ) if output.get() == value => {
                            let call = self.calls.get(site)?.as_ref()?;
                            if !super::super::readonly_numeric::scalar_write(call) {
                                return None;
                            }
                            self.bind(operands.first()?.get(), None, root)?;
                        }
                        _ => return None,
                    }
                }
            }
            self.active.remove(&key);
            Some(())
        }
    }
    let mut bindings = Bindings {
        facts,
        tail,
        frames,
        calls,
        maps,
        active: BTreeSet::new(),
        found: BTreeMap::new(),
    };
    for (ordinal, field) in frames
        .fields(tail.carrier())
        .ok_or("map destination lacks private carrier fields")?
        .iter()
        .enumerate()
    {
        if matches!(
            field.lane(),
            mech_engine::native_artifact::NativeBufferFrameLane::Managed { .. }
        ) {
            bindings
                .bind(tail.next().get(), Some(ordinal), ordinal)
                .ok_or("map destination changes or conflicts with its state root")?;
        }
    }
    Ok(bindings.found)
}

/// Complete map replacement under the enclosing phase's root/version proof.
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::native_artifact) struct Replacement {
    pub source: MatrixMap,
    pub arrays: Vec<usize>,
    pub target: usize,
    pub budget: super::reductions::FoldBudget,
}

/// Revisit immutable source recipes only. This inventory does not grant
/// storage or assert that a candidate made it into the emitted function.
#[cfg(feature = "canonical-native-program")]
pub(in crate::native_artifact) fn diagnostics(plan: &Plan) -> serde_json::Value {
    use serde_json::json;
    let Ok(layout) = Layout::derive(plan) else {
        return json!({"failure":"unproved map inventory"});
    };
    let candidates = layout
        .regions
        .into_iter()
        .filter(|r| r.range && r.reduction.is_none())
        .map(|r| {
            let mut row = json!({"candidate":"phase matrix map", "iteration": r.iteration,
            "body_sites":r.body.len(), "nested":r.nested.len(), "scratch_limit":SCRATCH_LIMIT});
            let mut geometry = None;
            let proved = inspect(plan, r, true, |shape, bytes| {
                geometry = Some((shape, bytes))
            });
            if let Some((shape, bytes)) = geometry {
                row["extents"] = json!(shape);
                row["payload_bytes"] = json!(bytes);
                row["passed"] = json!(["exact or guarded range", "checked extent product"]);
                row["analysis"] = json!({"coordinate_upper_bound":shape[0] * shape[1]});
            }
            let (class, obligation) = match (proved, geometry) {
                (Some(map), _) => {
                    row["site"] = json!(map.entry);
                    ("admitted", "range, output schema and control flow")
                }
                (_, Some((_, n))) if n > u64::from(u32::MAX) => {
                    ("unsupported", "bank byte offset width")
                }
                (_, Some((_, 0))) => ("unsupported", "nonempty map implementation"),
                _ => ("unproved", "range, output schema or control flow"),
            };
            row["class"] = class.into();
            row["obligation"] = obligation.into();
            row
        })
        .collect::<Vec<_>>();
    json!(candidates)
}
