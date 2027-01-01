mod adapter;
mod work_function;
mod admission;
mod bounded;
mod collection;
mod collection_forest;
mod collection_inventory;
pub(super) mod countdown;
mod extent;
pub(in crate::native_artifact::program) mod inventory;
mod lineage;
mod loop_regions;
pub(in crate::native_artifact::program) mod nested_table;
mod prefix;
pub(super) mod production_entry;
pub(super) mod production_marks;
pub(super) mod production_owner_access;
pub(super) mod production_reads;
pub(super) mod production_scalar_stores;
pub(super) mod production_retirement;
mod production_operands;
mod production_scan;
pub(super) mod production_spans;
pub(super) mod production_terminal;
pub(super) mod production_values;
pub(in crate::native_artifact::program) mod provenance;
pub(in crate::native_artifact) mod resources;
mod scans;
pub(super) mod selected_countdown;
mod selected_loop;

/// Route threading must retain both sides of a certified iteration boundary.
pub(in crate::native_artifact::program) fn loop_boundary(
    location: cranelift_codegen::ir::SourceLoc,
) -> bool {
    matches!(
        location.bits() & !provenance::SITE_MASK,
        provenance::HEADER | provenance::LATCH
    )
}
#[cfg(test)]
mod tests;

use super::PreparedObject;
use crate::native_artifact::{
    CompactContract, CompactPort, NativeCompileError,
    compact_runtime::invocation_abi, identity::host_target_tag,
    program::compact_invocation::contract,
};
use cranelift_module::FuncId;
use mech_engine::native_artifact::NativeProgramArtifactPlan as Plan;

pub struct CheckedCompactObject {
    bytes: Vec<u8>,
    symbol: String,
    contract: Vec<u8>,
    capacity_aware: bool,
}
impl CheckedCompactObject {
    pub(in crate::native_artifact::program) fn new(
        bytes: Vec<u8>,
        symbol: String,
        contract: Vec<u8>,
        capacity_aware: bool,
    ) -> Self {
        Self {
            bytes,
            symbol,
            contract,
            capacity_aware,
        }
    }
    pub fn object_bytes(&self) -> &[u8] {
        &self.bytes
    }
    pub fn module_symbol(&self) -> &str {
        &self.symbol
    }
    pub fn contract(&self) -> CompactContract<'_> {
        if self.capacity_aware {
            CompactContract::parse_library(&self.contract)
        } else {
            CompactContract::parse(&self.contract)
        }
        .expect("checked at emission")
    }
}
pub(super) fn packet_stack_address(
    function: &cranelift_codegen::ir::Function,
    address: cranelift_codegen::ir::Value,
) -> Option<(cranelift_codegen::ir::StackSlot, i32)> {
    let production_operands::Operand::LocalAddress(slot, base) =
        production_operands::Operand::selected(function, address)? else { return None };
    Some((slot, base))
}

pub(super) fn invalid(reason: &'static str) -> NativeCompileError {
    NativeCompileError::InvalidPlan { node: None, reason }
}
pub(in crate::native_artifact::program) fn symbol(
    name: &str,
    capacity_aware: bool,
) -> Result<String, NativeCompileError> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .enumerate()
            .all(|(i, b)| b == b'_' || b.is_ascii_alphabetic() || (i > 0 && b.is_ascii_digit()))
    {
        return Err(invalid("invalid checked compact module name"));
    }
    let version = if capacity_aware { 2 } else { 1 };
    Ok(format!("mech_compact_{name}_v{version}"))
}
#[derive(Clone, Copy)]
pub(super) struct HistoryWorker {
    pub layout: crate::native_artifact::compact_runtime::HistoryLayout,
    pub port: usize,
    pub fill: FuncId,
}

#[derive(Clone, Copy)]
pub(super) struct PreparedMatchWorker {
    pub table: cranelift_module::DataId,
    pub query_bodies: [FuncId; 3],
}

