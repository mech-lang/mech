//! A private call contract, never authority for an ordinary funded entry.
//!
//! The shared proof still validates every operation, buffer version and cold
//! export. Its child funding exits remain part of the ordinary contract. This
//! caller instead owns exclusive fixed buffers throughout a synchronous call,
//! and exports current source state before any unsupported operation executes.
use super::*;
use crate::native_artifact::codegen::options::OptimizationPass;
use crate::native_artifact::program::codegen::numeric_compact;
use crate::native_artifact::program::prepare::{
    numeric_plan::ExitKind, readonly_numeric::Proof, tail::Region,
};

pub(in crate::native_artifact) const HANDOFF: u64 = 0x19304;

pub(super) struct Handoff {
    pub site: usize,
    pub outputs: Vec<(usize, Output)>,
    pub owners: Vec<usize>,
    /// Packet position, source word. Scalar frame fields use shadow coordinates.
    pub exports: Vec<(usize, Export)>,
}

pub(super) enum Export {
    Scalar(usize),
    Shadow(usize),
}

pub(in crate::native_artifact) struct ReflectedMap {
    pub post: crate::native_artifact::program::prepare::numeric_phase::post_write::PostWrite,
    pub recipe: crate::native_artifact::program::prepare::numeric_phase::paired_maps::Recipe,
    pub prefix: Option<numeric_compact::ReflectedPrefix>,
    pub continuation:
        Option<crate::native_artifact::program::prepare::numeric_phase::post_write::Continuation>,
}

impl ReflectedMap {
    /// The post-write proof pins these fixed source views throughout the
    /// recurring tag. Verify exact target geometry and disjoint captured spans
    /// while fallback can still resume the untouched source header.
    pub(super) fn guard_bank(
        &self,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        arrays: &[(usize, bool)],
        fallback: Block,
    ) {
        let target = arrays[self.post.array].0;
        let base = words.read(b, target);
        let length = words.read(b, target + 1);
        let capacity = words.read(b, target + 2);
        let mut good = b
            .ins()
            .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
        for (lane, expected) in [
            (1, self.post.elements),
            (3, self.post.extents[0]),
            (4, self.post.extents[1]),
        ] {
            let actual = words.read(b, target + lane);
            let exact = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
            good = b.ins().band(good, exact);
        }
        let nonnull = b.ins().icmp_imm(IntCC::NotEqual, base, 0);
        let low = b.ins().band_imm(base, 7);
        let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
        good = b.ins().band(good, nonnull);
        good = b.ins().band(good, aligned);
        let bytes = b.ins().iconst(types::I64, (self.post.elements * 8) as i64);
        let (end, overflow) = b.ins().uadd_overflow(base, bytes);
        let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
        good = b.ins().band(good, fits);
        for (id, &(slot, _)) in arrays.iter().enumerate() {
            if id == self.post.array {
                continue;
            }
            let ptr = words.read(b, slot);
            let count = words.read(b, slot + 1);
            let shape = self
                .prefix
                .as_ref()
                .and_then(|prefix| prefix.capture_span(id));
            let (bytes, empty) = if let Some([cells, rows, columns]) = shape {
                // The fold proof bounded a nonempty fixed capture span.
                // Exact geometry lets the address check use that span directly.
                let live = b.ins().icmp_imm(IntCC::NotEqual, ptr, 0);
                good = b.ins().band(good, live);
                for (actual, expected) in [
                    (count, cells),
                    (words.read(b, slot + 3), rows),
                    (words.read(b, slot + 4), columns),
                ] {
                    let exact = b.ins().icmp_imm(IntCC::Equal, actual, expected as i64);
                    good = b.ins().band(good, exact);
                }
                (b.ins().iconst(types::I64, (cells * 8) as i64), None)
            } else {
                let bounded =
                    b.ins()
                        .icmp_imm(IntCC::UnsignedLessThanOrEqual, count, isize::MAX as i64 / 8);
                good = b.ins().band(good, bounded);
                let empty = b.ins().icmp_imm(IntCC::Equal, count, 0);
                (b.ins().imul_imm(count, 8), Some(empty))
            };
            let (other_end, overflow) = b.ins().uadd_overflow(ptr, bytes);
            let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, ptr);
            let after = b
                .ins()
                .icmp(IntCC::UnsignedLessThanOrEqual, other_end, base);
            let disjoint = b.ins().bor(before, after);
            let disjoint = empty.map_or(disjoint, |empty| b.ins().bor(empty, disjoint));
            good = b.ins().band(good, fits);
            good = b.ins().band(good, disjoint);
        }
        let admitted = b.create_block();
        b.ins().brif(good, admitted, &[], fallback, &[]);
        b.switch_to_block(admitted);
    }
}

