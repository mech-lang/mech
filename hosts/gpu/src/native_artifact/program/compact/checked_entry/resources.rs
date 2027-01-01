use super::super::{
    array_growth::RegisterBacking,
    inlining::module_callee,
    release_stubs::{
        FRAME_ALLOCATION_INSTRUCTIONS, FRAME_RELEASE_INSTRUCTIONS, FRAME_WRITABLE_INSTRUCTIONS,
        FrameRelays,
    },
};
use super::production_reads::{
    MatrixWordWork, ObservedPackRead, ObservedRead, PackAccess, PackElimination, ReadControl,
    SourceRead, verify_matrix_word,
};
use super::{
    invalid,
    production_operands::Operand,
    production_retirement::{OwnerObservation, Retirement},
    production_scalar_stores::{ScalarStores, StoreObservations},
    production_spans::{ObservedSpan, ObservedWritable, OwnerObservations, OwnerTransfer, SpanOwners, WritableSpan},
    production_values::{Publication, RetirementLoad},
    provenance::{FixedCycle, LoopSites, Origin},
    selected_loop,
};
use crate::native_artifact::{NativeCompileError as Error, compiler::compiled_stack_bytes};
use cranelift_codegen::{
    Context,
    flowgraph::ControlFlowGraph,
    ir::{self, Block, InstructionData, Opcode},
    isa::CallConv,
};
use cranelift_module::{
    FuncId, Linkage, Module, ModuleDeclarations, ModuleReloc, ModuleRelocTarget,
};
use std::collections::{BTreeMap, BTreeSet};

/// Byte publication carries facts about precisely the retained function. Raw
/// definitions without accompanying facts remain unavailable to checked callers.
pub(in crate::native_artifact) trait ResourceModule: Module {
    /// Define the selected body with its own witnesses. Checked modules
    /// summarize it once, after selection, against the retained relocations.
    fn define_selected(
        &mut self,
        id: FuncId,
        context: &mut Context,
        control: &mut cranelift_codegen::control::ControlPlane,
        _bindings: SelectedBindings<'_>,
    ) -> cranelift_module::ModuleResult<()> {
        self.define_function_with_control_plane(id, context, control)
    }

    fn checked_resources(&self) -> bool {
        false
    }
    fn published_summary(&mut self, _id: FuncId, _summary: Result<FunctionFacts, Error>) {}
    /// A precompiled definition must carry its own verified frame through replay.
    fn published_frame(&mut self, _id: FuncId, _frame: Result<u64, Error>) {}
    fn published_activation(
        &mut self,
        _id: FuncId,
        _activation: crate::native_artifact::program::footprint::Activation,
    ) -> Result<(), Error> { Ok(()) }
    fn prepare_production_scopes(&mut self) {}
    fn bind_production_sites(&mut self, _sites: &super::provenance::LoopSites) {}
    fn production_sites(&self) -> Option<&std::sync::Arc<super::provenance::LoopSites>> {
        None
    }
    fn tracks_production_scopes(&self) -> bool {
        false
    }
}
impl ResourceModule for cranelift_object::ObjectModule {}
impl ResourceModule for cranelift_jit::JITModule {}

#[derive(Clone)]
pub(in crate::native_artifact) struct FunctionFacts {
    cycles: Vec<selected_loop::Cycle>,
    loop_headers: BTreeMap<u32, usize>,
    pub(in crate::native_artifact::program::compact) frame: u64,
    instructions: u64,
    // Reverse topological order, with control edges always pointing backward.
    blocks: Vec<BlockFacts>,
    unmodeled_effect: Option<(u32, Opcode)>,
    memory: BTreeMap<usize, Vec<MemoryFact>>,
    production: ProductionOperands,
}
impl FunctionFacts {
    pub(in crate::native_artifact::program::compact) fn has_complete_inline_effects(&self) -> bool {
        self.unmodeled_effect.is_none()
    }

    pub(in crate::native_artifact::program::compact) fn can_inline_in_production(&self) -> bool {
        // The native inliner carries loop identities. Other selected effect
        // witnesses stay with their original body and caller packet.
        self.has_complete_inline_effects()
            && self.production.dot_body_work.is_none()
            && self.memory.is_empty()
            && self.production.pruned_loops.is_empty()
            && self.cycles.iter().all(|cycle| cycle.additional_latches.is_empty())
            && self.blocks.iter().all(|block| block.calls.is_empty())
    }

    pub(in crate::native_artifact::program::compact) fn certify_register_backing(&mut self, mode: RegisterBacking) {
        self.production.register_backing = Some(mode);
    }

    pub(in crate::native_artifact::program::compact) fn inlining_loops(
        &self,
    ) -> impl Iterator<Item = (u32, Block, Block)> + '_ {
        self.cycles.iter().flat_map(move |cycle| {
            std::iter::once(cycle.latch).chain(cycle.additional_latches.iter().copied())
                .map(move |latch| (self.source_scope(cycle.id), cycle.header, latch))
        })
    }

    fn source_scope(&self, scope: u32) -> u32 {
        self.production.scope_origins.get(&scope).copied().unwrap_or(scope)
    }
}

#[derive(Clone)]
struct BlockFacts {
    instructions: u64,
    scope: Option<u32>,
    calls: Vec<Call>,
    successors: Vec<usize>,
}
const MEMORY_MARK: u32 = super::production_marks::MASK;



#[derive(Clone, Default)]
struct ProductionOperands {
    calls: BTreeMap<u32, Vec<(FuncId, Vec<Option<Operand>>)>>,
    stack_writes: Vec<(ir::StackSlot, i32, ir::Type, Option<Operand>)>,
    stack_slots: BTreeMap<ir::StackSlot, (u32, u8)>,
    allocation_owner_packets: BTreeSet<u32>,
    guarded_allocation_refs: BTreeSet<u32>,
    prior_allocation_counts: BTreeMap<u32, u64>,
    spans: BTreeMap<u32, (u8, [Operand; 3])>,
    span_owner_moves: BTreeMap<u32, OwnerTransfer>,
    scalar_stores: BTreeMap<u32, Vec<u32>>,
    private_stores: BTreeMap<u32, Vec<u32>>,
    retirements: BTreeMap<u32, (Option<u32>, super::production_retirement::SelectedRetirement)>,
    owner_accesses: BTreeMap<u32, Option<u32>>,
    span_unique_reads: BTreeSet<u32>,
    span_writables: BTreeMap<u32, (production::Helper, u8, bool)>,
    shared_writables: BTreeMap<u32, RegisterBacking>,
    register_backing: Option<RegisterBacking>,
    pruned_writables: BTreeSet<u32>,
    public_values_verified: bool,
    public_retirement: Option<RetirementLoad>,
    indexed_reads: BTreeMap<u32, SourceRead>,
    pruned_reads: BTreeSet<u32>,
    forwarded_reads: BTreeSet<u32>,
    pruned_continuations: BTreeSet<(FuncId, u32)>,
    packed_reads: BTreeMap<u32, PackedReadFact>,
    eliminated_packs: BTreeMap<u32, (PackElimination, PackedReadFact)>,
    allocation_counts: BTreeMap<u32, Operand>,
    frame_relays: BTreeMap<u32, (FuncId, u64)>,
    fixed_replays: BTreeMap<u32, (FuncId, u8)>,
    history_fills: BTreeMap<u32, FuncId>,
    history_launch: Option<production_history_call::Launch>,
    striped_index: Option<(u32, u32, [FuncId; 2], i64)>,
    index_epoch_instructions: Option<u64>,
    history_leaf: bool,
    query_leaf: bool,
    prepared_calls: BTreeMap<u32, (u32, super::super::prepared_matches::Use)>,
    scope_origins: BTreeMap<u32, u32>,
    pruned_loops: BTreeSet<u32>,
    matrix_word_work: Option<[MatrixWordWork; 3]>,
    phase_packet: Option<[u32; 2]>,
    capacity_packet: bool,
    histogram_calls: BTreeMap<u32, (FuncId, u32)>,
    gap_sorts: BTreeMap<u32, u32>,
    fused_phase_stores: BTreeMap<u32, [u32; 2]>,
    dot_calls: BTreeMap<u32, (u32, u64)>,
    dot_body_work: Option<u64>,
}

#[derive(Clone)]
struct PackedReadFact {
    scope: Option<u32>,
    width: u8,
    matrix: Option<FuncId>,
    members: Vec<u32>,
    continuation: u32,
}

impl PackedReadFact {
    fn from_access(read: &ObservedPackRead, access: PackAccess) -> Self {
        Self {
            scope: read.source.scope,
            width: access.width,
            matrix: access.matrix.map(|arm| FuncId::from_u32(arm.target)),
            members: read.source.members.iter().map(|member| member.site).collect(),
            continuation: read.source.next,
        }
    }
}

impl ProductionOperands {
    fn stack_access(
        &mut self, function: &ir::Function, cfg: &std::cell::OnceCell<ControlFlowGraph>, inst: ir::Inst,
    ) -> Result<bool, Error> {
        let args = function.dfg.inst_args(inst);
        let (slot, offset, written) = match function.dfg.insts[inst] {
            InstructionData::StackStore { stack_slot, offset, arg, .. } => {
                (stack_slot, i32::from(offset), Some(arg))
            }
            InstructionData::Load { offset, .. } | InstructionData::Store { offset, .. } => {
                let store = function.dfg.insts[inst].opcode().can_store();
                let Some(Operand::LocalAddress(slot, base)) = Operand::selected_cached(function, cfg, args[usize::from(store)]) else {
                    return Ok(false);
                };
                let offset = base.checked_add(offset.into()).ok_or_else(|| invalid("selected stack offset overflow"))?;
                (slot, offset, store.then(|| args[0]))
            }
            _ => return Ok(false),
        };
        let ty = function.dfg.ctrl_typevar(inst);
        let end = u32::try_from(offset).ok().and_then(|offset| offset.checked_add(ty.bytes()));
        if end.is_none_or(|end| end > function.sized_stack_slots[slot].size) {
            return Err(invalid("selected production access exceeds the private stack slot"));
        }
        if let Some(value) = written {
            self.stack_writes.push((slot, offset, ty, Operand::selected_cached(function, cfg, value)));
        }
        Ok(true)
    }
}

#[path = "production_owner_operands.rs"]
pub(super) mod production_owner_operands;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(in crate::native_artifact::program::compact) struct MemoryShape {
    pub opcode: Opcode,
    pub value_type: ir::Type,
    pub bytes: u8,
    pub offset: i32,
    pub flags: ir::MemFlags,
}

#[derive(Clone)]
struct MemoryFact {
    marker: u32,
    shape: MemoryShape,
    phase_scope: Option<Option<u32>>,
    address: Option<Operand>,
    stored: Option<Operand>,
}

impl MemoryFact {
    fn selected(
        f: &ir::Function, cfg: &std::cell::OnceCell<ControlFlowGraph>, inst: ir::Inst, marker: u32,
    ) -> Option<Self> {
        let data = &f.dfg.insts[inst];
        let (opcode, offset, flags) = match *data {
            InstructionData::Load { opcode, offset, flags, .. }
            | InstructionData::Store { opcode, offset, flags, .. } => (opcode, offset, flags),
            _ => return None,
        };
        let value_type = f.dfg.ctrl_typevar(inst);
        let bytes = match opcode {
            Opcode::Load | Opcode::Store if value_type.is_int() => value_type.bytes(),
            Opcode::Load | Opcode::Store
                if value_type.is_vector() && value_type.bytes() == 16
                    && super::production_marks::is_grouped_access(marker) => 16,
            Opcode::Uload8 | Opcode::Sload8 | Opcode::Istore8 => 1,
            Opcode::Uload16 | Opcode::Sload16 | Opcode::Istore16 => 2,
            Opcode::Uload32 | Opcode::Sload32 | Opcode::Istore32 => 4,
            _ => return None,
        };
        if !matches!(bytes, 1 | 2 | 4 | 8 | 16) {
            return None;
        }
        let args = f.dfg.inst_args(inst);
        let store = opcode.can_store();
        let address = Operand::selected_cached(f, cfg, args[usize::from(store)]);
        let stored = store.then(|| Operand::selected_cached(f, cfg, args[0])).flatten();
        Some(Self {
            marker,
            shape: MemoryShape { opcode, value_type, bytes: bytes as u8, offset: offset.into(), flags },
            phase_scope: None,
            address,
            stored,
        })
    }
}

#[derive(Clone, Copy)]
struct Call {
    callee: FuncId,
    source: u32,
    nonzeroing_width: Option<i64>,
    allocation_width: Option<i64>,
    allocation_zeroed: Option<i64>,
    consuming_width: Option<i64>,
    writable_width: Option<i64>,
    third_argument: Option<i64>,
    packed_layout: Option<i64>,
    zero_capacity: bool,
    no_span: bool,
    capacity_packet: bool,
}

impl Call {
    fn from_literals(callee: FuncId, source: u32, literal: impl Fn(usize) -> Option<i64>) -> Self {
        let geometry = |stride, align| literal(stride).filter(|&s| literal(align) == Some(s));
        let allocation_width = geometry(2, 3);
        let allocation_zeroed = literal(4);
        let third_argument = literal(2);
        Self {
            callee,
            source,
            // Allocate/backing take heap, capacity, stride, alignment, zero.
            nonzeroing_width: allocation_width.filter(|_| allocation_zeroed == Some(0)),
            allocation_width,
            allocation_zeroed,
            // Writable takes the source packet before consume and minimum.
            consuming_width: geometry(4, 5).filter(|_| third_argument == Some(1)),
            writable_width: geometry(4, 5),
            third_argument,
            // Packed scalar writable helpers share the layout word.
            packed_layout: literal(6),
            zero_capacity: literal(1) == Some(0),
            no_span: literal(6) == Some(0),
            capacity_packet: false,
        }
    }
}

// Only the emitter of one admitted U8 append may attach this mark. Ordinary
// diagnostic source locations cannot certify a variable-width copy.
const APPEND_MARK: u32 = 1 << 31;
pub(in crate::native_artifact::program::compact) fn append_location(
    site: usize,
) -> Result<ir::SourceLoc, Error> {
    let site = u32::try_from(site)
        .ok()
        .filter(|n| *n < APPEND_MARK - 1)
        .ok_or_else(|| invalid("append site cannot be represented"))?;
    Ok(ir::SourceLoc::new(APPEND_MARK | site))
}
#[path = "production_fixed_replay.rs"]
mod fixed_replay;
#[path = "production_history_call.rs"]
mod production_history_call;