pub(in crate::native_artifact::program) struct Root {
    pub function: FuncId,
    pub heap_abi: bool,
    pub ports: Vec<(u32, usize, usize)>,
    pub input_words: usize,
    pub output_words: usize,
    pub(super) terminal: Option<production_terminal::SelectedTerminal>,
    pub(super) projection: Option<super::terminal_appends::TerminalAppends>,
    pub(super) history_worker: Option<HistoryWorker>,
    pub(super) striped_index: Option<[FuncId; 2]>,
    pub(super) prepared_matches: Option<PreparedMatchWorker>,
    pub(super) outline_packets: std::collections::BTreeMap<u32, resources::OutlinePackets>,
    pub(super) continuation_bodies: resources::ContinuationBodies,
}

pub(in crate::native_artifact::program) type BufferFrames =
    std::cell::OnceCell<Result<mech_engine::native_artifact::NativeBufferFrames, &'static str>>;

fn buffer_frames<'a>(
    facts: &mech_engine::native_artifact::NativeProgramFacts<'_>,
    frames: &'a BufferFrames,
) -> &'a Result<mech_engine::native_artifact::NativeBufferFrames, &'static str> {
    frames.get_or_init(|| facts.buffer_frame_owner_layouts().map(|(frames, _)| frames))
}

pub(in crate::native_artifact::program) struct CheckedDefinition {
    pub symbol: String,
    capacity_aware: bool,
    admission: admission::Admission,
    pub(super) flow: super::flow::Flow,
    loop_plan: Option<CheckedLoop>,
    pub root: Option<Root>,
}
enum CheckedLoop {
    Tail(bounded::Bounded),
    Collection(collection::CheckedCollection),
    Composition(collection_forest::CollectionForest),
    FixedByteTables(provenance::LoopSites),
    Production(Box<production_entry::ProductionEntry>, Option<provenance::LoopSites>),
}
impl CheckedLoop {
    fn sites(&self) -> Option<&provenance::LoopSites> {
        match self {
            Self::Tail(bounded) => Some(&bounded.sites),
            Self::Collection(collection) => Some(&collection.sites),
            Self::Composition(forest) => Some(&forest.sites),
            Self::FixedByteTables(sites) => Some(sites),
            Self::Production(_, sites) => sites.as_ref(),
        }
    }
}

impl CheckedDefinition {
    pub fn new(
        facts: &mech_engine::native_artifact::NativeProgramFacts<'_>,
        frames: &BufferFrames,
        symbol: &str,
        capacity_aware: bool,
        nested: &mut Option<serde_json::Value>,
    ) -> Result<Self, NativeCompileError> {
        let (admission, flow) = admission::derive_with_nested_tables(facts, frames, nested)?;
        if capacity_aware
            && (admission.inputs.len() != 2
                || !admission.inputs.iter().all(|port| port.admits_byte_row())
                || !admission.output.admits_byte_row())
        {
            return Err(invalid(
                "compact library requires two borrowed U8 rows and one owned U8 row",
            ));
        }
        Ok(Self {
            symbol: symbol.to_owned(),
            capacity_aware,
            admission,
            flow,
            root: None,
            loop_plan: None,
        })
    }
    /// Some source loops can only be certified once their layout and
    /// operations are available. A completed proof survives emission retries.
    pub(in crate::native_artifact::program) fn pending_loop_proof(&self) -> bool {
        self.admission.cycle.is_some() && self.loop_plan.is_none()
    }