pub(in crate::native_artifact) struct PrivatePhase {
    proof: *const Proof,
    compact_packet: bool,
    pub(in crate::native_artifact) reflected: Option<ReflectedMap>,
    pub(in crate::native_artifact) shadow: Option<shadow_phase::ShadowPhase>,
    pub(super) handoffs: Vec<Handoff>,
    pub(super) row_fold_spans: BTreeMap<usize, [u64; 3]>,
}

impl PrivatePhase {
    /// A one-time source write creates the recurring state's only writable bank.
    /// The paired recipe proves all active reads stay within one old pair.
    pub(super) fn reflected_map(
        prepared: &PreparedNativeProgram,
        region: &Region,
        proof: &Proof,
    ) -> Option<ReflectedMap> {
        use crate::native_artifact::program::prepare::numeric_phase::{
            paired_maps::Recipe, post_write::PostWrite,
        };
        if !proof.arrays.iter().all(|v| v.width == 8) {
            return None;
        }
        let post = PostWrite::derive(
            &prepared.plan().facts(),
            &prepared.metadata().buffer_frames,
            &prepared.metadata().scalar_aggregates,
            &region.tail,
            proof,
        )?;
        let Operation::Map { replacement } = proof.action(post.map_site)? else {
            return None;
        };
        let recipe = Recipe::derive(prepared.plan(), proof, replacement)?;
        let controls = CompilationControls::with_inputs(
            OptimizationOptions::default(),
            prepared.compiler_inputs(),
        );
        let prefix = controls
            .enabled(OptimizationPass::OrderedMapDots)
            .then(|| numeric_compact::ReflectedPrefix::derive(prepared.plan(), proof, &post))
            .flatten();
        let continuation = prefix.as_ref().and_then(|prefix| {
            let (site, cutoff, capture, cells, max_terms) = prefix.continuation_span();
            post.continuation(
                &prepared.plan().facts(),
                &prepared.metadata().buffer_frames,
                &prepared.metadata().scalar_aggregates,
                &region.tail,
                proof,
                site,
                cutoff,
                capture,
                cells,
                max_terms,
                recipe.cutoff,
            )
        });
        Some(ReflectedMap {
            post,
            recipe,
            prefix,
            continuation,
        })
    }

    /// A rejected summary exposes the exact current word/owner packet; every
    /// fallible check precedes its first mutation.
    pub(super) fn supports_summaries(proof: &Proof, reflected: Option<&ReflectedMap>) -> bool {
        let Some(phase) = &proof.phase else {
            return false;
        };
        let summaries: BTreeSet<_> = proof
            .actions
            .iter()
            .filter_map(|(site, action)| {
                matches!(action, Operation::Reduce { .. } | Operation::Map { .. }).then_some(*site)
            })
            .collect();
        !summaries.is_empty()
            && proof.tagged.is_some()
            && phase.loops.len() == 1
            && phase.cold.is_empty()
            && proof.prepaid_sites.is_empty()
            && phase
                .summaries
                .iter()
                .map(|s| s.site)
                .collect::<BTreeSet<_>>()
                == summaries
            && proof.exits.iter().all(|e| {
                e.kind == ExitKind::Unsupported
                    && !e.retire_carrier
                    && e.frames.is_empty()
                    && summaries.contains(&e.to)
            })
            && summaries
                .iter()
                .all(|site| proof.exits.iter().filter(|e| e.to == *site).count() == 1)
            && proof.actions.iter().all(|(site, action)| match action {
                Operation::Map { .. } => reflected.is_some_and(|map| map.post.map_site == *site),
                Operation::Fallback => false,
                Operation::Reduce { fold } => {
                    fold.source.entry as usize == *site
                        && fold.source.region.nested.is_empty()
                        && fold.source.region.reduction.is_some()
                        && fold.arrays.len() == fold.source.region.matrices.len()
                        && fold.arrays.iter().zip(&fold.source.region.matrices).all(
                            |(&array, child)| {
                                proof.arrays.get(array).is_some_and(|a| {
                                    a.width == 8
                                        && a.width == child.width
                                        && !a.appends
                                        && a.witness != usize::MAX
                                })
                            },
                        )
                }
                action => !action.grows(),
            })
    }