fn defined_unsigned_division(
    f: &ir::Function,
    cfg: &ControlFlowGraph,
    inst: ir::Inst,
) -> bool {
    let InstructionData::Binary { opcode: Opcode::Udiv | Opcode::Urem, args: [_, divisor] } =
        f.dfg.insts[inst] else { return false };
    super::super::super::codegen::cfg_cleanup::exact_integer(f, divisor)
        .is_some_and(|divisor| divisor != 0)
        || f.layout.inst_block(inst).is_some_and(|block| {
            production_owner_operands::publication_guard(f, cfg, block, divisor, true).is_some()
        })
}

fn literal(f: &ir::Function, v: ir::Value) -> Option<i64> {
    let ir::ValueDef::Result(inst, 0) = f.dfg.value_def(f.dfg.resolve_aliases(v)) else {
        return None;
    };
    match f.dfg.insts[inst] {
        InstructionData::UnaryImm {
            opcode: Opcode::Iconst,
            imm,
        } => Some(imm.bits()),
        _ => None,
    }
}
pub(in crate::native_artifact::program::compact) fn summarize_matrix_word(
    context: &Context,
) -> Result<FunctionFacts, Error> {
    let code = context.compiled_code()
        .ok_or_else(|| invalid("missing selected matrix word code"))?;
    if !code.buffer.relocs().is_empty() {
        return Err(invalid("selected matrix word unexpectedly needs a relocation"));
    }
    let [Some(two), Some(four), Some(eight)] =
        [2, 4, 8].map(|width| verify_matrix_word(&context.func, width))
    else {
        return Err(invalid("selected matrix word changed its byte addresses or pair visits"));
    };
    Ok(FunctionFacts {
        cycles: Vec::new(),
        loop_headers: BTreeMap::new(),
        frame: compiled_stack_bytes(&code.buffer)?,
        instructions: eight.instruction_bound,
        blocks: Vec::new(),
        unmodeled_effect: None,
        memory: BTreeMap::new(),
        production: ProductionOperands {
            matrix_word_work: Some([two, four, eight]),
            ..ProductionOperands::default()
        },
    })
}

pub(in crate::native_artifact::program::compact) fn summarize_dot(
    context: &Context, dot_body_work: u64,
) -> Result<FunctionFacts, Error> {
    let code = context.compiled_code().ok_or_else(|| invalid("missing selected dot product code"))?;
    if !code.buffer.relocs().is_empty() {
        return Err(invalid("selected dot product has an unexpected relocation"));
    }
    Ok(FunctionFacts {
        cycles: Vec::new(),
        loop_headers: BTreeMap::new(),
        frame: compiled_stack_bytes(&code.buffer)?,
        instructions: dot_body_work,
        blocks: Vec::new(),
        unmodeled_effect: None,
        memory: BTreeMap::new(),
        production: ProductionOperands { dot_body_work: Some(dot_body_work), ..ProductionOperands::default() },
    })
}

pub(in crate::native_artifact::program::compact) fn summarize_index_epoch(
    context: &Context,
) -> Result<FunctionFacts, Error> {
    let code = context.compiled_code().ok_or_else(|| invalid("missing selected index epoch"))?;
    // These local AArch64 callbacks emit a forward group loop followed
    // by its scalar remainder. No helper can add effects or loop visits.
    if !code.buffer.relocs().is_empty()
        || context.func.layout.blocks().flat_map(|b| context.func.layout.block_insts(b))
            .any(|inst| context.func.dfg.insts[inst].opcode().is_call())
    {
        return Err(invalid("selected index epoch unexpectedly calls another body"));
    }
    let frame = compiled_stack_bytes(&code.buffer)?;
    if frame > 4096 {
        return Err(invalid("selected index epoch exceeds its private worker frame"));
    }
    let instructions = u64::from(code.code_info().total_size).div_ceil(4);
    Ok(FunctionFacts {
        cycles: Vec::new(),
        loop_headers: BTreeMap::new(),
        frame,
        instructions,
        blocks: Vec::new(),
        unmodeled_effect: None,
        memory: BTreeMap::new(),
        production: ProductionOperands {
            index_epoch_instructions: Some(instructions),
            ..ProductionOperands::default()
        },
    })
}

pub(in crate::native_artifact) fn summarize(
    context: &Context,
    id: FuncId,
    relocs: &[ModuleReloc],
) -> Result<FunctionFacts, Error> {
    summarize_with_bindings(context, id, relocs, SelectedBindings::default(), None)
}

/// Physical control anchors from the ordinary outlined emitter. They belong to
/// the same source region as the subsequently validated selected cycles.
#[derive(Clone, Copy)]
pub(in crate::native_artifact) struct LoopAnchor {
    pub source: u32,
    pub header: ir::Block,
    pub latch: ir::Inst,
    pub segment: bool,
    pub fixed_visits: Option<FixedLoop>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::native_artifact) enum FixedLoop {
    /// Bounded spelling of one source loop.
    Variant(u64),
    /// A finite check performed before the source loop begins.
    Admission(u64),
}

impl FixedLoop {
    pub(super) fn visits(self) -> u64 {
        match self {
            Self::Variant(visits) | Self::Admission(visits) => visits,
        }
    }

    pub(super) fn admission(self) -> bool {
        matches!(self, Self::Admission(_))
    }
}

pub(in crate::native_artifact::program::compact) type ContinuationArguments =
    BTreeMap<ir::Inst, (FuncId, u32, Vec<usize>)>;
pub(in crate::native_artifact::program::compact) type ContinuationBodies =
    BTreeMap<(FuncId, u32), Result<FunctionFacts, Error>>;

/// The exact source count can survive selection even when the selected SSA
/// form no longer reconstructs its arithmetic from the consumer alone.
pub(in crate::native_artifact::program::compact) struct AllocationCount {
    pub observation: usize,
    lowered: Option<Operand>,
}

impl AllocationCount {
    pub fn observe(context: &mut Context, call: ir::Inst, value: ir::Value) -> Self {
        let lowered = Operand::selected(&context.func, value);
        let observation = context.observe_operand(call, 1, value);
        Self { observation, lowered }
    }
}

#[derive(Default)]
pub(in crate::native_artifact::program::compact) struct MarkedLatches(BTreeMap<u32, Vec<ir::Inst>>);

impl MarkedLatches {
    pub fn observe(context: &mut Context, sites: &super::provenance::LoopSites) -> Self {
        use super::provenance::{LATCH, SITE_MASK};
        let f = &context.func;
        let marked = f.layout.blocks().filter_map(|block| {
            let at = f.layout.last_inst(block)?;
            let marker = f.srcloc(at).bits();
            let scope = marker & SITE_MASK;
            (marker & !SITE_MASK == LATCH
                && f.dfg.insts[at].opcode() == ir::Opcode::Jump
                && sites.production_header(scope).is_some()).then_some((scope, at))
        }).collect::<Vec<_>>();
        let mut latches = BTreeMap::<_, Vec<_>>::new();
        for (scope, latch) in marked {
            latches.entry(scope).or_default().push(latch);
            context.observe_pruning(latch);
        }
        Self(latches)
    }

    fn pruned<'a>(&'a self, context: &'a Context) -> impl Iterator<Item = u32> + 'a {
        self.0.iter().filter_map(|(&scope, latches)| {
            latches.iter().all(|&at| context.was_pruned_unreachable(at)).then_some(scope)
        })
    }
}

#[derive(Default)]
pub(in crate::native_artifact) struct SelectedBindings<'a> {
    pub(in super::super) outlines: &'a [LoopAnchor],
    pub(in super::super) marked_latches: Option<&'a MarkedLatches>,
    pub(in super::super) spans: &'a [ObservedSpan],
    pub(in super::super) retirements: &'a [Retirement<OwnerObservation>],
    pub(in super::super) owner_accesses: &'a [super::production_owner_access::OwnerAccess<usize>],
    pub(in super::super) scalar_owners: &'a [SpanOwners<OwnerObservations>],
    pub(in super::super) scalar_stores: &'a [ScalarStores<StoreObservations>],
    pub(in super::super) writables: &'a [WritableSpan<ObservedWritable>],
    pub(in super::super) continuation_arguments: Option<&'a ContinuationArguments>,
    pub(in super::super) prepared_matches: &'a [super::super::prepared_matches::ObservedAccess],
    pub(in super::super) moved_effects: Option<&'a BTreeSet<ir::Inst>>,
    pub(in super::super) reads: &'a [ObservedRead],
    pub(in super::super) packed_reads: &'a [ObservedPackRead],
    pub(in super::super) allocation_counts: Option<&'a BTreeMap<ir::Inst, AllocationCount>>,
    pub(in super::super) loop_variants: bool,
    pub(in super::super) publication: Option<&'a Publication>,
    pub(in super::super) folded_adoptions: Option<&'a BTreeMap<ir::Inst, super::super::owner_counts::FoldedAdoption>>,
    pub(in super::super) frame_relays: Option<&'a FrameRelays>,
    pub(in super::super) dot_calls: &'a [super::super::widening_reduction::BoundDotCall],
    pub(in super::super) phase_packet: Option<&'a PhasePacket>,
    pub(in super::super) capacity_packet: Option<ir::Inst>,
    pub(in super::super) histogram_calls: &'a [HistogramCall],
    pub(in super::super) gap_sort: Option<&'a GapSortCall>,
    pub(in super::super) phase_accesses: &'a [PhaseAccess],
}

