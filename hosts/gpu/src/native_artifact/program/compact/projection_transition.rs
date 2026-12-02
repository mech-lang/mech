//! One contiguous projection and its proved consumers, inside an ordinary
//! source transition. Enclosing tags, reductions and terminal exits stay on
//! their own source paths. Failed speculative updates restore exclusive data banks before replay.
use super::{
    arrays::{self, Arrays, work_events},
    collections::Collections,
    flow::Flow,
    layout::{ARRAY_OWNER, Layout, LayoutKind},
    owner_flow::OwnerFlow,
};
use crate::native_artifact::{
    NativeCompileError,
    codegen::common::ssa_words::Words,
    program::{
        codegen::{
            numeric_phase_maps::{ProjectionWork, emit_compact_projection_consumers},
            numeric_phase_reductions::{CompactMapOutput, emit_compact_range_map},
        },
        prepare::{
            PreparedNativeProgram,
            numeric_phase::{
                masks::Mask, matrix_maps::Replacement, projection_consumers::ProjectionConsumers,
            },
            readonly_numeric::{Operation, Proof},
        },
    },
};
use cranelift_codegen::ir::{Block, InstBuilder, MemFlags, Value, condcodes::IntCC, types};
use cranelift_frontend::FunctionBuilder;
use cranelift_module::Module;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeProgramArtifactPlan as Plan, NativeScalarKind,
};
use std::collections::{BTreeMap, BTreeSet};

#[path = "projection_stack_map.rs"]
mod stack_map;
#[path = "projection_carry.rs"]
mod carry;
pub(super) use carry::Epoch;
pub(super) use stack_map::StackMap;

pub(super) struct Transition<'a> {
    pub preceding: Option<StackMap<'a>>,
    pub entry: usize,
    pub exit: usize,
    pub sites: BTreeSet<usize>,
    pub(super) outer: usize,
    group: ProjectionConsumers,
    normalized: u32,
    // Input matrix spans stay borrowed throughout the invocation.
    borrowed_ports: Vec<usize>,
    outputs: Vec<Output<'a>>,
    scratch_bytes: u32,
    collection_ids: BTreeSet<u32>,
    retire: Vec<usize>,
}
struct Output<'a> {
    map: &'a Replacement,
    old: u32,
    // Intermediate sibling maps retain their full checked Mech expression.
    sibling: Option<Mask>,
    // A row-store publishes a narrower, source-proved tail of its row.
    publish: Option<Mask>,
    offset: u32,
}

fn stable_inputs(
    defs: &[Vec<u32>],
    uses: &[Vec<u32>],
    sites: &BTreeSet<usize>,
    inputs: &BTreeSet<u32>,
    outputs: &BTreeSet<u32>,
) -> bool {
    let definitions: BTreeSet<_> = sites
        .iter()
        .flat_map(|&site| defs[site].iter().copied())
        .collect();
    // Source maps bind all captures at their own original sites. Hoisting
    // their inputs to the start is sound only when nothing in the interval
    // produces them. The projection result has a separately proved closed use.
    definitions.is_disjoint(inputs)
        && uses.iter().enumerate().all(|(site, uses)| {
            sites.contains(&site)
                || uses
                    .iter()
                    .all(|value| !definitions.contains(value) || outputs.contains(value))
        })
}

fn region_boundary(
    successors: &[Vec<usize>],
    sites: &BTreeSet<usize>,
    entry: usize,
    exit: usize,
) -> bool {
    sites.contains(&entry)
        && !sites.contains(&exit)
        && successors.iter().enumerate().all(|(from, successors)| {
            successors.iter().all(|&to| {
                if sites.contains(&from) {
                    to == exit || sites.contains(&to)
                } else {
                    to == entry || !sites.contains(&to)
                }
            })
        })
}

fn operand(map: &Replacement, bank: usize) -> Option<u32> {
    let mut matches = map
        .arrays
        .iter()
        .zip(&map.source.region.matrices)
        .filter_map(|(&root, matrix)| (bank == root).then_some(matrix.value));
    let first = matches.next()?;
    matches.all(|value| value == first).then_some(first)
}