    pub(super) fn derive_tagged_folds(
        prepared: &PreparedNativeProgram,
        region: &Region,
        layout: &Layout,
        tagged: &TaggedEntry,
        reflected: Option<ReflectedMap>,
        shadow: Option<shadow_phase::ShadowPhase>,
    ) -> Result<Option<Self>, NativeCompileError> {
        Self::derive_inner(
            prepared,
            region,
            layout,
            false,
            Some(tagged),
            reflected,
            shadow,
        )
    }

    pub(super) fn derive(
        prepared: &PreparedNativeProgram,
        region: &Region,
        layout: &Layout,
        compact_packet: bool,
    ) -> Result<Option<Self>, NativeCompileError> {
        Self::derive_inner(prepared, region, layout, compact_packet, None, None, None)
    }

    fn derive_inner(
        prepared: &PreparedNativeProgram,
        region: &Region,
        layout: &Layout,
        compact_packet: bool,
        tagged: Option<&TaggedEntry>,
        reflected: Option<ReflectedMap>,
        shadow: Option<shadow_phase::ShadowPhase>,
    ) -> Result<Option<Self>, NativeCompileError> {
        let Some(proof) = region.numeric.as_ref() else {
            return Ok(None);
        };
        // First scope: fixed storage, exact Tail descendants and complete
        // source exports. Growing buffers, prepaid fragments and summarized
        // children keep their original implementation.
        let eligible = if tagged.is_some() {
            shadow.is_some() || Self::supports_summaries(proof, reflected.as_ref())
        } else {
            proof.tagged.is_none()
                && proof
                    .phase
                    .as_ref()
                    .is_some_and(|phase| phase.checked_children && phase.cold.is_empty())
        };
        if !eligible
            || !proof.prepaid_sites.is_empty()
            || proof.arrays.iter().any(|array| array.appends)
            || proof.actions.iter().any(|(_, action)| action.grows())
            || !proof.writes()
        {
            return Ok(None);
        }
        let plan = prepared.plan();
        let facts = plan.facts();
        let carrier = region.tail.carrier().get();
        let binding = |array: usize| -> Result<usize, NativeCompileError> {
            let definition = &proof.arrays[array];
            if let ArrayStorage::TaggedCarrier { value, field } = definition.storage {
                return tagged
                    .filter(|_| value == carrier)
                    .and_then(|entry| entry.fields.get(field))
                    .filter(|(_, ty)| ty.words == 6)
                    .map(|(slot, _)| *slot)
                    .ok_or_else(|| backend("ordered fold handoff lacks a current tagged matrix"));
            }
            Ok(layout.array_field(definition, carrier)?.0)
        };
        let mut handoffs = Vec::new();
        for exit in &proof.exits {
            if exit.kind != ExitKind::Unsupported {
                continue;
            }
            if let Some(shadow) = &shadow {
                if exit.to != shadow.terminal {
                    continue;
                }
            } else if !matches!(
                (tagged, proof.action(exit.to)),
                (None, Some(Operation::Fallback))
                    | (
                        Some(_),
                        Some(Operation::Reduce { .. } | Operation::Map { .. })
                    )
            ) {
                return Ok(None);
            }
            let mut outputs = BTreeMap::new();
            let mut exports = Vec::new();
            let mut owners = BTreeSet::new();
            for &value in &exit.values {
                let defined = facts
                    .definition_sites(value)
                    .map_err(backend)?
                    .iter()
                    .any(|d| {
                        d.site()
                            .is_some_and(|site| proof.sites.binary_search(&(site as usize)).is_ok())
                    });
                // The callee never changes source homes defined wholly before
                // this region. Those current bindings remain in its caller.
                let defined = defined || tagged.is_some() && proof.actions.iter().any(|(_, action)| {
                    matches!(action, Operation::Reduce { fold }
                        if fold.source.region.reduction.as_ref().is_some_and(|sum| sum.scalar == value))
                });
                if !defined {
                    // Omitted child-local homes cannot be recreated. The source
                    // proof only publishes the extraction scalar from a fold.
                    if tagged.is_some()
                        && facts.definition_sites(value).map_err(backend)?.iter().any(
                            |definition| {
                                definition.site().is_some_and(|site| {
                                    proof.actions.iter().any(|(_, action)| match action {
                                        Operation::Reduce { fold } => {
                                            fold.source.source_sites().any(|old| old == site)
                                        }
                                        Operation::Map { replacement } => {
                                            replacement.source.source_sites().any(|old| old == site)
                                        }
                                        _ => false,
                                    })
                                })
                            },
                        )
                    {
                        return Ok(None);
                    }
                    continue;
                }
                if plan.values()[value as usize].scalar_kind().is_some() {
                    scalar(
                        &mut outputs,
                        &mut exports,
                        layout.slot(value),
                        Export::Scalar(value as usize),
                    );
                } else if let Some(frame) = proof.frames.iter().find(|f| f.value == value) {
                    let target_fields = layout.ty(value).leaves();
                    if target_fields.len() != frame.arrays.len() {
                        return Ok(None);
                    }
                    let mut scalars = frame.scalar_paths.iter();
                    for ((offset, ty), array) in target_fields.iter().zip(&frame.arrays) {
                        if let Some(array) = array {
                            if ty.words != 6 {
                                return Ok(None);
                            }
                            let from = binding(*array)?;
                            let to = layout.slot(value) + offset;
                            for lane in 0..6 {
                                outputs.insert(to + lane, Output::Word(from + lane));
                            }
                            owners.insert(to + 5);
                        } else {
                            let Some((path, word)) = scalars.next() else {
                                return Ok(None);
                            };
                            let (scalar_offset, scalar_ty) = layout.ty(value).at_path(path)?;
                            if scalar_offset != *offset || scalar_ty.words != 1 {
                                return Ok(None);
                            }
                            scalar(
                                &mut outputs,
                                &mut exports,
                                layout.slot(value) + offset,
                                Export::Shadow(*word),
                            );
                        }
                    }
                    if scalars.next().is_some() {
                        return Ok(None);
                    }
                } else if let Some(&(_, array)) = exit.aliases.iter().find(|&&(v, _)| v == value) {
                    if layout.ty(value).words != 6 {
                        return Ok(None);
                    }
                    let from = binding(array)?;
                    let to = layout.slot(value);
                    for lane in 0..6 {
                        outputs.insert(to + lane, Output::Word(from + lane));
                    }
                    owners.insert(to + 5);
                } else if let Some((base, count)) = prepared
                    .metadata()
                    .scalar_aggregates
                    .slot_at(value as usize)
                {
                    if !layout.ty(value).owners.is_empty() || layout.ty(value).words != count {
                        return Ok(None);
                    }
                    for lane in 0..count {
                        scalar(
                            &mut outputs,
                            &mut exports,
                            layout.slot(value) + lane,
                            Export::Scalar(base + lane),
                        );
                    }
                } else {
                    return Ok(None);
                }
            }
            handoffs.push(Handoff {
                site: exit.to,
                outputs: outputs.into_iter().collect(),
                owners: owners.into_iter().collect(),
                exports,
            });
        }
        if let Some(shadow) = &shadow {
            if let Some(array) = shadow.direct_result {
                let target = region.tail.returned().get();
                if layout.ty(target).words != 6 || !handoffs.is_empty() {
                    return Ok(None);
                }
                let from = binding(array)?;
                let to = layout.slot(target);
                handoffs.push(Handoff {
                    site: shadow.terminal,
                    outputs: (0..6)
                        .map(|lane| (to + lane, Output::Word(from + lane)))
                        .collect(),
                    owners: vec![to + super::super::layout::ARRAY_OWNER],
                    exports: Vec::new(),
                });
            }
            let [terminal] = handoffs.as_slice() else {
                return Ok(None);
            };
            for bank in shadow
                .banks
                .iter()
                .filter(|bank| bank.local_offset.is_none())
            {
                if shadow
                    .direct_result
                    .is_some_and(|array| array != bank.array)
                {
                    continue;
                }
                let owner = binding(bank.array)? + super::super::layout::ARRAY_OWNER;
                if !terminal.outputs.iter().any(|(to, source)| {
                    matches!(source, Output::Word(from) if *from == owner)
                        && terminal.owners.contains(to)
                }) {
                    // A fresh bank still has no language-value reference
                    // until the terminal handoff publishes one of its aliases.
                    return Ok(None);
                }
            }
        }
        let compact_packet = compact_packet
            && prepared
                .compiler_inputs()
                .var_os("MECH_PHASE_INVARIANT_VIEWS")
                .is_some();
        // This tagged private contract excludes growth and rebinding.
        // Keep replacement-map phases on their existing view checks.
        let mut row_fold_spans = BTreeMap::new();
        if tagged.is_some() && reflected.is_none() && shadow.is_none() {
            let controls = CompilationControls::with_inputs(
                OptimizationOptions::default(),
                prepared.compiler_inputs(),
            );
            if controls.enabled(OptimizationPass::OrderedMapDots) {
                row_fold_spans = numeric_compact::fixed_row_fold_spans(plan, proof);
            }
        }
        Ok(Some(Self {
            proof,
            compact_packet: shadow.is_some() || reflected.is_some() || compact_packet,
            shadow,
            handoffs,
            reflected,
            row_fold_spans,
        }))
    }