    pub(super) fn prepare(
        &mut self,
        prepared: &crate::native_artifact::program::prepare::PreparedNativeProgram,
        layout: &super::layout::Layout,
        actions: &[super::recipes::Recipe],
    ) -> Result<Option<provenance::LoopSites>, NativeCompileError> {
        if self.loop_plan.is_none() {
            self.loop_plan = match self.admission.cycle.as_ref() {
                Some(admission::SourceLoop::Tail(id)) => Some(CheckedLoop::Tail(
                    bounded::Bounded::derive(prepared, *id, &self.flow, layout, actions)?,
                )),
                Some(admission::SourceLoop::Collection(source)) => Some(CheckedLoop::Collection(
                    collection::CheckedCollection::derive(
                        &prepared.plan().facts(),
                        *source,
                        &self.flow,
                        layout,
                        actions,
                    )?,
                )),
                Some(
                    source @ (admission::SourceLoop::Composition
                    | admission::SourceLoop::Countdown(_)
                    | admission::SourceLoop::Scans),
                ) => {
                    Some(CheckedLoop::Composition(
                        collection_forest::CollectionForest::derive(
                            prepared.plan(),
                            &self.flow,
                            layout,
                            actions,
                            self.admission.output.kind,
                            &match source {
                                admission::SourceLoop::Countdown(id) => vec![*id],
                                admission::SourceLoop::Scans => {
                                    let plan = prepared.plan();
                                    plan.iterations().iter().enumerate().filter_map(|(id, it)| {
                                    (matches!(it, mech_engine::native_artifact::NativeControlLoop::Tail(_))
                                      && self.flow.reachable[it.as_ref().header() as usize]).then_some(id as u32)
                                }).collect()
                                }
                                _ => Vec::new(),
                            },
                            matches!(source, admission::SourceLoop::Scans),
                        )?,
                    ))
                }
                Some(admission::SourceLoop::FixedByteTables(entry)) => {
                    Some(CheckedLoop::FixedByteTables(entry.sites.clone()))
                }
                Some(admission::SourceLoop::Production(entry)) => {
                    let plan = prepared.plan();
                    let publication = entry.publication()
                        .ok_or_else(|| invalid("production source lacks its public row binding"))?;
                    if !matches!(plan.outputs(), [result] if result.value() == publication.value)
                        || !self.flow.complete.get(publication.at as usize).copied().unwrap_or(false)
                    {
                        return Err(invalid("prepared production return changed the certified row"));
                    }
                    let mut sites = match &entry.source {
                        production_entry::Source::Scan(scan) => Some(scan.sites(actions, plan, layout)?),
                        production_entry::Source::Writer(writer) => Some(writer.sites(actions, prepared.plan())?),
                        production_entry::Source::Join(..) => None,
                    };
                    if let Some(sites) = &mut sites {
                        for span in entry.spans() {
                            span.verify_recipe(actions)?;
                            sites.spans.insert(span.site);
                        }
                    }
                    Some(CheckedLoop::Production(entry.clone(), sites))
                }
                None => None,
            };
        }
        let sites = self.loop_plan.as_ref().and_then(CheckedLoop::sites);
        if let Some(sites) = sites.filter(|sites| !sites.is_fixed() && !sites.is_production()) {
            self.admission.append_sites = sites.mutations.clone();
        }
        Ok(sites.cloned())
    }

    pub(super) fn production_marks(&self) -> Option<production_marks::RowJoinMarks> {
        let Some(CheckedLoop::Production(entry, _)) = &self.loop_plan else { return None };
        let production_entry::Source::Join(join, publication) = &entry.source else { return None };
        Some(production_marks::RowJoinMarks::new(
            join.result.row.at,
            publication.returned.at,
        ))
    }

    pub(super) fn production_publication(&self) -> Option<usize> {
        let Some(CheckedLoop::Production(entry, _)) = &self.loop_plan else { return None };
        Some(entry.publication()?.at as usize)
    }
    pub(super) fn emission(
        &mut self,
    ) -> (
        &mut Option<Root>,
        &super::flow::Flow,
        Option<&collection_forest::CollectionForest>,
    ) {
        let forest = match &self.loop_plan {
            Some(CheckedLoop::Composition(forest)) => Some(forest),
            _ => None,
        };
        (&mut self.root, &self.flow, forest)
    }
    pub(super) fn striped_index(&self) -> Option<nested_table::StripedIndexProof> {
        if self.capacity_aware && let Some(CheckedLoop::Production(source, _)) = &self.loop_plan {
            return source.striped_index();
        }
        None
    }