/// First reserve the original projection transitions in source order. An
/// optional producer can use only the remaining stack and unclaimed sites.
type Footprint<'a> = (&'a BTreeSet<usize>, u32);

#[derive(Debug, PartialEq, Eq)]
enum Admission {
    Skip,
    Projection,
    ProjectionWithMap,
}

fn reserve_projections<'a>(
    candidates: impl Iterator<Item = (Footprint<'a>, Option<Footprint<'a>>)>,
) -> Vec<Admission> {
    let mut claimed = BTreeSet::new();
    let mut remaining = STACK_LIMIT;
    let mut reserve = |(sites, bytes): Footprint<'_>| {
        if bytes > remaining || !claimed.is_disjoint(sites) {
            return false;
        }
        claimed.extend(sites);
        remaining -= bytes;
        true
    };
    let cores: Vec<_> = candidates
        .map(|(core, map)| (reserve(core), map))
        .collect();
    cores.into_iter().map(|(admitted, map)| {
        if !admitted {
            Admission::Skip
        } else if map.is_some_and(&mut reserve) {
            Admission::ProjectionWithMap
        } else {
            Admission::Projection
        }
    }).collect()
}

impl<'a> Transition<'a> {
    pub fn derive_all(
        prepared: &'a PreparedNativeProgram,
        flow: &Flow,
        layout: &Layout,
        owners: &OwnerFlow,
        site_available: impl Fn(usize) -> bool,
    ) -> Vec<Self> {
        let candidates: Vec<_> = prepared
            .metadata()
            .closed_tails
            .regions
            .iter()
            .filter_map(|region| {
                Self::derive(
                    prepared.plan(),
                    flow,
                    layout,
                    owners,
                    region.tail.header() as usize,
                    region.numeric.as_ref()?,
                )
            })
            .collect();
        let admissions = reserve_projections(candidates.iter().map(|t| {
            let map = t.preceding.as_ref()
                .filter(|m| m.sites.iter().all(|&site| site_available(site)))
                .map(|m| (&m.sites, m.bytes));
            ((&t.sites, t.scratch_bytes), map)
        }));
        candidates.into_iter().zip(admissions).filter_map(|(mut t, admission)| {
            match admission {
                Admission::Skip => None,
                Admission::Projection => { t.preceding = None; Some(t) }
                Admission::ProjectionWithMap => Some(t),
            }
        }).collect()
    }