pub(in crate::native_artifact::program::compact) fn summarize_with_bindings(
    context: &Context,
    id: FuncId,
    relocs: &[ModuleReloc],
    bindings: SelectedBindings<'_>,
    declarations: Option<&ModuleDeclarations>,
) -> Result<FunctionFacts, Error> {
    let SelectedBindings {
        outlines, marked_latches, spans: span_bindings, retirements, owner_accesses, scalar_owners, scalar_stores, writables, continuation_arguments, prepared_matches, moved_effects, reads, packed_reads, allocation_counts, loop_variants, publication, folded_adoptions, frame_relays, dot_calls, phase_packet, capacity_packet, histogram_calls, gap_sort, phase_accesses,
    } = bindings;
    let f = &context.func;
    let mut match_accesses = BTreeMap::new();
    for access in prepared_matches {
        let (inst, site, kind) = access.bind(context)?;
        if match_accesses.insert(inst, (site, kind)).is_some() {
            return Err(invalid("selected prepared match effect was duplicated"));
        }
    }
    if !f.dynamic_stack_slots.is_empty() {
        return Err(invalid("dynamic generated stack"));
    }
    let code = context
        .compiled_code()
        .ok_or_else(|| invalid("missing generated code"))?;
    let frame = compiled_stack_bytes(&code.buffer)?;
    let entry = f
        .layout
        .entry_block()
        .ok_or_else(|| invalid("missing generated entry"))?;
    let frame_relays = frame_relays.map(|relays| {
        let declarations = declarations.ok_or_else(|| invalid("selected frame allocation has no declarations"))?;
        relays.bind(context, declarations)
            .ok_or_else(|| invalid("selected frame relay changed its current heap slot or ABI"))
    }).transpose()?.unwrap_or_default();
    let (pruned, retained): (Vec<_>, Vec<_>) = outlines.iter().copied().partition(|anchor| {
        f.layout.inst_block(anchor.latch).is_none() && context.was_pruned_unreachable(anchor.latch)
    });
    let selected_loop::Selected { order, cycles, scopes, scope_origins } =
        selected_loop::selected_with_anchors(f, entry, &retained, loop_variants).map_err(|error| {
            if !outlines.is_empty() && let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                let dir = std::path::PathBuf::from(dir);
                let anchors = outlines.iter().map(|anchor| {
                    (anchor.source, anchor.header, anchor.latch, f.layout.inst_block(anchor.latch),
                     context.was_pruned_unreachable(anchor.latch))
                }).collect::<Vec<_>>();
                let _ = std::fs::write(dir.join(format!("failed-loops-{}.clif", id.as_u32())), f.to_string());
                let _ = std::fs::write(dir.join(format!("failed-loops-{}.anchors", id.as_u32())), format!("{anchors:#?}"));
            }
            error
        })?;
    let positions: BTreeMap<_, _> = order
        .iter()
        .copied()
        .enumerate()
        .map(|(i, b)| (b, i))
        .collect();
    let mut blocks = Vec::with_capacity(order.len());
    let mut targets = BTreeSet::new();
    let mut function_addresses = BTreeSet::new();
    let mut replay_addresses = BTreeSet::new();
    let mut retained_continuations = BTreeSet::new();
    let mut instructions = 0u64;
    let mut unmodeled_effect = None;
    let mut memory = BTreeMap::<_, Vec<_>>::new();
    let mut production = ProductionOperands {
        scope_origins,
        pruned_loops: pruned.iter().map(|anchor| anchor.source)
            .chain(marked_latches.into_iter().flat_map(|marks| marks.pruned(context))).collect(),
        ..ProductionOperands::default()
    };
    let mut published = [false; 6];
    let owner_cfg = std::cell::OnceCell::new();
    let owner_counts = std::cell::OnceCell::new();
    let read_control = std::cell::OnceCell::new();
    let expected_reads: BTreeMap<_, _> = reads.iter().map(|read| (read.marker(), read)).collect();
    if expected_reads.len() != reads.len() {
        return Err(invalid("source lowering duplicated an indexed read"));
    }
    let mut expected_packs = BTreeMap::new();
    let mut matched_pack_loads = BTreeSet::new();
    let mut matched_pack_calls = BTreeSet::new();
    for read in packed_reads {
        let marker = super::production_marks::packed_read(read.source.first)
            .ok_or_else(|| invalid("packed read source marker exceeds its range"))?.bits();
        if expected_reads.contains_key(&marker) || expected_packs.contains_key(&marker)
            || production.eliminated_packs.contains_key(&marker)
        {
            return Err(invalid("selected word pack duplicated a source marker"));
        }
        if let Some(reason) = read.elimination(context, marker) {
            production.eliminated_packs.insert(marker, (reason, PackedReadFact::from_access(read, read.access)));
            continue;
        }
        let control = read_control.get_or_init(|| ReadControl::new(f));
        let access = read.bind(context, control)
            .ok_or_else(|| invalid("selected word pack changed its initialized window or alternatives"))?;
        expected_packs.insert(marker, (read, access));
    }
    let expected_spans = span_bindings.iter().map(|span| (span.marker, span)).collect::<BTreeMap<_, _>>();
    let mut expected_writables = BTreeMap::new();
    for writable in span_bindings.iter().filter_map(ObservedSpan::writable).chain(writables) {
        if expected_writables.insert(writable.marker, writable).is_some() {
            return Err(invalid("source lowering duplicated a writable row"));
        }
    }
    if expected_spans.len() != span_bindings.len() {
        return Err(invalid("source lowering duplicated a production span"));
    }
    let expected_dots = dot_calls.iter().map(|dot| (dot.instruction(), dot)).collect::<BTreeMap<_, _>>();
    let mut phase_markers = BTreeMap::new();
    let mut covered_divisions = BTreeSet::new();
    let mut pending_divisions = Vec::new();
    for effect in phase_accesses {
        covered_divisions.extend(effect.division(context)?);
        for (at, marker) in effect.bind_selected(context)? {
            let natural = f.layout.inst_block(at).and_then(|block| scopes.get(&block)).copied()
                .map(|scope| production.scope_origins.get(&scope).copied().unwrap_or(scope));
            let scope = effect.selected_scope(natural)?;
            if let Some(original) = effect.fused_stores()
                && production.fused_phase_stores.insert(marker, original).is_some_and(|before| before != original)
            {
                return Err(invalid("selected halfword store changed its source effects"));
            }
            if phase_markers.insert(at, (marker, scope)).is_some() {
                return Err(invalid("selected phase duplicated an inconsistent current row access"));
            }
        }
    }
    let packet_accesses = phase_packet.map(|packet| packet.bind(context)).transpose()?;
    if declarations.and_then(|d| d.get_function_decl(id).name.as_deref()).is_some_and(|name| name.starts_with("mech_compact_numeric_")) {
        eprintln!("compact-stage: numeric summary for {id}: packet footprint {:?}", packet_accesses.as_ref().map(|(_, footprint)| footprint));
    }
    if let Some((_, footprint)) = &packet_accesses {
        production.phase_packet = Some(*footprint);
    }
    production.capacity_packet = capacity_packet.is_some();
    let traced = order.iter().any(|&block| {
        f.layout.block_insts(block).any(|inst| {
            f.srcloc(inst).bits() & !super::provenance::SITE_MASK == MEMORY_MARK
        })
    });
    if traced {
        production.stack_slots = f.sized_stack_slots.iter()
            .map(|(slot, data)| (slot, (data.size, data.align_shift)))
            .collect();
    }
    for block in order {
        let mut calls = Vec::new();
        let mut block_instructions = 0;
        for inst in f.layout.block_insts(block) {
            block_instructions = add(block_instructions, 1)?;
            let data = &f.dfg.insts[inst];
            if (data.opcode().can_load() || data.opcode().can_store() || data.opcode().is_call())
                && production.eliminated_packs.contains_key(&f.srcloc(inst).bits())
            {
                return Err(invalid("eliminated packed read retained a selected effect"));
            }
            if data.opcode() == Opcode::StackSwitch {
                return Err(invalid("generated stack switching"));
            }
            match data {
                InstructionData::Call {
                    opcode: Opcode::Call | Opcode::ReturnCall,
                    func_ref,
                    ..
                } => {
                    let callee = module_callee(f, *func_ref)
                        .ok_or_else(|| invalid("unknown generated callable"))?;
                    let args = f.dfg.inst_args(inst);
                    let marker = if let Some(issued) = histogram_calls.iter().find(|call| call.instruction == inst) {
                        let marker = issued.bind(context, callee, args)?;
                        if production.histogram_calls.insert(marker, (callee, issued.scope)).is_some() {
                            return Err(invalid("guarded histogram duplicated its selected entry"));
                        }
                        marker
                    } else if let Some(issued) = gap_sort.filter(|sort| sort.instruction == inst) {
                        let marker = issued.bind(f, callee, args)?;
                        if production.gap_sorts.insert(marker, issued.scope).is_some() {
                            return Err(invalid("selected body duplicated its verified gap sort"));
                        }
                        marker
                    } else if let Some(&(site, kind)) = match_accesses.get(&inst) {
                        if kind == super::super::prepared_matches::Use::StripedIndex {
                            super::production_marks::striped_index_call(site)
                                .ok_or_else(|| invalid("striped index site exceeds its marker range"))?
                        } else {
                            let marker = super::production_marks::prepared_match_call(site)
                                .ok_or_else(|| invalid("prepared match site exceeds its marker range"))?;
                            if production.prepared_calls.insert(marker, (site, kind)).is_some() {
                                return Err(invalid("selected prepared match call was duplicated"));
                            }
                            marker
                        }
                    } else {
                        f.srcloc(inst).bits()
                    };
                    if let Some(&(site, super::super::prepared_matches::Use::StripedIndex)) = match_accesses.get(&inst) {
                        let declarations = declarations.ok_or_else(|| invalid("striped index lacks selected import declarations"))?;
                        let runtime = declarations.get_function_decl(callee);
                        if runtime.linkage != Linkage::Import
                            || runtime.name.as_deref() != Some(super::super::prepared_index::IMPORT)
                            || fixed_replay::direct_signature_with_results(f, runtime, inst, 9, 1).is_none()
                        {
                            return Err(invalid("striped index changed its checked import ABI"));
                        }
                        let &[_, _, _, _, _, _, epoch, seed, fill] = args else {
                            return Err(invalid("striped index lost its callback packet"));
                        };
                        let check = |word| fixed_replay::callback_with_abi(f, declarations, word, inst, 6, 0)
                            .ok_or_else(|| invalid("striped index callback escaped its checked launch"));
                        let callbacks = [check(seed)?, check(fill)?];
                        for (address, kernel) in callbacks {
                            if !replay_addresses.insert(address) {
                                return Err(invalid("striped index duplicated a callback address"));
                            }
                            targets.insert(kernel);
                        }
                        let Some(Operand::Constant(epoch)) = Operand::selected(f, epoch) else {
                            return Err(invalid("striped index lost the proved epoch width"));
                        };
                        if production.striped_index.replace((marker, site, callbacks.map(|(_, id)| id), epoch)).is_some() {
                            return Err(invalid("striped index duplicated its source activation"));
                        }
                    }
                    if let Some((target, expected_marker, expected)) =
                        continuation_arguments.and_then(|bindings| bindings.get(&inst))
                    {
                        if *target != callee || *expected_marker != marker
                            || expected.len() != args.len()
                            || !expected.iter().zip(args).all(|(&word, &actual)| {
                                context.observed_value(word).is_some_and(|value| f.dfg.try_resolve_aliases(actual) == Some(value))
                            })
                            || !retained_continuations.insert(inst)
                        {
                            if context.want_disasm {
                                let observed = expected.iter().map(|&word| context.observed_value(word)).collect::<Vec<_>>();
                                let selected = args.iter().map(|&word| f.dfg.try_resolve_aliases(word)).collect::<Vec<_>>();
                                eprintln!("compact-stage: continuation {inst} marker {marker:#x} binds {callee} {selected:?}, certified {target} {expected_marker:#x} {observed:?}");
                            }
                            return Err(invalid("selected continuation changed its exact register captures"));
                        }
                    }
                    let replay = declarations.filter(|declarations| {
                        fixed_replay::is_provider(declarations.get_function_decl(callee))
                    }).map(|declarations| {
                        fixed_replay::bind(f, declarations, callee, inst)
                            .ok_or_else(|| invalid("fixed phase replay changed its exact callback or ABI"))
                    }).transpose()?;
                    if let Some(replay) = replay {
                        if !replay_addresses.insert(replay.address)
                            || production.fixed_replays.insert(marker, (replay.target, replay.scalars)).is_some()
                        {
                            return Err(invalid("selected fixed phase replay duplicated an activation"));
                        }
                        targets.insert(replay.target);
                    }
                    let history = declarations.filter(|declarations| {
                        production_history_call::is_provider(declarations.get_function_decl(callee))
                    }).map(|declarations| {
                        production_history_call::bind(f, declarations, callee, inst)
                            .ok_or_else(|| invalid("selected sliding history changed its exact callback or ABI"))
                    }).transpose()?;
                    let history_target = history.as_ref().map(|history| history.target);
                    if let Some(history) = history {
                        if !replay_addresses.insert(history.address) {
                            return Err(invalid("selected sliding history duplicated a callback address"));
                        }
                        targets.insert(history.target);
                        if let Some(launch) = history.launch {
                            for (address, worker) in history.worker_addresses {
                                if !replay_addresses.insert(address) {
                                    return Err(invalid("selected sliding history duplicated a worker address"));
                                }
                                targets.insert(worker);
                            }
                            if production.history_launch.replace(launch).is_some() {
                                return Err(invalid("selected sliding history duplicated its launch"));
                            }
                        } else if production.history_fills.insert(marker, history.target).is_some() {
                            return Err(invalid("selected sliding history duplicated a fill"));
                        }
                    }
                    if let Some((_, access)) = expected_packs.get(&marker)
                        && (access.matrix.is_none_or(|arm| {
                            arm.call != inst || arm.target != callee.as_u32()
                        }) || !matched_pack_calls.insert(marker))
                    {
                        return Err(invalid("selected packed read has another matrix call"));
                    }
                    if let Some(expected) = expected_dots.get(&inst) {
                        let (scope, end) = expected.bind(context, callee)?;
                        if production.dot_calls.insert(marker, (scope, end)).is_some() {
                            return Err(invalid("selected dot product duplicated its source activation"));
                        }
                    }
                    let is_allocation = super::production_marks::is_allocation(marker);
                    let relay = frame_relays.allocations.get(&inst).filter(|_| is_allocation);
                    let release = frame_relays.releases.get(&inst)
                        .filter(|_| super::production_marks::is_frame_retirement(marker));
                    if release.is_none() && frame_relays.releases.contains_key(&inst)
                        && let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE")
                    {
                        let dir = std::path::PathBuf::from(dir);
                        let file = dir.join(format!("unmarked-frame-releases-{}.clif", id.as_u32()));
                        if !file.exists() {
                            let _ = std::fs::write(file, f.to_string());
                        }
                        let block_site = scopes.get(&block).copied();
                        eprintln!("compact-stage: frame release in {id}/{block} ({block_site:?}) at {marker:#x}: {}", f.dfg.display_inst(inst));
                    }
                    let writable_relay = frame_relays.writables.get(&inst)
                        .filter(|_| expected_writables.contains_key(&marker));
                    let provider = relay.map(|relay| relay.provider)
                        .or_else(|| release.map(|relay| relay.provider))
                        .or_else(|| writable_relay.map(|relay| relay.provider))
                        .or_else(|| replay.map(|replay| replay.target))
                        .or(history_target)
                        .unwrap_or(callee);
                    let constant = |i: usize| match relay {
                        Some(relay) => match i {
                            1 => literal(f, relay.capacity),
                            2 | 3 => Some(relay.stride),
                            4 => Some(i64::from(relay.zeroed)),
                            _ => None,
                        },
                        None if writable_relay.is_some() => {
                            i.checked_sub(1).and_then(|lane| args.get(lane)).and_then(|v| literal(f, *v))
                        }
                        None => args.get(i).and_then(|v| literal(f, *v)),
                    };
                    let mut call = Call::from_literals(provider, marker, constant);
                    if declarations.is_some_and(|declarations| {
                        declarations.get_function_decl(callee).name.as_deref()
                            == Some("mech_compact_expand_capacity_preserving")
                    }) {
                        call.capacity_packet = capacity_packet_call(f, args, &production.stack_slots);
                    }
                    calls.push(call);
                    let frame = relay.map(|relay| (relay.stub, FRAME_ALLOCATION_INSTRUCTIONS))
                        .or_else(|| release.map(|relay| {
                            (relay.stub, FRAME_RELEASE_INSTRUCTIONS + args.len() as u64 - 1)
                        }))
                        .or_else(|| writable_relay.map(|relay| {
                            let instructions = if args.len() == 6 {
                                FRAME_WRITABLE_INSTRUCTIONS
                            } else {
                                args.len() as u64 + 2
                            };
                            (relay.stub, instructions)
                        }));
                    if let Some(frame) = frame && production.frame_relays.insert(marker, frame).is_some() {
                        return Err(invalid("selected frame relay duplicates an effect"));
                    }
                    if marker & !super::provenance::SITE_MASK == MEMORY_MARK {
                        if let Some(expected) = expected_writables.get(&marker) {
                            let writable = expected.bind_writable(context, inst, writable_relay)
                                .ok_or_else(|| {
                                    eprintln!("compact-stage: writable {marker:#x} as {}", f.dfg.display_inst(inst));
                                    invalid("selected writable changed its source row, capacity or owner mode")
                                })?;
                            if let Some(mode) = expected.shared_mode() {
                                production.shared_writables.insert(marker, mode);
                            }
                            if production.span_writables.insert(marker, writable).is_some() {
                                return Err(invalid("selected append duplicated a writable span"));
                            }
                        }
                        let mut operands: Vec<_> = if let Some(span) = expected_spans.get(&marker) {
                            let bound = span.bind(context, inst).ok_or_else(|| invalid("selected append span changes its current address, offset or count"))?;
                            let operands = bound.iter().cloned().map(Some).collect();
                            if production.spans.insert(marker, (span.width, bound)).is_some() {
                                return Err(invalid("selected append duplicated a certified span"));
                            }
                            operands
                        } else if let Some(relay) = relay {
                            vec![
                                Some(Operand::Parameter(0)),
                                Operand::selected_cached(f, &owner_cfg, relay.capacity),
                                Some(Operand::Constant(relay.stride)),
                                Some(Operand::Constant(relay.stride)),
                                Some(Operand::Constant(i64::from(relay.zeroed))),
                            ]
                        } else if release.is_some() {
                            std::iter::once(Some(Operand::Parameter(0)))
                                .chain(args.iter().map(|&value| Operand::selected_cached(f, &owner_cfg, value)))
                                .collect()
                        } else if replay.is_some() || history_target.is_some() {
                            args[..3].iter().map(|&value| Operand::selected_cached(f, &owner_cfg, value)).collect()
                        } else if writable_relay.is_some() {
                            std::iter::once(Some(Operand::Parameter(0)))
                                .chain(args.iter().map(|&value| Operand::selected_cached(f, &owner_cfg, value)))
                                .collect()
                        } else {
                            args.iter().map(|&value| Operand::selected_cached(f, &owner_cfg, value)).collect()
                        };
                        if let Some(observed) = allocation_counts.and_then(|counts| counts.get(&inst)) {
                            let count = relay.map(|relay| relay.capacity).or_else(|| args.get(1).copied());
                            let actual = count.and_then(|count| f.dfg.try_resolve_aliases(count));
                            if !super::production_marks::is_allocation(marker)
                                || data.opcode() != Opcode::Call
                                || actual.is_none()
                                || actual != context.observed_value(observed.observation)
                            {
                                return Err(invalid("selected initialized collection changed its current count"));
                            }
                            let current = actual.expect("checked collection count");
                            let capacity = Operand::selected_cached(f, &owner_cfg, current)
                                .or_else(|| observed.lowered.clone())
                                .unwrap_or(Operand::CurrentWord(current));
                            operands[1] = Some(capacity.clone());
                            if production.allocation_counts.insert(marker, capacity).is_some() {
                                return Err(invalid("selected initialized collection duplicates its allocation"));
                            }
                        }
                        production.calls.entry(marker).or_default().push((provider, operands));
                    }
                    targets.insert(callee);
                }
                InstructionData::FuncAddr { .. } => {
                    function_addresses.insert(inst);
                }
                _ if data.opcode().is_call() => {
                    return Err(invalid("indirect or exceptional generated call"));
                }
                _ => {
                    let phase = phase_markers.get(&inst).copied();
                    let marker = phase.map_or_else(|| f.srcloc(inst).bits(), |(marker, _)| marker);
                    if data.opcode().can_load()
                        && let Some(allocation) = super::production_marks::AllocationOwner::allocation_for_packet(marker)
                    {
                        let cfg = owner_cfg.get_or_init(|| ControlFlowGraph::with_function(f));
                        if !production_owner_operands::packet_word(f, cfg, inst, allocation.bits())
                            || !production.allocation_owner_packets.insert(marker)
                        {
                            eprintln!("compact-stage: selected owner packet {marker:#x} in {block} cannot reach allocation {:#x}: {}", allocation.bits(), f.dfg.display_inst(inst));
                            return Err(invalid("selected owner packet load has no unique successful allocation"));
                        }
                    }
                    if match_accesses.get(&inst).is_some_and(|(_, kind)| *kind == super::super::prepared_matches::Use::Index)
                        || capacity_packet == Some(inst)
                        || packet_accesses.as_ref().is_some_and(|(allowed, _)| allowed.contains(&inst))
                        || traced && production.stack_access(f, &owner_cfg, inst)?
                    {
                        continue;
                    }
                    let opcode = data.opcode();
                    let memory_access = opcode.can_load() || opcode.can_store();
                    if data.stack_slot().is_none() && memory_access {
                        let fact = (marker & !super::provenance::SITE_MASK == MEMORY_MARK)
                            .then(|| MemoryFact::selected(f, &owner_cfg, inst, marker)).flatten();
                        if let Some(mut fact) = fact {
                            fact.phase_scope = phase.map(|(_, scope)| scope);
                            if let Some((read, access)) = expected_packs.get(&marker) {
                                if access.load != inst || !matched_pack_loads.insert(marker) {
                                    return Err(invalid("selected packed read has another wide load"));
                                }
                                production.packed_reads.insert(marker, PackedReadFact::from_access(read, *access));
                            }
                            if let Some(read) = expected_reads.get(&marker) {
                                let control = read_control.get_or_init(|| ReadControl::new(f));
                                let (read, division) = read.bind(context, control, inst)
                                    .ok_or_else(|| {
                                        eprintln!("compact-stage: indexed read {marker:#x} in {block}: {}", f.dfg.display_inst(inst));
                                        invalid("selected indexed read changed its current row, width or bound")
                                    })?;
                                covered_divisions.extend(division);
                                if production.indexed_reads.insert(marker, read).is_some() {
                                    return Err(invalid("selected indexed read was duplicated"));
                                }
                            }
                            if let Some(publication) = publication
                                && let Some(lane) = (0..published.len()).find(|&lane| {
                                    marker == super::production_marks::Role::Publish.marker(lane)
                                })
                            {
                                if !data.opcode().can_store() || published[lane]
                                    || !publication.matches(context, lane, inst)
                                {
                                    return Err(invalid("selected publication changed a current row word"));
                                }
                                published[lane] = true;
                            }
                            if super::production_marks::AllocationOwner::is_refcount(marker) {
                                let cfg = owner_cfg.get_or_init(|| ControlFlowGraph::with_function(f));
                                let store = data.opcode().can_store();
                                let owner = f.dfg.inst_args(inst)[usize::from(store)];
                                let count = declarations.and_then(|declarations| {
                                    folded_adoptions.and_then(|proofs| proofs.get(&inst))
                                        .and_then(|proof| proof.before(declarations, context, inst, &frame_relays.allocations))
                                        .or_else(|| owner_counts.get_or_init(|| {
                                            super::super::owner_counts::SelectedCounts::new(declarations, context, &frame_relays.allocations)
                                        }).before(inst, owner))
                                });
                                if let Some(count) = count {
                                    production.prior_allocation_counts.insert(marker, count);
                                }
                                if (count.is_none() && !production_owner_operands::guarded(f, cfg, inst))
                                    || !production.guarded_allocation_refs.insert(marker)
                                {
                                    let recorded = folded_adoptions.is_some_and(|proofs| proofs.contains_key(&inst));
                                    eprintln!(
                                        "compact-stage: selected allocation owner reference {marker:#x} in {block} lacks its guard: {} at {:?}, folded witness {recorded}",
                                        f.dfg.display_inst(inst), fact.address,
                                    );
                                    return Err(invalid("selected allocation reference access has no unique non-null guard"));
                                }
                            }
                            memory.entry(blocks.len()).or_default().push(fact);
                        } else {
                            if (context.want_disasm || phase_packet.is_some()) && unmodeled_effect.is_none() {
                                let describe = |value| {
                                    match f.dfg.value_def(f.dfg.resolve_aliases(value)) {
                                        ir::ValueDef::Result(producer, _) => f.dfg.display_inst(producer).to_string(),
                                        _ => value.to_string(),
                                    }
                                };
                                let inputs = f.dfg.inst_args(inst).iter().copied().map(describe).collect::<Vec<_>>();
                                if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                                    let path = std::path::PathBuf::from(dir).join(format!("unmatched-{}.clif", id.as_u32()));
                                    let _ = std::fs::write(path, f.to_string());
                                }
                                eprintln!(
                                    "compact-stage: unmatched selected memory {marker:#x} in {block}: {} from {inputs:?}",
                                    f.dfg.display_inst(inst),
                                );
                            }
                            unmodeled_effect.get_or_insert((marker, opcode));
                        }
                    } else if data.stack_slot().is_none() && (opcode.can_trap() || opcode.other_side_effects())
                        // A Cranelift write prefetch can neither access source
                        // memory nor trap. It is already charged as an instruction.
                        && opcode != Opcode::PrefetchWrite
                        && (!matches!(opcode, Opcode::Udiv | Opcode::Urem)
                            || !defined_unsigned_division(f, owner_cfg.get_or_init(|| ControlFlowGraph::with_function(f)), inst))
                    {
                        // A translating block can precede its validating load
                        // in layout order. Resolve only exact instruction claims.
                        if opcode == Opcode::Udiv {
                            pending_divisions.push(inst);
                            continue;
                        }
                        if phase_packet.is_some() && unmodeled_effect.is_none() {
                            eprintln!("compact-stage: unmatched selected instruction in {block}: {}", f.dfg.display_inst(inst));
                        }
                        unmodeled_effect.get_or_insert((f.srcloc(inst).bits(), opcode));
                    }
                }
            }
        }
        let successors = f
            .block_successors(block)
            .filter(|&b| !cycles.iter().any(|c| c.edge(block, b)))
            .map(|b: Block| positions[&b])
            .collect();
        instructions = add(instructions, block_instructions)?;
        blocks.push(BlockFacts {
            instructions: block_instructions,
            scope: scopes.get(&block).copied(),
            calls,
            successors,
        });
    }
    if let Some(expected) = continuation_arguments {
        for (&call, &(callee, marker, _)) in expected {
            if retained_continuations.contains(&call) {
                continue;
            }
            if !context.was_pruned_unreachable(call) {
                if context.want_disasm {
                    eprintln!("compact-stage: omitted continuation {callee} ({marker:#x}) at {call}, block {:?}",
                        f.layout.inst_block(call));
                }
                return Err(invalid("selected continuation lost its invocation"));
            }
            production.pruned_continuations.insert((callee, marker));
        }
    }
    if let Some([input, output]) = production.phase_packet
        && input <= 144 && output <= 8
        && let [heap, _, _] = f.dfg.block_params(entry)
        && let Some(heap) = f.dfg.try_resolve_aliases(*heap)
    {
        production.history_leaf = !f.layout.blocks().flat_map(|block| f.layout.block_insts(block))
            .any(|inst| f.dfg.insts[inst].opcode().is_call()
                || f.dfg.inst_values(inst).any(|value| f.dfg.try_resolve_aliases(value) == Some(heap)));
    }
    if let Some([input, output]) = production.phase_packet
        && input <= 16 * 8 && output == 2 * 8 && f.dfg.block_params(entry).len() == 2
    {
        production.query_leaf = blocks.iter().all(|block| block.calls.is_empty())
            && memory.values().flatten().all(|access| !access.shape.opcode.can_store());
    }
    if function_addresses != replay_addresses {
        return Err(invalid("generated function address escapes call inventory"));
    }
    if !matched_pack_loads.iter().eq(expected_packs.keys())
        || !matched_pack_calls.iter().copied().eq(
            expected_packs.iter().filter_map(|(&marker, (_, access))| access.matrix.map(|_| marker)),
        )
    {
        return Err(invalid("selected body lost a packed read alternative"));
    }
    if production.allocation_counts.len() != allocation_counts.map_or(0, BTreeMap::len) {
        return Err(invalid("selected body lost a certified collection allocation"));
    }
    for inst in pending_divisions {
        if !covered_divisions.contains(&inst) {
            if context.want_disasm || phase_packet.is_some() {
                eprintln!("compact-stage: unmatched selected division {}", f.dfg.display_inst(inst));
            }
            unmodeled_effect.get_or_insert((f.srcloc(inst).bits(), Opcode::Udiv));
            break;
        }
    }
    for (&marker, read) in &expected_reads {
        if production.indexed_reads.contains_key(&marker) {
            continue;
        }
        if moved_effects.is_some_and(|moved| moved.contains(&read.selected_load())) {
            if f.layout.inst_block(read.selected_load()).is_some() {
                return Err(invalid("outlined indexed read also remained in its original body"));
            }
            continue;
        }
        if read.forwarded(context) {
            production.forwarded_reads.insert(marker);
            continue;
        }
        if !read.pruned(context) {
            let load = read.selected_load();
            if context.want_disasm {
                eprintln!("compact-stage: omitted indexed read {marker:#x} at {load}, selected block {:?}", f.layout.inst_block(load));
            }
            return Err(invalid("selected body lost a certified indexed read"));
        }
        production.pruned_reads.insert(marker);
    }
    for (&marker, writable) in &expected_writables {
        if moved_effects.is_some_and(|moved| moved.contains(&writable.instruction())) {
            if writable.remains_in(context) {
                return Err(invalid("outlined writable also remained in its original body"));
            }
            continue;
        }
        if !production.span_writables.contains_key(&marker) {
            if !writable.pruned(context) {
                if context.want_disasm {
                    eprintln!("compact-stage: omitted writable {marker:#x} {}", writable.describe(context));
                }
                return Err(invalid("selected body omitted a writable row"));
            }
            production.pruned_writables.insert(marker);
        }
        if let Some(marker) = writable.verify_uniqueness(context)
            .ok_or_else(|| {
                eprintln!("compact-stage: writable {marker:#x} changed its uniqueness read");
                invalid("selected writable changed its exact uniqueness read")
            })?
            && !production.span_unique_reads.insert(marker)
        {
            return Err(invalid("selected writable duplicated a uniqueness read"));
        }
    }
    for owners in span_bindings.iter().filter_map(|span| span.owners.as_ref()).chain(scalar_owners) {
        if owners.instructions().any(|at| moved_effects.is_some_and(|moved| moved.contains(&at))) {
            if owners.instructions().any(|at| f.layout.inst_block(at).is_some()) {
                return Err(invalid("outlined append owner transfer also remained in its original body"));
            }
            continue;
        }
        let transfer = owners.bind(context, declarations, &frame_relays.releases).ok_or_else(|| {
            eprintln!("compact-stage: append at source site {} changed its selected owner transfer", owners.site);
            if context.want_disasm {
                eprintln!("compact-stage: {}", owners.describe(context));
            }
            invalid("selected append changed its current owner transfer")
        })?;
        if production.span_owner_moves.insert(owners.site, transfer).is_some() {
            return Err(invalid("selected append duplicated an owner transfer"));
        }
    }
    let counts = scalar_stores.iter().filter_map(|stores| stores.current_count(context)).collect();
    let byte_counts = super::super::super::codegen::cfg_cleanup::byte_count_bounds(context, &counts);
    for stores in scalar_stores {
        if stores.instructions().any(|at| moved_effects.is_some_and(|moved| moved.contains(&at))) {
            if stores.instructions().any(|at| f.layout.inst_block(at).is_some()) {
                return Err(invalid("outlined byte stores also remained in their original body"));
            }
            continue;
        }
        let markers = stores.bind(context, &byte_counts).ok_or_else(|| {
            eprintln!("compact-stage: scalar append at source site {} changed its selected byte stores", stores.site);
            invalid("selected scalar append changed its exact byte stores")
        })?;
        let selected = if stores.private { &mut production.private_stores } else { &mut production.scalar_stores };
        if selected.insert(stores.site, markers).is_some() {
            return Err(invalid("selected scalar store duplicated a source effect"));
        }
    }
    let selected_owners = std::cell::OnceCell::new();
    for owner in owner_accesses {
        if owner.instructions().any(|at| moved_effects.is_some_and(|moved| moved.contains(&at))) {
            if owner.instructions().any(|at| f.layout.inst_block(at).is_some()) {
                return Err(invalid("outlined owner access also remained in its original body"));
            }
            continue;
        }
        let markers = owner.bind(context, |at, owner| declarations.and_then(|declarations| {
            owner_counts.get_or_init(|| super::super::owner_counts::SelectedCounts::new(declarations, context, &frame_relays.allocations))
                .before(at, owner)
        }), |at, owner| declarations.is_some_and(|declarations| {
            selected_owners.get_or_init(|| {
                super::super::backing_owners::SelectedOwners::new(declarations, context, &frame_relays.allocations)
            }).at(at, owner)
        })).ok_or_else(|| {
                if context.want_disasm {
                    eprintln!("compact-stage: phase ownership {}", owner.describe(context));
                    if let Some(dir) = std::env::var_os("MECH_DIAGNOSTIC_ROUTE") {
                        let path = std::path::PathBuf::from(dir).join(format!("unmatched-owner-{}.clif", id.as_u32()));
                        let _ = std::fs::write(path, f.to_string());
                    }
                }
                invalid("selected phase changed its current owner inspection or retain")
            })?;
        for marker in markers {
            if production.owner_accesses.insert(marker, owner.scope).is_some() {
                return Err(invalid("selected phase duplicated an owner inspection or retain"));
            }
        }
    }
    for retirement in retirements {
        if moved_effects.is_some_and(|moved| moved.contains(&retirement.call)) {
            if retirement.remains_in(f) {
                return Err(invalid("outlined retirement also remained in its original body"));
            }
            continue;
        }
        let selected = retirement.bind(
            context, declarations, &frame_relays.releases,
            |at, owner| declarations.and_then(|declarations| {
                owner_counts.get_or_init(|| super::super::owner_counts::SelectedCounts::new(declarations, context, &frame_relays.allocations))
                    .before(at, owner)
            }),
            |at, owner| declarations.is_some_and(|declarations| {
                selected_owners.get_or_init(|| {
                    super::super::backing_owners::SelectedOwners::new(declarations, context, &frame_relays.allocations)
                }).at(at, owner)
            }),
            |at| {
                let marker = f.srcloc(at).bits();
                production.owner_accesses.contains_key(&marker) || production.guarded_allocation_refs.contains(&marker)
            },
        ).ok_or_else(|| {
                if context.want_disasm {
                    eprintln!("compact-stage: last-use retirement {} at source site {}: {}", retirement.id, retirement.source, retirement.describe(context));
                }
                invalid("selected last-use retirement changed its current owner")
            })?;
        if let Some(helper) = selected
            && production.retirements.insert(retirement.id, (retirement.scope, helper)).is_some()
        {
            return Err(invalid("selected last-use retirement duplicated a source effect"));
        }
    }
    if histogram_calls.len() != production.histogram_calls.len() {
        return Err(invalid("selected body omitted its guarded histogram"));
    }
    if gap_sort.is_some() != !production.gap_sorts.is_empty() {
        return Err(invalid("selected body omitted its verified gap sort"));
    }
    if production.dot_calls.len() != expected_dots.len() {
        return Err(invalid("selected body omitted a certified dot product"));
    }
    for (&marker, span) in &expected_spans {
        let moved = moved_effects.is_some_and(|moved| moved.contains(&span.instruction()));
        if moved == production.spans.contains_key(&marker)
            || moved && f.layout.inst_block(span.instruction()).is_some()
        {
            return Err(invalid("selected body omitted or duplicated a certified append span"));
        }
    }
    if let Some(publication) = publication {
        if !published.into_iter().all(|lane| lane) {
            return Err(invalid("selected publication omitted a current row word"));
        }
        let [load, store] = publication.retained(context)
            .ok_or_else(|| invalid("selected publication lost its guarded current owner retention"))?;
        let retentions = [load, store].map(|inst| f.srcloc(inst).bits());
        let retained = memory.values().flatten().filter(|fact| retentions.contains(&fact.marker));
        if retained.count() != 2 {
            return Err(invalid("selected publication did not retain the two exact owner effects"));
        }
        production.public_retirement = publication.retirement(context, [load, store], declarations, &frame_relays.releases)?;
        production.public_values_verified = true;
    }
    for reloc in relocs {
        match &reloc.name {
            ModuleRelocTarget::User {
                namespace: 0,
                index,
            } if targets.contains(&FuncId::from_u32(*index)) => {}
            ModuleRelocTarget::User { namespace: 1, .. } => {} // Immutable local data; never a call.
            ModuleRelocTarget::FunctionOffset(local, _) if *local == id => {}
            _ => return Err(invalid("unaccounted machine relocation or backend libcall")),
        }
    }
    Ok(FunctionFacts {
        loop_headers: cycles.iter().map(|cycle| (cycle.id, positions[&cycle.header])).collect(),
        cycles,
        frame,
        instructions,
        blocks,
        unmodeled_effect,
        memory,
        production,
    })
}