    pub(in crate::native_artifact) fn permits(&self, proof: &Proof) -> bool {
        std::ptr::eq(self.proof, proof)
    }

    pub(in crate::native_artifact) fn admits_row_fold_span(
        &self,
        proof: &Proof,
        array: usize,
        shape: [u64; 3],
    ) -> bool {
        self.permits(proof) && self.row_fold_spans.get(&array) == Some(&shape)
    }

    /// The root holds every immutable lane until this synchronous call returns.
    /// Written backings pass its unique-owner gate, so another retained lane
    /// cannot alias a backing that this callee mutates. Borrowed read copies
    /// are independently forbidden across phase boundaries.
    pub(super) fn immutable_fixed_arrays(&self, proof: &Proof) -> Vec<usize> {
        if !self.permits(proof) {
            return Vec::new();
        }
        proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(array, view)| {
                (!view.writable
                    && !view.appends
                    && matches!(view.width, 1 | 4)
                    && view.witness != usize::MAX)
                    .then_some(array)
            })
            .collect()
    }

    pub(in crate::native_artifact) fn compact_packet(&self) -> bool {
        self.compact_packet
    }

    /// The caller validates exact view dimensions before admission.
    /// The fixed phase keeps those dimensions through its writes and exports.
    pub(in crate::native_artifact) fn packet_constants(
        &self,
        proof: &Proof,
    ) -> BTreeMap<usize, u64> {
        if !self.permits(proof) {
            return BTreeMap::new();
        }
        if let Some(shadow) = &self.shadow {
            return shadow
                .banks
                .iter()
                .filter(|bank| bank.local_offset.is_none())
                .flat_map(|bank| {
                    // Each staged backing has exactly this initialized extent
                    // at the continuation, including a partial traversal.
                    let base = proof.view(bank.array);
                    let [rows, columns] = bank.shape;
                    [
                        (base + 1, bank.elements),
                        (base + 2, rows),
                        (base + 3, columns),
                    ]
                    .into_iter()
                    .chain(proof.capacity(bank.array).map(|word| (word, bank.elements)))
                })
                .collect();
        }
        let Some(map) = &self.reflected else {
            return self
                .row_fold_spans
                .iter()
                .filter(|(array, _)| proof.arrays[**array].immutable_capture())
                .flat_map(|(&array, &shape)| {
                    let first = proof.view(array) + 1;
                    (first..first + shape.len()).zip(shape)
                })
                .collect();
        };
        let [rows, columns] = map.post.extents;
        proof
            .arrays
            .iter()
            .enumerate()
            .filter_map(|(array, _)| {
                let shape = if array == map.post.array {
                    [map.post.elements, rows, columns]
                } else {
                    map.prefix.as_ref()?.capture_span(array)?
                };
                Some((proof.view(array) + 1, shape))
            })
            .flat_map(|(base, shape)| (base..base + shape.len()).zip(shape))
            .collect()
    }

    pub(in crate::native_artifact) fn exports(
        &self,
        shadow: usize,
    ) -> BTreeMap<usize, Vec<(usize, usize)>> {
        self.handoffs
            .iter()
            .map(|exit| {
                (
                    exit.site,
                    exit.exports
                        .iter()
                        .map(|&(at, ref source)| {
                            (
                                at,
                                match *source {
                                    Export::Scalar(word) => word,
                                    Export::Shadow(word) => shadow + word,
                                },
                            )
                        })
                        .collect(),
                )
            })
            .collect()
    }

    pub(super) fn packet_words(&self) -> usize {
        self.handoffs
            .iter()
            .map(|e| 1 + e.exports.len())
            .max()
            .unwrap_or(0)
    }
}