    fn derive(
        plan: &Plan,
        flow: &Flow,
        layout: &Layout,
        owners: &OwnerFlow,
        outer: usize,
        proof: &'a Proof,
    ) -> Option<Self> {
        let group = ProjectionConsumers::derive(plan, proof)?;
        let mut offset = 0usize;
        let mut borrowed_ports = Vec::new();
        for &id in &flow.inputs {
            let ty = layout.ty(id);
            match &ty.kind {
                LayoutKind::Scalar { .. } => {}
                LayoutKind::Array { element }
                    if matches!(
                        element.kind,
                        LayoutKind::Scalar {
                            bytes: 8,
                            float: true,
                            ..
                        }
                    ) =>
                {
                    borrowed_ports.push(offset)
                }
                _ => return None,
            }
            offset = offset.checked_add(ty.words)?;
        }
        let entry = group.producer;
        let mut site = entry;
        let mut sites = BTreeSet::new();
        let mut outputs = Vec::new();
        let mut inputs = BTreeSet::from([group.norm, group.pivot]);
        let mut collections = BTreeSet::new();
        let mut output_ids = BTreeSet::new();
        let mut roots = BTreeSet::new();
        let mut normalized = None;
        let exit = loop {
            let Operation::Map { replacement: map } = proof.action(site)? else {
                return None;
            };
            let source = &map.source;
            if source.entry as usize != site
                || sites.contains(&site)
                || plan.values()[source.region.result as usize].scalar_kind()
                    != Some(NativeScalarKind::F64)
                || source.region.output_width != 8
            {
                return None;
            }
            sites.extend(
                source
                    .source_sites()
                    .chain([source.region.exit])
                    .map(|s| s as usize),
            );
            if site == entry {
                normalized = Some(operand(map, group.normalized)?);
                inputs.insert(normalized?);
                inputs.insert(operand(map, group.data)?);
            } else {
                let sibling = if site == group.row_store || site == group.column_update {
                    None
                } else {
                    if source.region.transpose.is_some() {
                        return None;
                    }
                    let mask = Mask::derive_compact_rectangle(plan, &source.region)?;
                    if map.arrays.get(mask.base()) != Some(&map.target) {
                        return None;
                    }
                    // These current views must all exist before the projection.
                    inputs.extend(source.region.matrices.iter().map(|m| m.value));
                    inputs.extend(source.region.captures.iter().copied());
                    inputs.insert(source.first);
                    Some(mask)
                };
                let old = operand(map, map.target)?;
                inputs.insert(old);
                let shape = proof
                    .map_banks
                    .iter()
                    .find(|bank| bank.array == map.target)?;
                if shape.extents != source.extents
                    || shape.elements != source.elements
                    || !roots.insert(map.target)
                    || !output_ids.insert(source.output)
                    || owners.live_at_entry(entry, layout.slot(source.output) + ARRAY_OWNER)
                {
                    return None;
                }
                if site == group.column_update {
                    let Operation::Map {
                        replacement: product,
                    } = proof.action(entry)?
                    else {
                        return None;
                    };
                    if operand(product, group.data)? != old
                        || operand(map, group.normalized)? != normalized?
                    {
                        return None;
                    }
                }
                outputs.push(Output {
                    map,
                    old,
                    sibling,
                    publish: None,
                    offset: 0,
                });
            }
            if site == group.column_update {
                break source.after as usize;
            }
            site = source.after as usize;
        };
        if !region_boundary(&flow.successors, &sites, entry, exit)
            || !stable_inputs(&flow.defs, &flow.uses, &sites, &inputs, &output_ids)
            || flow
                .complete
                .iter()
                .enumerate()
                .any(|(site, &complete)| complete && sites.contains(&site))
            || plan
                .activation_boundary()
                .is_some_and(|s| sites.contains(&(s as usize)))
        {
            return None;
        }
        for &site in &sites {
            match plan.blocks()[site].action() {
                Action::CollectionBegin { collection }
                | Action::CollectionFinish { collection } => {
                    let definition = plan.collections().get(*collection as usize)?;
                    if ![definition.begin(), definition.finish()]
                        .iter()
                        .all(|&s| sites.contains(&(s as usize)))
                    {
                        return None;
                    }
                    collections.insert(*collection);
                }
                _ => {}
            }
        }
        let mut scratch_bytes = 0u32;
        for out in &mut outputs {
            let slot = layout.slot(out.old) + ARRAY_OWNER;
            let source = &out.map.source;
            if !owners.live_at_entry(entry, slot) || owners.live_at_entry(exit, slot) {
                return None;
            }
            out.offset = reserve_bank(&mut scratch_bytes, source.elements)?;
            if source.entry as usize != group.row_store {
                let mask = Mask::derive_compact_rectangle(plan, &source.region)?;
                if out.map.arrays.get(mask.base()) != Some(&out.map.target) {
                    return None;
                }
                out.publish = Some(mask);
            }
        }
        let checked_views: BTreeSet<_> = outputs.iter().map(|o| o.old).chain(normalized).collect();
        if outputs.iter().filter(|o| o.sibling.is_some()).any(|o| {
            o.map
                .source
                .region
                .matrices
                .iter()
                .any(|m| !checked_views.contains(&m.value))
        }) {
            return None;
        }
        let output_owners = output_ids
            .iter()
            .map(|&id| layout.slot(id) + ARRAY_OWNER)
            .collect::<Vec<_>>();
        let retire = owners.retire_bypass(entry, exit, &output_owners);
        let preceding = StackMap::derive(plan, flow, owners, layout, proof, &group, normalized?, &sites)
            .filter(|map| map.bytes <= STACK_LIMIT - scratch_bytes);

        Some(Self {
            entry,
            exit,
            sites,
            outer,
            group,
            normalized: normalized?,
            preceding,
            outputs,
            borrowed_ports,
            scratch_bytes,
            collection_ids: collections,
            retire,
        })
    }