/// Only the verified operation knows whether an imported call keeps a
/// callback on this stack, launches it in a worker, or needs a fixed host
/// reservation. Preserve those edges alongside the checked work formula.
#[derive(Clone, Debug, Default)]
pub(in crate::native_artifact::program::compact) struct SelectedCalls {
    pub bodies: BTreeMap<FuncId, crate::native_artifact::program::footprint::Calls>,
}

impl SelectedCalls {
    #[cfg(test)]
    pub fn with_test_frames(
        &self,
        sizes: &BTreeMap<FuncId, u64>,
        frame: impl Fn(FuncId) -> u64,
    ) -> Result<crate::native_artifact::program::NativeCodeFootprint, Error> {
        use crate::native_artifact::program::{
            footprint::{Activation, MachineBodies},
            NativeCodeFootprint,
        };
        let mut bodies = MachineBodies::default();
        for (&id, calls) in &self.bodies {
            bodies.publish(
                id,
                NativeCodeFootprint { stack_bytes: frame(id), code_bytes: sizes[&id] },
                Activation::Ordinary,
                calls.clone(),
            )?;
        }
        Ok(bodies.measure()?.footprint)
    }

    pub fn merge(&mut self, other: Self) -> Result<(), Error> {
        for (id, calls) in other.bodies {
            if let Some(previous) = self.bodies.get(&id) {
                if previous != &calls {
                    return Err(invalid("generated body changed its verified callees"));
                }
            } else {
                self.bodies.insert(id, calls);
            }
        }
        Ok(())
    }