    pub(super) fn prepared_scan(&self) -> Option<&nested_table::PreparedScan> {
        if self.capacity_aware && let Some(CheckedLoop::Production(source, _)) = &self.loop_plan {
            return source.prepared_scan();
        }
        None
    }

    pub(super) fn history_packets(&self) -> std::collections::BTreeMap<u32, (usize, crate::native_artifact::compact_runtime::HistoryLayout)> {
        if self.capacity_aware && let Some(CheckedLoop::Production(source, _)) = &self.loop_plan {
            return source.history_packets();
        }
        Default::default()
    }

    pub fn prepare_contract(
        &mut self,
        m: &mut PreparedObject,
        plan: &Plan,
        mut observation: Option<&mut serde_json::Value>,
    ) -> Result<PendingContract, NativeCompileError> {
        let root = self
            .root
            .take()
            .ok_or_else(|| invalid("missing typed compact root"))?;
        let a = &mut self.admission;
        if root.ports.len() != a.inputs.len() || root.output_words as u64 != a.output.kind.words() {
            return Err(invalid("compact public and physical ports disagree"));
        }
        let mut next = 0;
        for ((port, input), &(value, off, width)) in
            a.inputs.iter_mut().zip(plan.inputs()).zip(&root.ports)
        {
            if value != input.value().get() || width as u64 != port.kind.words() || off != next {
                return Err(invalid(
                    "compact semantic input does not match physical packet",
                ));
            }
            port.word_offset = off as u64;
            next = next
                .checked_add(width)
                .ok_or_else(|| invalid("compact packet overflow"))?;
        }
        if next != root.input_words || root.heap_abi != a.owns_backing() {
            return Err(invalid("unsupported selected root ABI"));
        }
        let production = matches!(&self.loop_plan, Some(CheckedLoop::Production(..)));
        let entry = adapter::define(m, &root, &a.inputs, self.capacity_aware, production)?;
        let n = a.inputs.len() as u64;
        let projection = if self.capacity_aware && production {
            root.projection
                .as_ref()
                .map(|appends| appends.project(m))
                .transpose()?
                .flatten()
        } else {
            None
        };
        let (mut r, production_work) = if let Some(CheckedLoop::Production(source, _)) = &mut self.loop_plan {
            let mut selected = m.production_totals(
                entry, &root, source, self.capacity_aware, observation.as_deref_mut(),
            )?;
            if let Some((function, _)) = projection {
                // The pure append projection may also execute before fallback.
                // Charge it on every route, including all source and destination
                // byte touches of the bounded host copy. No calls or loads in
                // the projection itself are needed to inspect the input bytes.
                let cost = m.resource_totals(function, &Default::default(), None, None)?;
                let copy = 2 * super::super::compact_invocation::TERMINAL_CAPACITY as u64;
                selected.fixed = resources::add(selected.fixed, resources::add(cost.work, copy)?)?;
                selected.calls.merge(cost.calls)?;
            }
            let work = source.dag.encode(selected.dynamic, selected.fixed, n, a.uses_heap())
                .ok_or_else(|| invalid("selected production work exceeds contract limits"))?;
            (resources::Totals { calls: selected.calls, ..Default::default() }, Some(work))
        } else {
            let totals = m.resource_totals(
                entry, &a.append_sites, self.loop_plan.as_ref().and_then(CheckedLoop::sites),
                observation.as_deref_mut(),
            )?;
            (totals, None)
        };
        let evaluator = match &production_work {
            Some((fixed, records)) if self.capacity_aware => {
                Some(work_function::define(m, *fixed, records, &mut r.calls)?)
            }
            _ => None,
        };
        let loop_plan = self.loop_plan.as_ref();
        let version = match loop_plan {
            Some(CheckedLoop::Tail(b)) if b.prefix_port.is_some() => 3,
            Some(CheckedLoop::Tail(_)) => 2,
            Some(CheckedLoop::Collection(c)) if c.sites.typed_width().is_some() => 5,
            Some(CheckedLoop::Collection(_)) => 4,
            Some(CheckedLoop::Composition(forest)) if forest.is_scan_composition() => 8,
            Some(CheckedLoop::Composition(forest)) if !forest.countdowns().is_empty() => 7,
            Some(CheckedLoop::Composition(_)) => 6,
            Some(CheckedLoop::Production(..)) => 9,
            Some(CheckedLoop::FixedByteTables(_)) | None => contract::VERSION,
        };
        let format = contract::Format::for_version(version)
            .ok_or_else(|| invalid("unsupported compact contract version"))?;
        let policy = format.policy;
        let target = host_target_tag().ok_or(NativeCompileError::UnsupportedHost)?;
        let mut bytes = Vec::new();
        bytes.extend(format.magic);
        bytes.extend(version.to_le_bytes());
        bytes.extend(target);
        let fingerprint = if self.capacity_aware {
            invocation_abi::fingerprint_for(
                target,
                policy,
                2,
                invocation_abi::LIBRARY_OWNER_RECORDS,
            )
        } else {
            invocation_abi::fingerprint(target, policy)
        };
        bytes.extend(fingerprint);
        let fixed = if let Some((fixed, _)) = &production_work {
            *fixed
        } else {
            let overhead = contract::wrapper_work(n, a.uses_heap())
                .ok_or_else(|| invalid("wrapper work overflow"))?;
            let allowance = match loop_plan {
                Some(CheckedLoop::Composition(forest)) => forest.allowance(),
                _ => 0,
            };
            resources::add(resources::add(overhead, allowance)?, r.work)?
        };
        for word in [
            contract::BASELINE,
            policy,
            u64::from(a.uses_heap()),
            n,
            next as u64,
            a.output.kind.words(),
        ] {
            bytes.extend(word.to_le_bytes())
        }
        let stack = bytes.len();
        bytes.extend(0u64.to_le_bytes());
        bytes.extend(fixed.to_le_bytes());
        bytes.extend((a.append_sites.len() as u64).to_le_bytes());
        let code = bytes.len();
        bytes.extend(0u64.to_le_bytes());
        if let Some(CheckedLoop::Tail(b)) = loop_plan {
            let proof = &b.proof;
            bytes.extend((proof.input_port as u64).to_le_bytes());
            if let Some(prefix) = b.prefix_port {
                bytes.extend((prefix as u64).to_le_bytes());
            }
            bytes.extend(proof.chunk.to_le_bytes());
            if b.prefix_port.is_some() {
                bytes.extend(b.outside_growth.to_le_bytes());
            }
            for word in [b.growth, r.work, r.prefixes, r.spans] {
                bytes.extend(word.to_le_bytes())
            }
            if let Some(report) = observation.as_deref_mut() {
                report["clipped_progress"] = serde_json::json!({
                    "iteration": proof.iteration, "header": proof.header, "latch": proof.latch,
                    "exit": proof.exit, "cursor_field": proof.cursor_field, "guard": proof.guard,
                    "length_input": proof.input_port, "span_sites": proof.spans,
                    "K": proof.chunk, "G": b.growth, "F": r.work, "Cp": r.prefixes, "Cs": r.spans
                });
                if let Some(prefix) = b.prefix_port {
                    let facts = &mut report["clipped_progress"];
                    facts["prefix_input"] = prefix.into();
                    facts["B"] = b.outside_growth.into();
                }
            }
        }
        if let Some(CheckedLoop::Collection(collection)) = loop_plan {
            let extent = collection.extent.words();
            for word in extent.into_iter().chain([r.work, r.prefixes]) {
                bytes.extend(word.to_le_bytes());
            }
            if let Some(report) = observation.as_deref_mut() {
                let cursor = collection.source.cursor;
                let builder = &plan.collections()[collection.source.collection as usize];
                report["collection_progress"] = serde_json::json!({
                    "iteration":cursor.iteration, "collection":collection.source.collection,
                    "initialize":cursor.initialize, "header":cursor.header, "element":cursor.body,
                    "latch":cursor.latch, "exit":cursor.exit, "begin":builder.begin(),
                    "push":builder.push(), "finish":builder.finish(),
                    "extent":extent, "F":r.work, "Cp":r.prefixes, "Cs":r.spans,
                });
                if let Some(width) = collection.sites.typed_width() {
                    use crate::native_artifact::program::compact_invocation::collection_work::Extent;
                    let (source, source_bytes) = match collection.extent {
                        Extent::Row(port) => {
                            let kind = a.inputs[port].kind;
                            (
                                format!("{kind:?}"),
                                kind.element_bytes().expect("certified row"),
                            )
                        }
                        Extent::Range { .. } => ("U64 range".into(), 8),
                    };
                    let facts = &mut report["collection_progress"];
                    facts["source_element_kind"] = source.into();
                    facts["source_element_bytes"] = source_bytes.into();
                    facts["result_element_kind"] =
                        format!("{:?}", collection.source.element).into();
                    facts["result_element_bytes"] = width.into();
                }
            }
        }
        if let Some(CheckedLoop::Composition(forest)) = loop_plan {
            bytes.extend(forest.records(r.work, &r.builder_copies, observation));
        }
        if let Some((_, records)) = production_work {
            bytes.extend(records);
        }
        if format.port_offset(&bytes) != Some(bytes.len()) {
            return Err(invalid("compact work records differ from the port offset"));
        }
        for &CompactPort {
            kind,
            word_offset,
            shape,
        } in a.inputs.iter().chain([&a.output])
        {
            let dims = shape.map_or([0; 5], |s| {
                [
                    s.row_min,
                    s.row_max,
                    s.column_min,
                    s.column_max,
                    s.equal_extents as u64,
                ]
            });
            for word in [kind as u64, word_offset].into_iter().chain(dims) {
                bytes.extend(word.to_le_bytes())
            }
        }
        // Record every root before the object builder chooses the final
        // layout. No contract is published until that layout is measured.
        let record = adapter::reserve_record(
            m, bytes.len(), entry, self.capacity_aware, evaluator, projection,
        )?;
        m.export_record(record.public, &self.symbol, r.calls);
        Ok(PendingContract {
            bytes,
            stack,
            code,
            record,
            capacity_aware: self.capacity_aware,
        })
    }
}