fn scalar(
    outputs: &mut BTreeMap<usize, Output>,
    exports: &mut Vec<(usize, Export)>,
    target: usize,
    source: Export,
) {
    let at = 1 + exports.len();
    exports.push((at, source));
    outputs.insert(target, Output::Stack(at));
}

/// A partial outer phase stops before an unsupported operation. If all
/// its writes belong to one complete child, selecting the outer phase
/// hides that child on paths which resume in the caller. Keep the child
/// callable from both sides of the handoff. This only ranks existing
/// candidates. Their entry checks and selected effects are unchanged.
pub(super) fn prefer_complete_writers(
    regions: &[Region],
    candidates: &mut Vec<(usize, Option<PrivatePhase>, Option<super::TaggedEntry>)>,
    required: &BTreeSet<usize>,
) {
    if !candidates
        .iter()
        .any(|(_, contract, _)| contract.as_ref().is_some_and(|p| !p.handoffs.is_empty()))
    {
        return;
    }
    let mut children = BTreeMap::new();
    for &(id, _, _) in candidates.iter() {
        let region = &regions[id];
        let Some(parent) = region.tail.parent() else {
            continue;
        };
        let proof = region.numeric.as_ref().unwrap();
        if proof.exits.is_empty()
            && proof.prepaid_sites.is_empty()
            && proof.writes()
            && !proof.arrays.iter().any(|array| array.appends)
        {
            children
                .entry(parent)
                .and_modify(|slot| *slot = None)
                .or_insert(Some(id));
        }
    }
    candidates.retain(|(id, private, _)| {
        let outer = &regions[*id];
        let Some(&Some(child)) = children.get(&outer.iteration) else {
            return true;
        };
        if !private.as_ref().is_some_and(|p| !p.handoffs.is_empty())
            || required.contains(&(outer.tail.header() as usize))
        {
            return true;
        }
        let parent = outer.numeric.as_ref().unwrap();
        let inner = regions[child].numeric.as_ref().unwrap();
        let complete = owns_updates(&parent.sites, &parent.actions, &inner.sites);
        if complete {
            eprintln!(
                "compact complete writer {} selected inside resumable phase {}",
                regions[child].tail.header(),
                outer.tail.header()
            );
        }
        !complete
    });
}

fn owns_updates(outer: &[usize], actions: &[(usize, Operation)], inner: &[usize]) -> bool {
    if inner.is_empty()
        || inner.len() >= outer.len()
        || inner.iter().any(|site| outer.binary_search(site).is_err())
    {
        return false;
    }
    let mut writes = false;
    for (site, action) in actions {
        if action.grows() {
            return false;
        }
        if matches!(action, Operation::Write { .. }) {
            if inner.binary_search(site).is_err() {
                return false;
            }
            writes = true;
        }
    }
    writes
}

#[cfg(all(test, feature = "canonical-native-program-runtime"))]
#[path = "private_phase_tests.rs"]
mod tests;