    pub fn check_sizes(&self, sizes: &BTreeMap<FuncId, u64>) -> Result<(), Error> {
        if self.bodies.keys().any(|id| !sizes.contains_key(id)) {
            return Err(invalid("missing selected body size"));
        }
        Ok(())
    }
}

#[derive(Clone, Default, Debug)]
pub(in crate::native_artifact::program::compact) struct Totals {
    pub calls: SelectedCalls,
    pub work: u64,
    pub copies: u64,
    pub prefixes: u64,
    pub spans: u64,
    pub builder_copies: BTreeMap<usize, u64>,
}
pub(super) fn add(a: u64, b: u64) -> Result<u64, Error> {
    a.checked_add(b)
        .ok_or_else(|| invalid("generated resource arithmetic overflow"))
}

// Ignoring other regions' instructions projects the cut CFG onto one
// activation. An ancestor's visit may enter each child at most once
// before taking a certified backedge. Count the longest path in each
// projection separately so both latch and exit paths are covered.
fn project<T>(
    f: &FunctionFacts,
    scope: Option<u32>,
    costs: &[T],
    absent: &T,
    paths: &mut Vec<T>,
    mut step: impl FnMut(&T, &[usize], &[T]) -> Result<T, Error>,
) -> Result<(), Error> {
    paths.clear();
    for (block, cost) in f.blocks.iter().zip(costs) {
        let direct = if block.scope == scope { cost } else { absent };
        paths.push(step(direct, &block.successors, paths)?);
    }
    Ok(())
}

fn fixed_work(
    f: &FunctionFacts,
    costs: &[u64],
    bounds: &BTreeMap<u32, FixedCycle>,
) -> Result<u64, Error> {
    let mut work = 0;
    let mut paths = Vec::with_capacity(f.blocks.len());
    for scope in std::iter::once(None).chain(f.cycles.iter().map(|c| Some(c.id))) {
        project(f, scope, costs, &0, &mut paths, |&direct, successors, paths| {
            let later = successors.iter().map(|&next| paths[next]).max().unwrap_or(0);
            add(direct, later)
        })?;
        let mut units = paths.last().copied().unwrap_or(0);
        let mut active = scope;
        while let Some(id) = active {
            let bound = bounds.get(&id).ok_or_else(|| invalid("selected loop lacks a finite visit bound"))?;
            // An amortized child uses one shared budget across its parent's
            // visits. Its remaining multiplier starts at the enclosing scope.
            let enclosing = if let Some(parent) = bound.aggregate_parent {
                let parent_bound = bounds.get(&parent).filter(|_| bound.parent == Some(parent))
                    .ok_or_else(|| invalid("selected shared visits lack the certified parent"))?;
                parent_bound.parent
            } else {
                bound.parent
            };
            let (visits, parent) = match &bound.phase_visits {
                Some(visits) => {
                    let parent = enclosing.and_then(|id| bounds.get(&id))
                        .ok_or_else(|| invalid("selected phase child lacks its parent visit bound"))?;
                    if visits.len() as u64 != parent.visits || parent.phase_visits.is_some()
                        || visits.iter().any(|&visits| visits > bound.visits)
                    {
                        return Err(invalid("selected phase child differs from its parent visit domain"));
                    }
                    (visits.iter().copied().try_fold(0, add)?, parent.parent)
                }
                None => (bound.visits, enclosing),
            };
            units = units.checked_mul(visits)
                .ok_or_else(|| invalid("generated resource arithmetic overflow"))?;
            active = parent;
        }
        work = add(work, units)?;
    }
    Ok(work)
}