pub(in crate::native_artifact::program) struct PendingContract {
    bytes: Vec<u8>,
    stack: usize,
    code: usize,
    pub(super) record: adapter::Record,
    capacity_aware: bool,
}

impl PendingContract {
    pub fn bind(
        mut self,
        product: &mut cranelift_object::ObjectProduct,
        usage: super::super::NativeCodeFootprint,
        observation: Option<&mut serde_json::Value>,
    ) -> Result<Vec<u8>, NativeCompileError> {
        self.bytes[self.stack..self.stack + 8].copy_from_slice(&usage.stack_bytes.to_le_bytes());
        self.bytes[self.code..self.code + 8].copy_from_slice(&usage.code_bytes.to_le_bytes());
        let validated = if self.capacity_aware {
            CompactContract::parse_library(&self.bytes)
        } else {
            CompactContract::parse(&self.bytes)
        }
        .map_err(|_| invalid("inconsistent compiled compact contract"))?;
        let digest = contract::digest(&self.bytes, validated.format_version());
        self.record.bind(product, &self.bytes, &digest)?;
        if let Some(report) = observation {
            let costs = if report.get("production_selected").is_some() {
                &mut report["production_selected"]
            } else {
                report
            };
            costs["stack"] = usage.stack_bytes.into();
            costs["code"] = usage.code_bytes.into();
        }
        Ok(self.bytes)
    }
}