    pub fn summary(&self) -> serde_json::Value {
        serde_json::json!({
            "source_header":self.outer, "entry":self.entry, "after":self.exit,
            "preceding_stack_map": self.preceding.as_ref().map(|map| serde_json::json!({
                "entry": map.source.source.entry, "after": map.source.source.after,
                "bytes": map.bytes, "value": self.normalized,
            })),
            "covered_source_sites":self.sites, "projection":self.group.producer,
            "private_output_maps": self.outputs.iter().map(|o| o.map.source.entry).collect::<Vec<_>>(),
            "register_projection_consumers":[self.group.row_store,self.group.column_update],
            "rollback":self.entry, "publication":"exclusive fixed-row residual writes retain original bits until all arithmetic checks succeed; on failure restore touched cells before replay; staged siblings publish after all checks",
            "private_stack_bytes":self.scratch_bytes,
            "private_bank_offsets":self.outputs.iter().map(|o| (o.map.source.entry,o.offset,o.map.source.elements*8)).collect::<Vec<_>>(),
        })
    }

    pub fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        input_packet: Value,
        carry: Option<Epoch>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        collections: &Collections,
        plan: &Plan,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let ordinary = b.create_block();
        for &id in &self.collection_ids {
            // A source CollectionBegin can retire an earlier unfinished builder.
            // Do not bypass that effect when entering with one still live.
            let owner = collections.view(b, id)[5];
            let empty = b.ins().icmp_imm(IntCC::Equal, owner, 0);
            require(b, empty, ordinary);
        }
        let pivot = words.read(b, layout.slot(self.group.pivot));
        let nz = b.ins().icmp_imm(IntCC::NotEqual, pivot, 0);
        let bound = b.ins().icmp_imm(
            IntCC::UnsignedLessThanOrEqual,
            pivot,
            self.group.columns as i64,
        );
        let in_range = b.ins().band(nz, bound);
        require(b, in_range, ordinary);
        let q = checked_source(
            b,
            words,
            layout,
            self.normalized,
            [self.group.rows, 1],
            ordinary,
        );
        let mut inputs = Vec::new();
        for o in &self.outputs {
            inputs.push(checked_source(
                b,
                words,
                layout,
                o.old,
                o.map.source.extents,
                ordinary,
            ));
        }
        let scratch = b.create_sized_stack_slot(cranelift_codegen::ir::StackSlotData::new(
            cranelift_codegen::ir::StackSlotKind::ExplicitSlot,
            self.scratch_bytes,
            3,
        ));
        let bank = arrays::declare_import(module, "mech_compact_exclusive_f64", 4, 1)?;
        let bank = module.declare_func_in_func(bank, b.func);
        let mut external = Vec::new();
        for &at in &self.borrowed_ports {
            let ptr = b.ins().load(
                types::I64,
                MemFlags::new(),
                input_packet,
                crate::native_artifact::compiler::offset(at)?,
            );
            let count = b.ins().load(
                types::I64,
                MemFlags::new(),
                input_packet,
                crate::native_artifact::compiler::offset(at + 1)?,
            );
            let small = b.ins().icmp_imm(
                IntCC::UnsignedLessThanOrEqual,
                count,
                (isize::MAX / 8) as i64,
            );
            require(b, small, ordinary);
            let bytes = b.ins().imul_imm(count, 8);
            let (end, overflow) = b.ins().uadd_overflow(ptr, bytes);
            let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
            require(b, fits, ordinary);
            external.push((ptr, end));
        }
        let q_end = b.ins().iadd_imm(q, (self.group.rows * 8) as i64);
        external.push((q, q_end));
        let ends: Vec<_> = self
            .outputs
            .iter()
            .zip(&inputs)
            .map(|(o, &old)| b.ins().iadd_imm(old, (o.map.source.elements * 8) as i64))
            .collect();
        let mut private = Vec::new();
        for (index, out) in self.outputs.iter().enumerate() {
            let cells = b.ins().iconst(types::I64, out.map.source.elements as i64);
            let slot = layout.slot(out.old);
            let owner = words.read(b, slot + ARRAY_OWNER);
            let capacity = words.read(b, slot + 2);
            let exact = b.ins().icmp(IntCC::Equal, capacity, cells);
            require(b, exact, ordinary);
            let old = inputs[index];
            let end = ends[index];
            let call = b.ins().call(bank, &[arrays.heap, owner, old, cells]);
            let unique = b.inst_results(call)[0];
            require(b, unique, ordinary);
            for (i, (&peer, &peer_end)) in inputs.iter().zip(&ends).enumerate() {
                if i < index {
                    require_disjoint(b, old, end, peer, peer_end, ordinary);
                }
            }
            for &(ptr, limit) in &external {
                require_disjoint(b, old, end, ptr, limit, ordinary);
            }
            let dst = b.ins().stack_addr(types::I64, scratch, out.offset as i32);
            private.push((dst, owner, cells));
        }
        // Siblings read their original views before the projection touches A.
        // On an exclusive update, its emitter restores A before any source replay.
        let mut evaluated = Vec::new();
        let mut data = None;
        let mut upper = None;
        for (index, (out, &(dst, _, _))) in self.outputs.iter().zip(&private).enumerate() {
            let src = &out.map.source;
            if let Some(mask) = &out.sibling {
                let bytes = b.ins().iconst(types::I64, (src.elements * 8) as i64);
                let region = &src.region;
                let mut views = Vec::new();
                for matrix in &region.matrices {
                    let slot = layout.slot(matrix.value);
                    let [ptr, len, cap, rows, cols] =
                        [0, 1, 2, 3, 4].map(|n| words.read(b, slot + n));
                    let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, len, cap);
                    require(b, fits, ordinary);
                    views.push([ptr, len, rows, cols]);
                }
                let captures = region
                    .captures
                    .iter()
                    .map(|&v| (v, words.read(b, layout.slot(v))))
                    .collect::<BTreeMap<_, _>>();
                let first = words.read(b, layout.slot(src.first));
                let count = b.ins().iconst(types::I64, src.count as i64);
                let (_, selected) = emit_compact_range_map(
                    b,
                    region,
                    plan,
                    first,
                    count,
                    &views,
                    &captures,
                    Some(CompactMapOutput {
                        data: dst,
                        bytes,
                        write_back: None,
                        deferred: true,
                    }),
                    Some(mask),
                    ordinary,
                )?;
                evaluated.push((src.entry, selected.expect("masked sibling")));
            } else if out.map.target == self.group.data {
                data = Some((inputs[index], dst));
            } else if out.map.target == self.group.upper {
                upper = Some(dst);
            }
        }
        let norm = words.read(b, layout.slot(self.group.norm));
        let norm = b.ins().bitcast(types::F64, MemFlags::new(), norm);
        let (old_a, new_a) = data.expect("proved update");
        let incoming = carry.map(|epoch| epoch.begin(b));
        let direct = emit_compact_projection_consumers(
            b,
            &self.group,
            q,
            old_a,
            new_a,
            upper.expect("row bank"),
            pivot,
            norm,
            ordinary,
            incoming,
            |b, event| {
                arrays.source(self.entry);
                match event {
                    ProjectionWork::ReadFactors => arrays.work(b, work_events::RANGE_READS,
                        |b| b.ins().iconst(types::I64, self.group.rows as i64)),
                    ProjectionWork::ReadMatrix => arrays.work(b, work_events::RANGE_READS, |b| {
                        let trailing = b.ins().irsub_imm(pivot, self.group.columns as i64);
                        let round = b.ins().iadd_imm(trailing, 1);
                        let covered = b.ins().band_imm(round, -2);
                        b.ins().imul_imm(covered, self.group.rows as i64)
                    }),
                    ProjectionWork::RangeReused => arrays.work(b, work_events::RANGE_REUSED,
                        |b| b.ins().iconst(types::I64, 1)),
                    ProjectionWork::RangeCertified => arrays.work(b, work_events::RANGE_CERTIFIED,
                        |b| b.ins().iconst(types::I64, 1)),
                    ProjectionWork::Journal { through, restored } => arrays.work(b, work_events::COPY, |b| {
                        let columns = b.ins().isub(through, pivot);
                        let bytes = (self.group.rows * 8) as i64;
                        b.ins().imul_imm(columns, if restored { bytes * 2 } else { bytes })
                    }),
                }
            },
        );
        arrays.source(self.entry);
        arrays.work(b, work_events::PHASE, |b| b.ins().iconst(types::I64, 1));
        for (site, count) in evaluated {
            arrays.source(site as usize);
            arrays.work(b, work_events::CELLS, |_| count);
        }
        for (site, rows, diagonal) in [
            (self.group.row_store, 1, true),
            (self.group.column_update, self.group.rows, false),
        ] {
            arrays.source(site);
            arrays.work(b, work_events::CELLS, |b| {
                let trailing = b.ins().irsub_imm(pivot, self.group.columns as i64);
                if diagonal {
                    b.ins().iadd_imm(trailing, 1)
                } else {
                    b.ins().imul_imm(trailing, rows as i64)
                }
            });
        }
        for (index, (out, &(working, owner, cells))) in
            self.outputs.iter().zip(&private).enumerate()
        {
            let source = &out.map.source;
            let [rows, cols] = source.extents.map(|n| b.ins().iconst(types::I64, n as i64));
            arrays.source(source.entry as usize);
            if direct && out.map.target == self.group.data {
                // No scratch-to-owner traversal: the complete update is already
                // in its exclusive bank and all remaining publications are copies.
            } else if let Some(mask) = &out.publish {
                let captures = source
                    .region
                    .captures
                    .iter()
                    .map(|&id| (id, words.read(b, layout.slot(id))))
                    .collect();
                let selected=crate::native_artifact::program::codegen::numeric_phase_maps::publish_compact_mask(
                    b,mask,&captures,working,inputs[index])?;
                arrays.work(b, work_events::COPY, |b| b.ins().imul_imm(selected, 8));
            } else {
                // The recognized row-store writes exactly the pivot diagonal
                // and its trailing coefficients. No other scratch cell is read.
                let diagonal = b.ins().iadd_imm(pivot, -1);
                let first = b
                    .ins()
                    .imul_imm(diagonal, (self.group.columns + 1) as i64 * 8);
                let src = b.ins().iadd(working, first);
                let dst = b.ins().iadd(inputs[index], first);
                let tail = b.ins().irsub_imm(diagonal, self.group.columns as i64);
                let bytes = b.ins().imul_imm(tail, 8);
                arrays.copy(b, dst, src, bytes);
            }
            arrays.retain(b, owner);
            arrays::write(
                words,
                b,
                layout.slot(source.output),
                &[inputs[index], cells, cells, rows, cols, owner],
            );
        }
        arrays.retire(b, words, &self.retire, error);
        if let Some((epoch, (_, issued))) = carry.zip(incoming) {
            epoch.commit(b, issued);
        }
        b.ins().jump(after, &[]);
        b.switch_to_block(ordinary);
        arrays.source(self.entry);
        Ok(())
    }
}