/// Calls carry their checked append site through selected IR and ordinary
/// outlining. The longest path counts physical prefix copies, including a
/// terminal wrapper's mutually exclusive finish and checked fallback edges.
pub(in crate::native_artifact::program::compact) fn compose(
    root: FuncId,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    declarations: &ModuleDeclarations,
    sites: &BTreeSet<u32>,
    bounded: Option<&LoopSites>,
    sizes: &BTreeMap<FuncId, u64>,
    call_conv: CallConv,
    observation: Option<&mut serde_json::Value>,
) -> Result<Totals, Error> {
    struct Graph<'a> {
        defs: &'a BTreeMap<FuncId, Result<FunctionFacts, Error>>,
        decl: &'a ModuleDeclarations,
        sites: &'a BTreeSet<u32>,
        bounded: Option<&'a LoopSites>,
        cyclic_function: Option<FuncId>,
        cc: CallConv,
        active: BTreeSet<FuncId>,
        done: BTreeMap<(FuncId, Origin), Totals>,
        selected: SelectedCalls,
    }
    impl Graph<'_> {
        fn visit(&mut self, id: FuncId, inherited: Origin) -> Result<Totals, Error> {
            if let Some(total) = self.done.get(&(id, inherited)) {
                return Ok(total.clone());
            }
            if !self.active.insert(id) {
                return Err(invalid("recursive generated function"));
            }
            let f = self
                .defs
                .get(&id)
                .ok_or_else(|| invalid("reachable native function lacks matching resource facts"))?
                .as_ref()
                .map_err(Clone::clone)?;
            if !f.cycles.is_empty() {
                if let Some(composition) = self.bounded.and_then(|proof| proof.composition.as_ref())
                {
                    if self.cyclic_function.is_some_and(|other| other != id) {
                        return Err(invalid(
                            "checked collection cycles are split across physical functions",
                        ));
                    }
                    for cycle in &f.cycles {
                        if !composition
                            .cycles
                            .get(&cycle.id)
                            .is_some_and(|&(_, _, parent)| parent == cycle.parent)
                        {
                            return Err(invalid(
                                "selected collection loop differs from its source parent",
                            ));
                        }
                    }
                } else if !matches!(f.cycles.as_slice(), [cycle]
                    if self.bounded.is_some_and(|proof| proof.iteration == cycle.id) && cycle.parent.is_none())
                    || self.cyclic_function.is_some_and(|other| other != id)
                {
                    return Err(invalid(
                        "generated loop differs from the unique source certificate",
                    ));
                }
                self.cyclic_function = Some(id);
            }
            self.selected.bodies.entry(id).or_default();
            let fixed = self.bounded.and_then(LoopSites::fixed_visits);
            let mut total = Totals {
                work: if fixed.is_some() { 0 } else { f.instructions },
                ..Totals::default()
            };
            let mut copy_paths = Vec::<u64>::with_capacity(f.blocks.len());
            let mut block_costs = Vec::new();
            for block in &f.blocks {
                let mut copies = 0;
                let mut work = if fixed.is_some() { block.instructions } else { 0 };
                for call in &block.calls {
                    let origin = if let Some(proof) = self.bounded {
                        proof.origin(call.source, inherited)
                    } else if inherited == Origin::Prefix
                        || (call.source & APPEND_MARK != 0
                            && self.sites.contains(&(call.source & !APPEND_MARK)))
                    {
                        Origin::Prefix
                    } else {
                        Origin::None
                    };
                    let fixed_layout = fixed.is_some() && matches!(origin, Origin::Prefix | Origin::FixedCopy(_));
                    let fixed_span = match origin {
                        Origin::FixedCopy(extent) => extent.span_bytes,
                        _ => None,
                    };
                    let append = matches!(origin, Origin::Prefix | Origin::Builder(..) | Origin::FixedCopy(_));
                    let width = match origin {
                        Origin::Builder(_, width) => Some(width as i64),
                        Origin::FixedCopy(copy) => Some(copy.width as i64),
                        Origin::Prefix if fixed_layout => Some(1),
                        _ => self.bounded.and_then(LoopSites::typed_width).map(|w| w as i64),
                    };
                    let allocate = call.nonzeroing_width == Some(width.unwrap_or(1))
                        && (append || origin == Origin::Seed && call.zero_capacity);
                    let writable = append && width.is_none_or(|w|
                        if fixed_layout { call.writable_width == Some(w) }
                        else { call.consuming_width == Some(w) });
                    let scalar = append && width.is_none_or(|w|
                        call.packed_layout == Some((w << 1) | 1)
                            || fixed_layout && call.packed_layout == Some(w << 1));
                    let decl = self.decl.get_function_decl(call.callee);
                    if decl.linkage == Linkage::Import {
                        let name = decl.name.as_deref().unwrap_or("");
                        let (params, returns, copy) = match name {
                            "mech_compact_free" if !self.sites.is_empty() => (2, 1, 0),
                            "mech_compact_release_two" if !self.sites.is_empty() => (3, 1, 0),
                            "mech_compact_release_four" if !self.sites.is_empty() => (5, 1, 0),
                            "mech_compact_allocate" if allocate => (6, 1, 0),
                            "mech_compact_allocate_backing" if allocate => (5, 2, 0),
                            "mech_compact_writable" if writable => (7, 1, 1),
                            "mech_compact_writable_scalar" if scalar => (8, 1, 1),
                            "mech_compact_writable_scalar_backing" if scalar => (7, 2, 1),
                            "mech_compact_finish_byte_appends"
                                if width.is_none() && append && call.no_span =>
                            {
                                (7, 1, 1)
                            }
                            "memcpy" | "memmove"
                                if append && !fixed_layout || origin == Origin::Span || fixed_span.is_some() =>
                            {
                                (3, 1, 1)
                            }
                            _ => {
                                return Err(invalid(
                                    "unsupported native import or missing append provenance",
                                ));
                            }
                        };
                        let sig = &decl.signature;
                        let word = ir::AbiParam::new(ir::types::I64);
                        if sig.call_conv != self.cc
                            || sig.params.len() != params
                            || sig.returns.len() != returns
                            || !sig.params.iter().chain(&sig.returns).all(|p| *p == word)
                        {
                            return Err(invalid("unsupported compact import ABI"));
                        }
                        work = add(work, 512)?;
                        if let Origin::FixedCopy(extent) = origin {
                            if copy != 0 {
                                let bytes = if matches!(name, "memcpy" | "memmove") {
                                    fixed_span.ok_or_else(|| invalid("missing fixed span copy extent"))?
                                } else {
                                    extent.bytes
                                };
                                work = add(work, add(bytes, bytes)?)?;
                            }
                        } else {
                            copies = add(copies, copy)?;
                        }
                        if let Origin::Builder(builder, _) = origin
                            && copy != 0
                        {
                            let total = total.builder_copies.entry(builder).or_default();
                            *total = add(*total, copy)?;
                        }
                        if self.bounded.is_some() {
                            if origin == Origin::Span {
                                total.spans = add(total.spans, copy)?
                            } else if !matches!(origin, Origin::FixedCopy(_)) {
                                total.prefixes = add(total.prefixes, copy)?
                            }
                        }
                    } else {
                        let child = self.visit(call.callee, origin)?;
                        work = add(work, child.work)?;
                        self.selected.bodies.entry(id).or_default().invoke(call.callee, 0);
                        copies = add(copies, child.copies)?;
                        total.prefixes = add(total.prefixes, child.prefixes)?;
                        total.spans = add(total.spans, child.spans)?;
                        for (builder, count) in child.builder_copies {
                            let total = total.builder_copies.entry(builder).or_default();
                            *total = add(*total, count)?;
                        }
                    }
                }
                if fixed.is_some() {
                    if block.scope.is_some() && copies != 0 {
                        return Err(invalid("selected unbounded prefix copy lies inside a fixed byte-table loop"));
                    }
                    block_costs.push(work);
                } else {
                    total.work = add(total.work, work)?;
                }
                let later = block
                    .successors
                    .iter()
                    .map(|&b| copy_paths[b])
                    .max()
                    .unwrap_or(0);
                copy_paths.push(add(copies, later)?);
            }
            if let Some(bounds) = fixed {
                total.work = fixed_work(f, &block_costs, bounds)?;
            }
            total.copies = copy_paths.last().copied().unwrap_or(0);
            self.active.remove(&id);
            self.done.insert((id, inherited), total.clone());
            Ok(total)
        }
    }
    let mut graph = Graph {
        defs: definitions,
        decl: declarations,
        sites,
        bounded,
        cyclic_function: None,
        cc: call_conv,
        active: BTreeSet::new(),
        done: BTreeMap::new(),
        selected: SelectedCalls::default(),
    };
    let mut total = graph.visit(root, Origin::None)?;
    if bounded.is_some_and(LoopSites::is_collection) {
        if graph.cyclic_function.is_none() {
            return Err(invalid(
                "selected byte collection is missing its certified cursor loop",
            ));
        }
        if let Some(composition) = bounded.and_then(|proof| proof.composition.as_ref()) {
            let selected = &definitions[&graph.cyclic_function.expect("selected cycles")]
                .as_ref()
                .expect("visited definition")
                .cycles;
            if selected.len() != composition.cycles.len() {
                return Err(invalid(
                    "selected collection is missing certified loop markers",
                ));
            }
        }
        if total.spans != 0 {
            return Err(invalid(
                "selected byte collection contains a payload span copy",
            ));
        }
    }
    if bounded.is_none_or(LoopSites::is_fixed) && total.copies > sites.len() as u64 {
        return Err(invalid("generated path exceeds admitted append copy bound"));
    }
    graph.selected.check_sizes(sizes)?;
    total.calls = graph.selected;
    if let Some(report) = observation {
        let name = |id| {
            declarations
                .get_function_decl(id)
                .name
                .as_deref()
                .unwrap_or("argument adapter")
        };
        let mut functions = Vec::with_capacity(total.calls.bodies.len());
        for &id in total.calls.bodies.keys() {
            let facts = definitions[&id].as_ref().expect("visited definition");
            let calls: Vec<_> = facts
                .blocks
                .iter()
                .flat_map(|block| &block.calls)
                .map(|call| name(call.callee))
                .collect();
            functions.push(serde_json::json!({
                "name": name(id), "frame": facts.frame, "instructions": facts.instructions,
                "bytes": sizes[&id], "calls": calls
            }));
        }
        *report = serde_json::json!({
            "functions": functions, "adapter_work": total.work,
            "maximum_copies": total.copies,
        });
        if bounded.is_some() {
            report["prefix_sites"] = total.prefixes.into();
            report["span_sites"] = total.spans.into();
            if bounded.is_some_and(|proof| proof.composition.is_some()) {
                let id = graph.cyclic_function.expect("selected cycles");
                report["retained_loops"] = serde_json::json!(
                    definitions[&id]
                        .as_ref()
                        .expect("visited definition")
                        .cycles
                        .iter()
                        .map(|cycle| serde_json::json!({
                            "function":name(id),"iteration":cycle.id,"parent":cycle.parent,
                            "header":cycle.header.as_u32(),"latch":cycle.latch.as_u32(),
                        }))
                        .collect::<Vec<_>>()
                );
            }
            report["retained_loop"] = graph.cyclic_function.map_or(serde_json::Value::Null, |id| {
                let cycle = definitions[&id]
                    .as_ref()
                    .expect("visited definition")
                    .cycles
                    .first()
                    .expect("visited cycle");
                serde_json::json!({
                    "function":name(id), "iteration":cycle.id,
                    "header":cycle.header.as_u32(), "latch":cycle.latch.as_u32()
                })
            });
        }
    }
    Ok(total)
}

#[cfg(test)]
#[path = "resource_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "selected_tests.rs"]
mod bounded_tests;

#[path = "production_resources.rs"]
pub(in crate::native_artifact::program::compact) mod production;
#[path = "production_join.rs"]
mod production_join;

#[path = "production_phase_packet.rs"]
mod production_phase_packet;
pub(in crate::native_artifact::program::compact) use production_phase_packet::{CapacityPacket, GapSortCall, HistogramCall, PhasePacket};

pub(in crate::native_artifact::program::compact) fn summarize_capacity_packet(
    context: &Context, id: FuncId, relocs: &[ModuleReloc], packet: &CapacityPacket,
) -> Result<FunctionFacts, Error> {
    let store = packet.bind(context)?;
    summarize_with_bindings(context, id, relocs, SelectedBindings {
        capacity_packet: Some(store), ..SelectedBindings::default()
    }, None)
}

fn capacity_packet_call(f: &ir::Function, args: &[ir::Value], slots: &BTreeMap<ir::StackSlot, (u32, u8)>) -> bool {
    let [_, _, shift, result] = args else { return false };
    let Some(Operand::LocalAddress(slot, 0)) = Operand::selected(f, *result) else { return false };
    matches!(literal(f, *shift), Some(0..=3))
        && slots.get(&slot).is_some_and(|&(bytes, align)| bytes >= 8 && align >= 3)
}
#[path = "production_phase_access.rs"]
mod production_phase_access;
pub(in crate::native_artifact::program) use production_phase_access::{PhaseAccess, PhaseAccessAnchor};

/// Invocation-local packet ranges reserved by the ordinary phase lowerer.
pub(in crate::native_artifact::program::compact) struct OutlinePackets {
    pub input: ir::StackSlot,
    pub output: ir::StackSlot,
    pub input_bytes: u32,
    pub output_bytes: u32,
    pub fixed_replay: Option<([Option<FuncId>; 2], u8)>,
    pub history_fill: Option<FuncId>,
    pub calls: BTreeMap<u32, FuncId>,
    pub descendants: BTreeSet<u32>,
    pub resumes_source: bool,
}

impl OutlinePackets {
    fn matches(&self, args: &[Option<Operand>], slots: &BTreeMap<ir::StackSlot, (u32, u8)>) -> bool {
        let fits = |slot, required| {
            slots.get(&slot).is_some_and(|&(bytes, aligned)| bytes >= required && aligned >= 3)
        };
        let [Some(Operand::Parameter(0)), Some(Operand::LocalAddress(input, 0)),
            Some(Operand::LocalAddress(output, 0))] = args else { return false };
        *input == self.input && *output == self.output && input != output
            && fits(*input, self.input_bytes) && fits(*output, self.output_bytes)
    }
}

fn continues_selected_scope(facts: &FunctionFacts, position: usize, source: u32) -> bool {
    let mut headers = facts.loop_headers.iter()
        .filter_map(|(&id, &header)| (facts.source_scope(id) == source).then_some(header));
    let (Some(header), None) = (headers.next(), headers.next()) else { return false };
    let mut paths = vec![false; facts.blocks.len()];
    paths[position] = true;
    for current in position + 1..facts.blocks.len() {
        paths[current] = current != header && facts.blocks[current].successors.iter().any(|&next| paths[next]);
    }
    if facts.blocks.get(header).is_none_or(|block| !block.successors.iter().any(|&next| paths[next]))
        || paths.last() == Some(&true)
    {
        return false;
    }

    // The matched call is on the exit corridor from the certified dispatcher.
    // Its successful and failure exits cannot return to the same source visit.
    let mut todo = facts.blocks[position].successors.clone();
    let mut seen = BTreeSet::new();
    while let Some(next) = todo.pop() {
        if !seen.insert(next) {
            continue;
        }
        let block = &facts.blocks[next];
        if block.scope.is_some_and(|scope| facts.source_scope(scope) == source) {
            return false;
        }
        todo.extend(block.successors.iter().copied());
    }
    true
}

fn production_outlines(
    facts: &FunctionFacts,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    source: &super::production_entry::ProductionEntry,
    loops: &BTreeMap<u32, production::Loop>,
    packets: &BTreeMap<u32, OutlinePackets>,
) -> Result<BTreeMap<production::ActivationEdge, production::OutlineActivation>, Error> {
    use production::{ActivationEdge, OutlineActivation};
    use super::production_marks::outline_header;
    let mut edges = BTreeMap::new();
    for (position, block) in facts.blocks.iter().enumerate() {
        for call in &block.calls {
            let Some(header) = outline_header(call.source) else { continue };
            let Some(Ok(body)) = definitions.get(&call.callee) else { continue };
            let replay = facts.production.fixed_replays.get(&call.source);
            let history = facts.production.history_fills.get(&call.source);
            if body.cycles.is_empty() && replay.is_none() && body.production.phase_packet.is_none() {
                continue;
            }
            let scope = source.scope_at(header)
                .ok_or_else(|| invalid("outlined call has no certified source scope"))?;
            let roots: BTreeSet<_> = body.cycles.iter().filter(|cycle| {
                cycle.parent.is_none() && !cycle.fixed_visits.is_some_and(FixedLoop::admission)
            })
                .map(|cycle| body.source_scope(cycle.id)).collect();
            let caller = block.scope.map(|id| facts.source_scope(id));
            let budget = loops.get(&scope)
                .ok_or_else(|| invalid("outlined call lacks its source visit budget"))?;
            let packet = packets.get(&header)
                .ok_or_else(|| invalid("outlined call lacks its original emission packet"))?;
            let inside_source = caller == Some(scope)
                && packet.resumes_source && roots.contains(&scope);
            let continues = inside_source || roots.contains(&scope) && continues_selected_scope(facts, position, scope);
            if caller != budget.parent && !(inside_source && continues)
                || !roots.is_empty() && !roots.contains(&scope) && !body.production.pruned_loops.contains(&scope)
                || roots.iter().any(|root| *root != scope
                    && (!packet.descendants.contains(root) || loops.get(root).is_none_or(|child| {
                        child.parent != budget.parent && child.parent != Some(scope)
                    })))
            {
                eprintln!("compact-stage: outline {header} selects {} with roots {:?} in {caller:?}, source scope {scope} parent {:?}, resumes {inside_source}",
                    call.callee, roots.iter().map(|root| (*root, loops.get(root).map(|child| child.parent))).collect::<Vec<_>>(), budget.parent);
                eprintln!("compact-stage: outline declared descendants {:?}, continued visit domain {}",
                    packet.descendants, continues);
                return Err(invalid("retained outlined activation changes the certified source scope"));
            }
            let Some([(target, args)]) = facts.production.calls.get(&call.source).map(Vec::as_slice) else {
                return Err(invalid("outlined activation lacks a unique selected call"));
            };
            if *target != call.callee || packet.calls.get(&call.source) != Some(target)
                || !packet.matches(args, &facts.production.stack_slots)
                || replay.is_some_and(|&(target, scalars)| {
                    !packet.fixed_replay.is_some_and(|(bodies, words)| {
                        bodies.get((call.source & 7) as usize) == Some(&Some(target)) && words == scalars
                    })
                })
                || history.is_some_and(|&fill| packet.history_fill != Some(fill)
                    || !body.production.history_leaf)
                || body.production.phase_packet.is_some_and(|[input, output]| {
                    input > packet.input_bytes || output > packet.output_bytes
                })
            {
                eprintln!(
                    "compact-stage: outline {header} to {} in scope {caller:?} has arguments {args:?}, packet {:?}, selected footprint {:?}",
                    call.callee, (packet.input, packet.output, packet.input_bytes, packet.output_bytes, packet.fixed_replay),
                    body.production.phase_packet,
                );
                return Err(invalid("outlined activation changed its native context or packet addresses"));
            }
            let edge = ActivationEdge { caller, marker: call.source };
            let activation = OutlineActivation { scope, parent: budget.parent, roots, continues };
            if edges.insert(edge, activation).is_some() {
                return Err(invalid("selected outlined activation was duplicated"));
            }
            for (&marker, &(target, guarded_scope)) in &body.production.histogram_calls {
                let fast = definitions.get(&target).ok_or_else(|| invalid("selected histogram lacks its exact fast body"))?
                    .as_ref().map_err(Clone::clone)?;
                let roots = fast.cycles.iter().filter(|cycle| cycle.parent.is_none())
                    .map(|cycle| fast.source_scope(cycle.id)).collect::<BTreeSet<_>>();
                if guarded_scope != scope || caller != budget.parent
                    || roots != BTreeSet::from([scope])
                    || fast.production.phase_packet.is_none_or(|[input, output]| {
                        input > packet.input_bytes || output > packet.output_bytes
                    })
                {
                    return Err(invalid("guarded histogram changed its source scope or packet extent"));
                }
                let child = ActivationEdge { caller, marker };
                let activation = OutlineActivation { scope, parent: budget.parent, roots, continues: false };
                if edges.insert(child, activation).is_some() {
                    return Err(invalid("selected histogram activation was duplicated"));
                }
            }
        }
    }
    Ok(edges)
}

fn selected_source_body<'a>(
    bodies: &[(FuncId, &'a FunctionFacts)],
    contains: impl Fn(&ProductionOperands) -> bool,
) -> Result<Option<(FuncId, &'a FunctionFacts)>, Error> {
    let mut matches = bodies.iter().copied().filter(|(_, facts)| contains(&facts.production));
    let result = matches.next();
    if matches.next().is_some() {
        Err(invalid("selected continuation duplicated a source write"))
    } else {
        Ok(result)
    }
}

fn bind_source_mutation(
    ledger: &mut production_join::Ledger,
    bodies: &[(FuncId, &FunctionFacts)],
    declarations: &ModuleDeclarations,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    parents: &BTreeMap<u32, Option<u32>>,
    site: u32,
    scope: Option<u32>,
    width: u8,
    copied: crate::native_artifact::program::compact_invocation::production_work::Expr,
    zero: crate::native_artifact::program::compact_invocation::production_work::Expr,
) -> Result<(), Error> {
    let at = super::production_marks::span_writable(site)
        .ok_or_else(|| invalid("writable source site has no selected identity"))?.bits();
    let writable = selected_source_body(bodies, |operands| {
        operands.span_writables.contains_key(&at) || operands.pruned_writables.contains(&at)
    })?;
    let private = selected_source_body(bodies, |operands| operands.private_stores.contains_key(&site))?;
    if let Some((_, facts)) = writable {
        ledger.writable(facts, declarations, definitions, parents, site, scope, width, copied)?;
    } else if private.is_none() {
        let accounted = super::production_marks::phase_access(site, true).is_some_and(|marker| {
            std::iter::successors(Some(scope), |scope| scope.and_then(|id| parents.get(&id).copied()))
                .take(parents.len() + 1)
                .any(|scope| {
                    let site = production::MemorySite { scope, marker };
                    ledger.memory.get(&site).is_some_and(|effect| effect.shape.opcode.can_store() && effect.shape.bytes == width)
                        || ledger.fused_phase_stores.get(&site) == Some(&width)
                })
        });
        if !accounted {
            eprintln!("compact-stage: source mutation {site} has no selected writable route in scope {scope:?}");
            return Err(invalid("selected mutation lacks its current writable owner"));
        }
    }
    if let Some((_, facts)) = private {
        for &marker in &facts.production.private_stores[&site] {
            ledger.owner_memory(facts, parents, scope, marker)?;
        }
    }
    let stores = selected_source_body(bodies, |operands| operands.scalar_stores.contains_key(&site))?;
    let owners = selected_source_body(bodies, |operands| operands.span_owner_moves.contains_key(&site))?;
    if let Some((_, facts)) = stores {
        ledger.scalar_writes(facts, parents, site, scope)?;
    }
    if let Some((_, facts)) = owners {
        ledger.append_owner_move(facts, declarations, parents, site, scope, facts.production.span_owner_moves[&site], zero)?;
    }
    Ok(())
}

/// Bound each selected query from its source loop budgets. Every nested
/// search in the private packet has a constant per-activation rank.
fn prepared_query_cost(
    body: &FunctionFacts,
    query: &super::nested_table::Query,
    loops: &BTreeMap<u32, production::Loop>,
    dag: &crate::native_artifact::program::compact_invocation::production_work::WorkDag,
) -> Result<u64, Error> {
    use production::Visits;
    if !body.production.query_leaf || body.unmodeled_effect.is_some()
        || body.frame > 32 * 1024 || !body.production.owner_accesses.is_empty()
    {
        eprintln!("compact-stage: prepared query {} leaf={} frame={} effect={:?}",
            query.scope, body.production.query_leaf, body.frame, body.unmodeled_effect);
        return Err(invalid("prepared match query has effects outside its read-only packet"));
    }
    let parents = loops.iter().map(|(&id, scope)| (id, scope.parent)).collect();
    let mut reads = production_join::Ledger::default();
    reads.indexed_reads(body, &parents)?;
    if body.memory.values().flatten().any(|access| {
        !body.production.indexed_reads.contains_key(&access.marker)
            && !body.production.packed_reads.contains_key(&access.marker)
            && access.phase_scope.is_none()
    }) {
        return Err(invalid("prepared query has an unbound read"));
    }
    for cycle in &body.cycles {
        let id = body.source_scope(cycle.id);
        let parent = cycle.parent.map_or(query.scope, |p| body.source_scope(p));
        if !loops.get(&id).is_some_and(|scope| scope.parent == Some(parent)) {
            return Err(invalid("selected match query changed its certified loop parent"));
        }
    }
    let visits = |id| match loops.get(&id) {
        Some(production::Loop { parent, visits: Visits::PerActivation(bound) }) =>
            dag.constant_value(*bound).map(|n| (*parent, n)),
        _ => None,
    };
    body.blocks.iter().try_fold(0, |work, block| {
        let mut scope = block.scope.map(|id| body.source_scope(id));
        let mut cost = block.instructions;
        let mut depth = 0;
        while let Some(id) = scope.filter(|&id| id != query.scope) {
            let (parent, n) = visits(id).ok_or_else(|| invalid("match query loop lacks a fixed visit bound"))?;
            cost = cost.checked_mul(n).ok_or_else(|| invalid("match query work overflows"))?;
            scope = parent;
            depth += 1;
            if scope.is_none() || depth > body.cycles.len() {
                return Err(invalid("match query escaped its source activation"));
            }
        }
        add(work, cost)
    })
}

/// Charge the optional workers separately from the original root activation.
fn bind_history_launch(
    adapter: FuncId,
    root: &super::Root,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    source: &mut super::production_entry::ProductionEntry,
    selected: &mut production::SelectedWork,
    loops: &BTreeMap<u32, production::Loop>,
    sizes: &BTreeMap<FuncId, u64>,
) -> Result<(), Error> {
    use crate::native_artifact::compact_runtime::HOST_SCOPE_STACK;
    use super::super::prepared_matches::Use;
    use crate::native_artifact::program::compact_invocation::production_work::Op;
    use super::production_marks::Role;

    let outer = definitions.get(&adapter).ok_or_else(|| invalid("history adapter lacks selected facts"))?
        .as_ref().map_err(Clone::clone)?;
    let (worker, launch) = match (&root.history_worker, &outer.production.history_launch) {
        (None, None) => return Ok(()),
        (Some(worker), Some(launch)) => (worker, launch),
        _ => return Err(invalid("selected adapter changed its history launch")),
    };
    let source_ports = source.history_packets();
    if !source_ports.values().any(|&(port, proof)| port == worker.port && proof.permits(worker.layout))
        || launch.layout != Operand::Constant(worker.layout.packed())
        || worker.port >= 2
        || launch.entry != root.function || launch.fill != worker.fill
        || launch.table != root.prepared_matches.map(|scan| scan.table.as_u32())
        || launch.queries != root.prepared_matches.map(|scan| scan.query_bodies)
        || launch.data != Operand::Read(Role::AdapterLoad.marker(worker.port * 3))
        || launch.length != Operand::Read(Role::AdapterLoad.marker(worker.port * 3 + 1))
    {
        return Err(invalid("sliding history does not borrow the root's certified byte input"));
    }
    if source_ports.values().any(|&(port, proof)| port != worker.port || !proof.permits(worker.layout)) {
        return Err(invalid("sliding history cannot join independent input loans"));
    }
    let encoder = root.terminal.as_ref().map_or(root.function, |terminal| terminal.fallback());
    let encoder = definitions.get(&encoder)
        .ok_or_else(|| invalid("sliding history lacks its selected encoder"))?
        .as_ref().map_err(Clone::clone)?;
    if !encoder.production.history_fills.values().any(|&fill| fill == worker.fill) {
        return Err(invalid("sliding history launched a fill absent from the selected encoder"));
    }
    let body = definitions.get(&worker.fill).ok_or_else(|| invalid("sliding history lacks its fill body"))?
        .as_ref().map_err(Clone::clone)?;
    if !body.production.history_leaf || body.unmodeled_effect.is_some()
        || !body.production.owner_accesses.is_empty() || body.cycles.len() > 1
        || body.frame > 32 * 1024
    {
        return Err(invalid("sliding history fill requires effects outside its worker packet"));
    }

    let length = source.dag.row_length(worker.port, crate::native_artifact::CompactPortKind::U8)
        .ok_or_else(|| invalid("history worker input lacks its original length"))?;
    let tile = worker.layout.tile as u64;
    let pages = source.dag.with_constant(Op::FloorDivide, length, tile)
        .ok_or_else(|| invalid("history page count exceeds the work DAG"))?;
    let terminal_pages = source.dag.constant(4);
    let pages = source.dag.binary(Op::Add, pages, terminal_pages)
        .ok_or_else(|| invalid("history terminal pages exceed the work DAG"))?;
    // Each stripe starts with two preceding pages. Even for a single-page
    // stripe the number of worker fills is at most three per prepared page.
    // A complete fill advances its single loop at least one byte per visit.
    let calls = body.instructions.checked_mul(tile + 1)
        .and_then(|work| work.checked_mul(3))
        .and_then(|work| work.checked_add(192 * worker.layout.row as u64))
        .ok_or_else(|| invalid("history worker cost overflows"))?;
    let prepared = if let Some([primary, lazy, estimator]) = launch.queries {
        let scan = source.prepared_scan().ok_or_else(|| invalid("selected query lacks a prepared scan proof"))?;
        let [seek, lookahead] = scan.queries.as_ref().ok_or_else(|| invalid("prepared scan lacks both read-only queries"))?;
        if !scan.layout.permits(worker.layout) || scan.port != worker.port || primary == lazy
            || encoder.production.prepared_calls.len() != 2
            || !encoder.production.prepared_calls.values().any(|&call| call == (scan.initialize, Use::Pin))
            || !encoder.production.prepared_calls.values().any(|&call| call == (scan.header, Use::Apply))
        {
            return Err(invalid("selected prepared scan changed its source loan or call positions"));
        }
        let mut query_work = 0;
        for (id, query) in [(primary, seek), (lazy, lookahead)] {
            let body = definitions.get(&id).ok_or_else(|| invalid("prepared query lacks selected facts"))?
                .as_ref().map_err(Clone::clone)?;
            query_work = add(query_work, prepared_query_cost(body, query, loops, &source.dag)?)?;
            selected.calls.bodies.entry(id).or_default();
        }
        let sample_body = definitions.get(&estimator)
            .ok_or_else(|| invalid("missing selected page estimator"))?.as_ref().map_err(Clone::clone)?;
        let proof = &scan.sample;
        // The sampler has one borrowed byte load, one indexed write to
        // its own stack row, a scalar reduction read and an immutable
        // lookup. Require exactly those byte effects after selection.
        let mut accesses = BTreeMap::new();
        for fact in sample_body.memory.values().flatten() {
            if fact.shape.bytes != 1 || fact.shape.offset != 0
                || accesses.insert(fact.marker, fact.shape.opcode.can_store()).is_some()
            {
                return Err(invalid("page estimator changed a certified byte access"));
            }
        }
        let expected = [false, true, false, false].into_iter().enumerate()
            .map(|(lane, store)| (super::production_marks::prepared_match_lane(lane).bits(), store))
            .collect::<BTreeMap<_, _>>();
        if sample_body.unmodeled_effect.is_some() || accesses != expected {
            return Err(invalid("page estimator did not retain the certified read and write effects"));
        }
        if sample_body.frame > 32 * 1024
            || sample_body.blocks.iter().any(|b| !b.calls.is_empty())
            || sample_body.cycles.len() != 2
            || ![proof.tail, proof.sum].iter().all(|id| sample_body.cycles.iter()
                .any(|cycle| cycle.id == *id && cycle.parent.is_none()))
        {
            return Err(invalid("page estimator lost its two bounded source traversals"));
        }
        // One private invocation per attempted fill. Its two serial loops
        // visit at most the clipped input and the initialized reduction interval.
        let visits = tile.min(proof.limit).checked_add(proof.end - proof.first)
            .and_then(|n| n.checked_add(3)).ok_or_else(|| invalid("page sample extent overflow"))?;
        let sample = sample_body.instructions.checked_mul(visits)
            .ok_or_else(|| invalid("page sample work overflow"))?;
        selected.calls.bodies.entry(estimator).or_default();
        query_work
            .checked_mul(tile)
            .and_then(|work| work.checked_add(256 * tile))
            .and_then(|work| work.checked_add(sample))
            // One two-way forecast at publication and at most one update per page.
            .and_then(|work| work.checked_add(256))
            .ok_or_else(|| invalid("prepared page work overflows"))?
    } else {
        if !encoder.production.prepared_calls.is_empty() {
            return Err(invalid("prepared match call lacks its scoped worker"));
        }
        0
    };
    let per_page = source.dag.constant(add(calls, prepared)?);
    let work = source.dag.binary(Op::Multiply, pages, per_page)
        .ok_or_else(|| invalid("history worker cost exceeds the work DAG"))?;
    selected.dynamic = source.dag.binary(Op::Add, selected.dynamic, work)
        .ok_or_else(|| invalid("history work sum exceeds the work DAG"))?;
    selected.calls.check_sizes(sizes)?;
    selected.calls.bodies.entry(adapter).or_default().invoke(root.function, HOST_SCOPE_STACK);
    Ok(())
}

fn bind_striped_index(
    root: &super::Root,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    source: &mut super::production_entry::ProductionEntry,
    selected: &mut production::SelectedWork,
    sizes: &BTreeMap<FuncId, u64>,
) -> Result<(), Error> {
    use crate::native_artifact::compact_runtime::{
        INDEX_BUCKETS, INDEX_INPUT_MAX, INDEX_INPUT_MIN,
    };
    use crate::native_artifact::program::compact_invocation::production_work::Op;

    let body = root.terminal.as_ref().map_or(root.function, |terminal| terminal.fallback());
    let facts = definitions.get(&body).ok_or_else(|| invalid("striped index lacks selected body facts"))?
        .as_ref().map_err(Clone::clone)?;
    let (site, kernels, epoch) = match (root.striped_index, facts.production.striped_index) {
        (None, None) => return Ok(()),
        (Some(expected), Some((_, site, bound, epoch))) if expected == bound => (site, bound, epoch),
        _ => return Err(invalid("selected striped index changed its source launch")),
    };
    let proof = source.striped_index().filter(|proof| proof.initialize == site && proof.window as i64 == epoch)
        .ok_or_else(|| invalid("striped index lacks its proved epoch and byte loan"))?;
    let [seed, fill] = kernels.map(|id| {
        let work = definitions.get(&id)?.as_ref().ok()?.production.index_epoch_instructions?;
        Some((id, work))
    });
    let (seed, fill) = seed.zip(fill).ok_or_else(|| invalid("striped index lost a checked epoch body"))?;

    for (id, _) in [seed, fill] {
        selected.calls.bodies.entry(id).or_default();
    }
    selected.calls.check_sizes(sizes)?;
    let dag = &mut source.dag;
    let length = dag.row_length(proof.input_port, crate::native_artifact::CompactPortKind::U8)
        .ok_or_else(|| invalid("striped index lacks its checked input extent"))?;
    let maximum = dag.constant(INDEX_INPUT_MAX as u64);
    let bounded = dag.binary(Op::Minimum, length, maximum)
        .ok_or_else(|| invalid("striped index extent exceeds the work DAG"))?;
    let one = dag.constant(1);
    let first = dag.with_constant(Op::SaturatingSubtract, length, INDEX_INPUT_MIN as u64 - 1)
        .ok_or_else(|| invalid("striped index threshold exceeds the work DAG"))?;
    let possible = dag.binary(Op::Minimum, first, one)
        .ok_or_else(|| invalid("striped index eligibility exceeds the work DAG"))?;
    // Each output position has at most one fill visit. Reconstructing
    // three preceding epochs adds the only repeated source reads. The
    // allowance also includes loop exits, rebasing, zeroing and joins.
    // A shorter epoch revisits the same halfword head table more often.
    let rebase = (INDEX_BUCKETS as u64).div_ceil(proof.window).checked_mul(8)
        .ok_or_else(|| invalid("striped rebase work overflows"))?;
    let per_byte = dag.constant(add(add(fill.1, 192)?, rebase)?);
    let variable = dag.binary(Op::Multiply, bounded, per_byte)
        .ok_or_else(|| invalid("striped index loop work exceeds the work DAG"))?;
    let overhead = seed.1.checked_mul(3 * (proof.window + 1))
        .and_then(|work| work.checked_add(8 * INDEX_BUCKETS as u64 + 4096))
        .ok_or_else(|| invalid("striped index setup work overflows"))?;
    let overhead = dag.constant(overhead);
    let work = dag.binary(Op::Add, variable, overhead)
        .and_then(|work| dag.binary(Op::Multiply, work, possible))
        .ok_or_else(|| invalid("striped index setup exceeds the work DAG"))?;
    selected.dynamic = dag.binary(Op::Add, selected.dynamic, work)
        .ok_or_else(|| invalid("striped index total work exceeds the work DAG"))?;
    Ok(())
}

// The object module computes this size map by following relocations from
// the checked adapter. A compiled but unreferenced phase alternative is
// absent from the emitted object and cannot contribute selected effects.
fn retained_bodies<'a>(
    definitions: &'a BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    sizes: &'a BTreeMap<FuncId, u64>,
    private_queries: &'a [FuncId],
) -> impl Iterator<Item = &'a FunctionFacts> {
    sizes.keys().filter(|id| !private_queries.contains(id))
        .filter_map(|id| definitions.get(id)?.as_ref().ok())
}