// Offsets are assigned by the compiler from proved fixed extents. The cap
// limits generated stack use only; larger banks keep the registered route.
const STACK_LIMIT: u32 = 32 * 1024;

fn reserve_bank(total: &mut u32, cells: u64) -> Option<u32> {
    let bytes = u32::try_from(cells.checked_mul(8)?).ok()?;
    let offset = *total;
    let end = offset.checked_add(bytes)?;
    if bytes == 0 || end > STACK_LIMIT {
        return None;
    }
    *total = end;
    Some(offset)
}

fn require(b: &mut FunctionBuilder<'_>, condition: Value, fallback: Block) {
    let next = b.create_block();
    b.ins().brif(condition, next, &[], fallback, &[]);
    b.switch_to_block(next);
}

fn require_disjoint(
    b: &mut FunctionBuilder<'_>,
    begin: Value,
    end: Value,
    peer: Value,
    peer_end: Value,
    fallback: Block,
) {
    let left = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, peer);
    let right = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, peer_end, begin);
    let empty = b.ins().icmp(IntCC::Equal, peer, peer_end);
    let disjoint = b.ins().bor(left, right);
    let ok = b.ins().bor(disjoint, empty);
    require(b, ok, fallback);
}

fn checked_source(
    b: &mut FunctionBuilder<'_>,
    words: &Words,
    layout: &Layout,
    value: u32,
    [rows, cols]: [u64; 2],
    fallback: Block,
) -> Value {
    let base = layout.slot(value);
    let [pointer, length, capacity, actual_rows, actual_cols] =
        [0, 1, 2, 3, 4].map(|i| words.read(b, base + i));
    let cells = rows * cols;
    let mut valid = b
        .ins()
        .icmp(IntCC::UnsignedLessThanOrEqual, length, capacity);
    for (word, expected) in [(length, cells), (actual_rows, rows), (actual_cols, cols)] {
        let same = b.ins().icmp_imm(IntCC::Equal, word, expected as i64);
        valid = b.ins().band(valid, same);
    }
    let nonnull = b.ins().icmp_imm(IntCC::NotEqual, pointer, 0);
    let low = b.ins().band_imm(pointer, 7);
    let aligned = b.ins().icmp_imm(IntCC::Equal, low, 0);
    let bytes = b.ins().iconst(types::I64, (cells * 8) as i64);
    let (_, overflow) = b.ins().uadd_overflow(pointer, bytes);
    let span = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
    for check in [nonnull, aligned, span] {
        valid = b.ins().band(valid, check);
    }
    require(b, valid, fallback);
    pointer
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_bank_offsets_are_bounded_and_rejections_leave_the_cursor_intact() {
        let mut total = 0;
        assert_eq!(reserve_bank(&mut total, 3), Some(0));
        assert_eq!(reserve_bank(&mut total, 0), None);
        assert_eq!(reserve_bank(&mut total, u64::MAX), None);
        assert_eq!(reserve_bank(&mut total, 4093), Some(24));
        assert_eq!(reserve_bank(&mut total, 1), None);
        assert_eq!(total, STACK_LIMIT);
    }
    #[test]
    fn optional_maps_cannot_crowd_out_current_or_later_projection_transitions() {
        let a = BTreeSet::from([10]);
        let b = BTreeSet::from([20]);
        let c = BTreeSet::from([30]);
        let x = BTreeSet::from([40]);
        let y = BTreeSet::from([50]);
        // The first map overlaps the later projection. The second exceeds
        // the one remaining word. Both reservations fail without consuming
        // any capacity, leaving the last map able to use that word.
        let claims = [
            ((&a, 8), Some((&b, 8))),
            ((&b, 8), Some((&x, 16))),
            ((&c, STACK_LIMIT - 24), Some((&y, 8))),
            ((&a, 8), Some((&x, 8))),
        ];
        assert_eq!(reserve_projections(claims.into_iter()), [
            Admission::Projection, Admission::Projection, Admission::ProjectionWithMap, Admission::Skip,
        ]);
    }

    #[test]
    fn interior_entry_side_exit_and_escaping_intermediate_are_rejected() {
        let interval = BTreeSet::from([1, 2]);
        let mut edges = vec![vec![1], vec![2], vec![3], vec![]];
        assert!(region_boundary(&edges, &interval, 1, 3));
        edges[0].push(2);
        assert!(!region_boundary(&edges, &interval, 1, 3));
        edges[0].pop();
        edges[2].push(0);
        assert!(!region_boundary(&edges, &interval, 1, 3));

        let definitions = [vec![8], vec![13], vec![21], vec![]];
        let mut uses = [vec![], vec![8], vec![13], vec![21]];
        let inputs = BTreeSet::from([8]);
        let outputs = BTreeSet::from([21]);
        assert!(stable_inputs(
            &definitions,
            &uses,
            &interval,
            &inputs,
            &outputs
        ));
        assert!(!stable_inputs(
            &definitions,
            &uses,
            &interval,
            &BTreeSet::from([13]),
            &outputs
        ));
        uses[3].push(13);
        assert!(!stable_inputs(
            &definitions,
            &uses,
            &interval,
            &inputs,
            &outputs
        ));
    }
}