pub(in crate::native_artifact::program::compact) fn compose_production(
    adapter: FuncId,
    root: &super::Root,
    definitions: &BTreeMap<FuncId, Result<FunctionFacts, Error>>,
    declarations: &ModuleDeclarations,
    sizes: &BTreeMap<FuncId, u64>,
    cc: CallConv,
    source: &mut super::production_entry::ProductionEntry,
    capacity_aware: bool,
    mut observation: Option<&mut serde_json::Value>,
) -> Result<production::SelectedWork, Error> {
    let zero = source.dag.constant(0);
    use super::production_entry::Source;
    // The scoped provider invokes these separately on its own borrowed rows.
    // Their reads and work are validated when binding the worker launch.
    let private_queries = root.prepared_matches.map(|worker| worker.query_bodies);
    let ordinary_bodies = || retained_bodies(definitions, sizes, private_queries.as_slice().as_flattened());
    let mut materialized_collections = BTreeSet::new();
    let (loops, outlines, ledger) = match &source.source {
        Source::Join(join, _) => (
            BTreeMap::new(), BTreeMap::new(), production_join::bind(adapter, root.function, definitions, declarations, join, capacity_aware, zero)?,
        ),
        looped => {
            let mut ledger = production_join::Ledger::default();
            let facts = definitions.get(&adapter).ok_or_else(|| invalid("selected production adapter lacks resource facts"))?
                .as_ref().map_err(Clone::clone)?;
            ledger.adapter(facts, root.function, capacity_aware)?;
            let selected_entry = if let Some(terminal) = &root.terminal {
                let facts = definitions.get(&root.function)
                    .ok_or_else(|| invalid("selected terminal root lacks resource facts"))?
                    .as_ref().map_err(Clone::clone)?;
                ledger.terminal(facts, root.function, terminal, &mut source.dag)?;
                terminal.fallback()
            } else {
                root.function
            };
            let facts = definitions.get(&selected_entry)
                .ok_or_else(|| invalid("selected production body lacks resource facts"))?
                .as_ref().map_err(Clone::clone)?;
            ledger.loan_packet(facts)?;
            ledger.publication_packet(facts, declarations, zero)?;
            let continued_bodies = root.continuation_bodies.iter()
                .filter(|(key, _)| !facts.production.pruned_continuations.contains(key))
                .filter_map(|(&(callee, _), body)| Some((callee, body.as_ref().ok()?)))
                .collect::<Vec<_>>();
            let write_bodies = std::iter::once((selected_entry, facts))
                .chain(continued_bodies.iter().copied()).collect::<Vec<_>>();
            if let Some(report) = observation.as_deref_mut() {
                let omitted = definitions.iter().filter(|(id, _)| !sizes.contains_key(id))
                    .filter_map(|(id, summary)| {
                        let facts = summary.as_ref().ok()?;
                        let markers = facts.memory.values().flatten().map(|access| access.marker)
                            .collect::<BTreeSet<_>>();
                        (!markers.is_empty()).then(|| serde_json::json!({
                            "function": id.as_u32(), "markers": markers,
                        }))
                    }).collect::<Vec<_>>();
                if !omitted.is_empty() {
                    report["production_unlinked_memory"] = omitted.into();
                }
                report["production_selected_packed_reads"] = serde_json::json!(
                    ordinary_bodies()
                        .flat_map(|facts| &facts.production.packed_reads)
                        .map(|(marker, read)| serde_json::json!({
                            "marker": marker, "scope": read.scope, "width": read.width,
                            "members": read.members, "continuation": read.continuation,
                            "matrix": read.matrix.map(|id| id.as_u32()),
                        }))
                        .collect::<Vec<_>>()
                );
                let eliminated = ordinary_bodies()
                    .chain(continued_bodies.iter().map(|&(_, facts)| facts))
                    .flat_map(|facts| &facts.production.eliminated_packs)
                    .map(|(marker, (reason, read))| serde_json::json!({
                        "marker": marker, "reason": reason, "scope": read.scope, "width": read.width,
                        "members": read.members, "continuation": read.continuation,
                        "matrix": read.matrix.map(|id| id.as_u32()),
                    }))
                    .collect::<Vec<_>>();
                if !eliminated.is_empty() {
                    report["production_eliminated_packed_reads"] = eliminated.into();
                }
                report["production_forwarded_reads"] = serde_json::json!(
                    ordinary_bodies()
                        .chain(continued_bodies.iter().map(|&(_, facts)| facts))
                        .flat_map(|facts| &facts.production.forwarded_reads)
                        .collect::<Vec<_>>()
                );
                report["production_pruned_reads"] = serde_json::json!(
                    ordinary_bodies()
                        .flat_map(|facts| &facts.production.pruned_reads)
                        .collect::<Vec<_>>()
                );
                report["production_publication_packet"] = serde_json::json!(source.publication());
            }
            let (mut loops, collections, writables) = match looped {
                Source::Scan(scan) => {
                    for (scope, row) in scan.empty_allocations() {
                        ledger.empty_allocation(facts, declarations, scope, row, &source.dag, zero, false)?;
                    }
                    let writables = scan.direct_writables().map(|(site, scope, width, copied, _)| (site, scope, width, copied));
                    (scan.budgets(&mut source.dag)?, scan.materialized_collections().collect::<Vec<_>>(), writables.collect::<Vec<_>>())
                }
                Source::Writer(writer) => {
                    let allocations = writer.empty_allocations().collect::<Vec<_>>();
                    for &(scope, row) in &allocations {
                        ledger.empty_allocation(facts, declarations, scope, row, &source.dag, zero,
                            writer.observed_request(row.row.at))?;
                    }
                    if let Some(report) = observation.as_deref_mut() {
                        report["production_selected_allocations"] = serde_json::json!(allocations);
                    }
                    let collections = writer.materialized_collections()
                        .map(|(scope, header, parent, row)| (scope, header, parent, row, None))
                        .collect();
                    (writer.budgets(&mut source.dag)?, collections, writer.direct_writables().collect())
                }
                Source::Join(..) => unreachable!(),
            };
            let parents = loops.iter().map(|(&id, scope)| (id, scope.parent)).collect();
            for body in ordinary_bodies()
                .chain(continued_bodies.iter().map(|&(_, facts)| facts))
            {
                ledger.indexed_reads(body, &parents)?;
            }
            if !ledger.exit_reads.is_empty() && let Some(report) = observation.as_deref_mut() {
                report["production_exit_reads"] = serde_json::json!(
                    ledger.exit_reads.iter().map(|&(marker, source, selected)| serde_json::json!({
                        "marker": marker, "source_scope": source, "selected_scope": selected,
                    })).collect::<Vec<_>>()
                );
            }
            for (site, scope, width, copied) in writables {
                bind_source_mutation(&mut ledger, &write_bodies, declarations, definitions,
                    &parents, site, scope, width, copied, zero)?;
            }
            let mut materialized = Vec::new();
            for (scope, header, parent, row, phase) in collections {
                if ledger.zero_collection(facts, declarations, scope, header, parent, row, phase, &mut source.dag)? {
                    loops.remove(&scope).ok_or_else(|| invalid("selected collection lost its source loop"))?;
                    materialized_collections.insert(scope);
                    materialized.push(serde_json::json!({"scope": scope, "header": header, "row": row}));
                }
            }
            if let Some(report) = observation.as_deref_mut() {
                report["production_materialized_collections"] = serde_json::json!(materialized);
            }
            for body in ordinary_bodies()
                .chain(continued_bodies.iter().map(|&(_, facts)| facts))
            {
                ledger.last_use_retirements(body, declarations, &parents, zero)?;
                for (&marker, &scope) in &body.production.owner_accesses {
                    ledger.owner_memory(body, &parents, scope, marker)?;
                }
            }
            let spans = source.spans();
            for span in &spans {
                let marker = super::production_marks::span_copy(span.site)
                    .ok_or_else(|| invalid("append source site has no selected identity"))?.bits();
                let (entry, copy) = selected_source_body(&write_bodies, |operands| operands.spans.contains_key(&marker))?
                    .ok_or_else(|| invalid("selected append is missing the certified copy"))?;
                ledger.append_span(copy, entry, declarations, &parents, span)?;
                bind_source_mutation(&mut ledger, &write_bodies, declarations, definitions,
                    &parents, span.site, span.scope, span.width, span.maximum_prefix_bytes, zero)?;
            }
            if let Some(report) = observation.as_deref_mut() {
                report["production_bound_spans"] = serde_json::json!(spans.len());
                report["production_bound_span_owners"] = serde_json::json!(facts.production.span_owner_moves.keys().copied().collect::<Vec<_>>());
            }
            let outlines = production_outlines(facts, definitions, source, &loops, &root.outline_packets)?;
            if let Some(report) = observation.as_deref_mut() {
                report["production_outline_calls"] = serde_json::json!(outlines.len());
            }
            (loops, outlines, ledger)
        }
    };
    let mut selected = production::compose(
        adapter, definitions, &root.continuation_bodies, declarations, &loops,
        &materialized_collections, &outlines, &ledger.effects,
        &ledger.memory, &ledger.copies, &ledger.terminal_writes, sizes, cc, &mut source.dag,
    )?;
    bind_history_launch(adapter, root, definitions, source, &mut selected, &loops, sizes)?;
    bind_striped_index(root, definitions, source, &mut selected, sizes)?;
    if let Some(report) = observation {
        if let Some(worker) = root.history_worker {
            report["sliding_history"] = serde_json::json!({
                "input_port": worker.port,
                "fill": worker.fill.as_u32(),
                "prepared_queries": root.prepared_matches.map(|scan| scan.query_bodies.map(FuncId::as_u32)),
            });
        }
        if let Some(kernels) = root.striped_index {
            report["striped_index"] = serde_json::json!({
                "epoch_bodies": kernels.map(FuncId::as_u32),
                "source": source.striped_index(),
            });
        }
        report["production_selected"] = serde_json::json!({
            "helpers": ledger.effects.len(), "memory": ledger.memory.len(),
            "copies": ledger.copies.len(), "fixed": selected.fixed, "root": selected.dynamic,
            "forwarded_owner_loads": ledger.forwarded_owner_loads,
            "expressions": source.dag.records(),
        });
    }
    Ok(selected)
}
