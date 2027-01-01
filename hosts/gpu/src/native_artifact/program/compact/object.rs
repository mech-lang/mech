//! Select the compact Object's native definitions before writing them.

use super::checked_entry::resources::{self, ResourceModule};
use super::profile_inputs::SelectedProfiles;
use crate::native_artifact::codegen::compilation_inputs::CompilationInputs;
use cranelift_codegen::{Context, control::ControlPlane, ir, ir::Signature, isa::TargetIsa};
use cranelift_module::{
    DataDescription, DataId, FuncId, FuncOrDataId, Linkage, Module, ModuleDeclarations,
    ModuleError, ModuleReloc, ModuleRelocTarget, ModuleResult,
};
use cranelift_object::{ObjectModule, ObjectProduct};
use std::collections::{BTreeMap, BTreeSet};

use super::phase_layout;
use super::super::footprint::Activation;
use crate::native_artifact::NativeCompileError;
#[path = "object_stack.rs"]
mod stack;

struct Text {
    alignment: u64,
    frame: Option<Result<u64, NativeCompileError>>,
    activation: Activation,
    bytes: Box<[u8]>,
    relocs: Vec<ModuleReloc>,
}

// The experiment retains only small legalized private CLIF bodies.
const MAX_INLINE_BYTES: usize = 2048;
const MAX_INLINE_VALUES: usize = 12_000;
const MAX_INLINE_BODIES: usize = 24;

enum Body {
    Text(Text),
    Data(DataDescription),
}

#[derive(Clone, Copy, Default)]
pub(in crate::native_artifact::program) enum DirectRuntimeCalls {
    #[default]
    Disabled,
    Allocation,
    AllocationAndByteAppends,
    Free,
    All,
}

impl DirectRuntimeCalls {
    pub(super) fn declare_in(
        &self,
        declarations: &ModuleDeclarations,
        id: FuncId,
        f: &mut ir::Function,
    ) -> ir::FuncRef {
        let decl = declarations.get_function_decl(id);
        let signature = f.import_signature(decl.signature.clone());
        let name = f.declare_imported_user_function(ir::UserExternalName {
            namespace: 0,
            index: id.as_u32(),
        });
        // These providers are linked into the compact AArch64 Object's host.
        // Let the linker resolve a branch relocation to each provider.
        let direct = decl.linkage == Linkage::Import && self.includes(decl.name.as_deref());
        f.import_function(ir::ExtFuncData {
            name: ir::ExternalName::user(name),
            signature,
            colocated: decl.linkage.is_final() || direct,
            patchable: false,
        })
    }
    fn includes(&self, name: Option<&str>) -> bool {
        match name {
            Some(
                "mech_compact_allocate"
                | "mech_compact_allocate_reusable"
                | "mech_compact_allocate_backing"
                | "mech_compact_allocate_f64_output_pair"
                | "mech_compact_allocate_inline_f64_output_pair"
                | "mech_compact_allocate_owned_inline_f64_output_pair"
                | "mech_compact_allocate_owned_inline_f64_output"
                | "mech_compact_allocate_owned_row_product_output"
                | "mech_compact_allocate_owned_dense_product_output"
                | "mech_compact_allocate_checked_inline_f64_output"
                | "mech_compact_allocate_exact_borrowed_product_output"
                | "mech_compact_allocate_f64_output_group"
                | "mech_compact_allocate_inline_f64_output_group"
                | "mech_compact_writable"
                | "mech_compact_writable_scalar"
                | "mech_compact_writable_scalar_backing"
                | "mech_compact_writable_inline_f64",
            ) => {
                matches!(
                    self,
                    Self::Allocation | Self::AllocationAndByteAppends | Self::All
                )
            }
            Some("mech_compact_finish_byte_appends") => {
                matches!(self, Self::AllocationAndByteAppends)
            }
            Some("mech_compact_free") => matches!(self, Self::Free | Self::All),
            Some(
                "mech_compact_release_owner"
                | "mech_compact_release_nullable"
                | "mech_compact_release_two"
                | "mech_compact_release_three"
                | "mech_compact_release_four",
            ) => !matches!(self, Self::Disabled),
            _ => false,
        }
    }
}

/// Phases may compile alternative bodies while selecting a call target. Keep
/// their bytes and relocations so unused alternatives never need Object symbols.
pub(in crate::native_artifact::program) struct PreparedObject {
    object: ObjectModule,
    compiler_inputs: CompilationInputs,
    selected_profiles: SelectedProfiles,
    declarations: ModuleDeclarations,
    declaration_order: Vec<FuncOrDataId>,
    definition_order: Vec<FuncOrDataId>,
    bodies: BTreeMap<FuncOrDataId, Body>,
    direct_runtime_calls: DirectRuntimeCalls,
    checked_record: Option<(DataId, String)>,
    checked_calls: Option<super::checked_entry::resources::SelectedCalls>,
    laid_out: BTreeSet<FuncId>,
    summaries: Option<
        BTreeMap<
            FuncId,
            Result<
                super::checked_entry::resources::FunctionFacts,
                crate::native_artifact::NativeCompileError,
            >,
        >,
    >,
    inline_bodies: Option<BTreeMap<FuncId, ir::Function>>,
    production_scopes: bool,
    production_sites: Option<std::sync::Arc<super::checked_entry::provenance::LoopSites>>,
}

impl PreparedObject {
    pub(in crate::native_artifact::program) fn new(
        object: ObjectModule,
        compiler_inputs: &CompilationInputs,
        selected_profiles: &SelectedProfiles,
    ) -> Self {
        Self {
            object,
            compiler_inputs: compiler_inputs.clone(),
            selected_profiles: selected_profiles.clone(),
            declarations: ModuleDeclarations::default(),
            declaration_order: Vec::new(),
            definition_order: Vec::new(),
            bodies: BTreeMap::new(),
            direct_runtime_calls: DirectRuntimeCalls::Disabled,
            checked_record: None,
            checked_calls: None,
            laid_out: BTreeSet::new(),
            summaries: None,
            production_scopes: false,
            production_sites: None,
            inline_bodies: compiler_inputs
                .var_os("MECH_COMPACT_INLINE_SINGLE_CALLS")
                .map(|_| BTreeMap::new()),
        }
    }

    pub(in crate::native_artifact::program) fn enable_checked_resources(&mut self) {
        self.summaries = Some(BTreeMap::new());
    }
    pub(super) fn export_record(
        &mut self,
        id: DataId,
        symbol: &str,
        calls: super::checked_entry::resources::SelectedCalls,
    ) {
        self.checked_record = Some((id, symbol.to_owned()));
        self.checked_calls = Some(calls);
    }
    pub(super) fn resource_totals(
        &mut self,
        entry: FuncId,
        sites: &BTreeSet<u32>,
        bounded: Option<&super::checked_entry::provenance::LoopSites>,
        observation: Option<&mut serde_json::Value>,
    ) -> Result<super::checked_entry::resources::Totals, crate::native_artifact::NativeCompileError>
    {
        let sizes = self.resource_sizes(entry)?;
        super::checked_entry::resources::compose(
            entry,
            self.summaries.as_ref().expect("checked emission"),
            &self.declarations,
            sites,
            bounded,
            &sizes,
            self.isa().default_call_conv(),
            observation,
        )
    }

    pub(super) fn production_totals(
        &mut self,
        adapter: FuncId,
        root: &super::checked_entry::Root,
        source: &mut super::checked_entry::production_entry::ProductionEntry,
        capacity_aware: bool,
        observation: Option<&mut serde_json::Value>,
    ) -> Result<super::checked_entry::resources::production::SelectedWork, crate::native_artifact::NativeCompileError> {
        let sizes = self.resource_sizes(adapter)?;
        super::checked_entry::resources::compose_production(
            adapter, root, self.summaries.as_ref().expect("checked emission"),
            &self.declarations, &sizes, self.isa().default_call_conv(), source, capacity_aware, observation,
        )
    }

    pub(super) fn resource_sizes(&mut self, entry: FuncId) -> Result<BTreeMap<FuncId, u64>, crate::native_artifact::NativeCompileError> {
        let retained = self
            .reachable_from(vec![FuncOrDataId::Func(entry)])
            .map_err(crate::native_artifact::compiler::backend)?;
        self.retained_sizes(&retained)
    }

    fn retained_sizes(&mut self, retained: &BTreeSet<FuncOrDataId>) -> Result<BTreeMap<FuncId, u64>, NativeCompileError> {
        let mut sizes = BTreeMap::new();
        let profiles = (self.isa().name() == "aarch64"
            && self.isa().flags().enable_regalloc_spill_pairs())
        .then(|| phase_layout::profiles(&self.compiler_inputs))
        .flatten();
        for &id in retained {
            // The adapter, evaluator and projection validate data from their
            // own roots before we construct the compiler-owned public record.
            if self.summaries.is_some() && self.checked_record.is_none()
                && let FuncOrDataId::Data(data) = id
            {
                let decl = self.declarations.get_data_decl(data);
                if decl.linkage != Linkage::Local || decl.writable || decl.tls {
                    return Err(super::checked_entry::invalid(
                        "unsupported external or mutable compact data",
                    ));
                }
                if let Some(Body::Data(body)) = self.bodies.get(&id)
                    && !body.function_decls.is_empty()
                {
                    return Err(super::checked_entry::invalid(
                        "generated data contains an unaccounted callable",
                    ));
                }
            }
            if let (FuncOrDataId::Func(id), Some(Body::Text(text))) = (id, self.bodies.get_mut(&id))
            {
                let decl = self.declarations.get_function_decl(id);
                if let (Some(profiles), Some(name)) = (&profiles, &decl.name)
                    && decl.linkage == Linkage::Local
                    && self.laid_out.insert(id)
                {
                    phase_layout::pad_object_tail(
                        &self.selected_profiles,
                        profiles,
                        name,
                        &mut text.bytes,
                    )
                    .map_err(crate::native_artifact::compiler::backend)?;
                }
                sizes.insert(id, text.bytes.len() as u64);
            }
        }
        Ok(sizes)
    }
    fn inline_private_helpers(
        &self,
        id: FuncId,
        context: &mut Context,
        control: &mut ControlPlane,
    ) -> ModuleResult<()> {
        use cranelift_codegen::binemit::Reloc;

        let Some(bodies) = &self.inline_bodies else {
            return Ok(());
        };
        let outside_loops = (self
            .compiler_inputs
            .var_os("MECH_COMPACT_INLINE_SINGLE_CALLS")
            .as_deref()
            == Some(std::ffi::OsStr::new("outside-loops")))
        .then(|| {
            context.compute_cfg();
            context.compute_domtree();
            context.compute_loop_analysis();
            let function = &context.func;
            function
                .layout
                .blocks()
                .filter(|&block| context.loop_analysis.innermost_loop(block).is_none())
                .flat_map(|block| function.layout.block_insts(block))
                .filter_map(|inst| match function.dfg.insts[inst] {
                    ir::InstructionData::Call { func_ref, .. } => {
                        super::inlining::module_callee(function, func_ref)
                    }
                    _ => None,
                })
                .collect::<BTreeSet<_>>()
        });
        let Some(compiled) = context.compiled_code() else {
            return Ok(());
        };
        let mut referenced = BTreeMap::<FuncId, (usize, bool)>::new();
        for reloc in compiled.buffer.relocs() {
            let reloc = ModuleReloc::from_mach_reloc(reloc, &context.func, id);
            if let Some(FuncOrDataId::Func(target)) = symbol(&reloc.name) {
                let entry = referenced.entry(target).or_default();
                entry.0 += 1;
                entry.1 |= reloc.kind == Reloc::Arm64Call;
            }
        }
        let selected = self.once_called_helpers(bodies, &referenced, outside_loops.as_ref());
        if selected.is_empty() {
            return Ok(());
        }
        let mut candidate = context.clone_for_recompile();
        if !candidate
            .inline(super::inlining::OnceCalled {
                bodies: &selected,
                production: self.summaries.as_ref().filter(|_| self.production_scopes),
            })
            .map_err(|error| ModuleError::Backend(error.into()))?
        {
            return Ok(());
        }
        if self.production_scopes {
            super::inlining::restore_production_loops(&mut candidate.func)
                .map_err(|error| ModuleError::Backend(error.into()))?;
        }
        candidate
            .verify(self.isa())
            .map_err(|error| ModuleError::Backend(error.into()))?;
        let bytes = candidate.compile(self.isa(), control)?.buffer.data().len();
        let retained = candidate
            .compiled_code()
            .expect("compiled candidate has code")
            .buffer
            .relocs()
            .iter()
            .map(|r| ModuleReloc::from_mach_reloc(r, &candidate.func, id))
            .filter_map(|r| symbol(&r.name))
            .collect::<BTreeSet<_>>();
        let retired_bytes = selected
            .keys()
            .map(|&target| FuncOrDataId::Func(target))
            .filter(|target| !retained.contains(target))
            .filter_map(|target| match self.bodies.get(&target) {
                Some(Body::Text(text)) => Some(text.bytes.len()),
                _ => None,
            })
            .sum::<usize>();
        let baseline = compiled.buffer.data().len() + retired_bytes;
        eprintln!("compact native inline projection: {baseline} -> {bytes} bytes");
        if bytes < baseline {
            *context = candidate;
        }
        Ok(())
    }

    fn once_called_helpers<'a>(
        &self,
        bodies: &'a BTreeMap<FuncId, ir::Function>,
        referenced: &BTreeMap<FuncId, (usize, bool)>,
        outside_loops: Option<&BTreeSet<FuncId>>,
    ) -> BTreeMap<FuncId, &'a ir::Function> {
        let mut outside = BTreeSet::new();
        for body in self.bodies.values() {
            match body {
                Body::Text(text) => {
                    outside.extend(text.relocs.iter().filter_map(|r| symbol(&r.name)))
                }
                Body::Data(data) => outside.extend(data.function_decls.values().filter_map(symbol)),
            }
        }
        let names = self.compiler_inputs.var("MECH_COMPACT_INLINE_SYMBOLS").ok();
        bodies
            .iter()
            .filter(|(target, _)| {
                referenced.get(*target) == Some(&(1, true))
                    && !outside.contains(&FuncOrDataId::Func(**target))
                    && outside_loops.is_none_or(|callees| callees.contains(*target))
                    && (!self.production_scopes || self.summaries.as_ref()
                        .and_then(|summaries| summaries.get(*target))
                        .and_then(|facts| facts.as_ref().ok())
                        .is_some_and(|facts| facts.can_inline_in_production()))
                    && names.as_deref().is_none_or(|selection| {
                        self.declarations
                            .get_function_decl(**target)
                            .name
                            .as_deref()
                            .is_some_and(|name| selection.split(',').any(|symbol| symbol == name))
                    })
            })
            .map(|(&id, function)| (id, function))
            .take(8)
            .collect()
    }

    fn compile_preselected_root(
        &self,
        context: &mut Context,
        control: &mut ControlPlane,
    ) -> ModuleResult<bool> {
        let Some(bodies) = self
            .inline_bodies
            .as_ref()
            .filter(|bodies| !bodies.is_empty())
        else {
            return Ok(false);
        };
        let references_helper = context
            .func
            .layout
            .blocks()
            .flat_map(|block| context.func.layout.block_insts(block))
            .any(|inst| {
                let callee = match context.func.dfg.insts[inst] {
                    ir::InstructionData::Call { func_ref, .. }
                    | ir::InstructionData::FuncAddr { func_ref, .. }
                    | ir::InstructionData::TryCall { func_ref, .. } => func_ref,
                    _ => return false,
                };
                super::inlining::module_callee(&context.func, callee)
                    .is_some_and(|callee| bodies.contains_key(&callee))
            });
        if !references_helper {
            return Ok(false);
        }
        // Use the same optimized IR that the compile-and-compare policy would
        // leave before inlining. Keep the original context for fallback.
        let mut prepared = context.clone_for_recompile();
        let mut control_for_candidate = control.clone();
        let isa = self.isa();
        prepared
            .verify_if(isa)
            .and_then(|()| prepared.optimize(isa, &mut control_for_candidate))
            .map_err(|error| ModuleError::Backend(error.into()))?;
        let function = &prepared.func;
        let mut referenced = BTreeMap::<FuncId, (usize, bool)>::new();
        for inst in function
            .layout
            .blocks()
            .flat_map(|block| function.layout.block_insts(block))
        {
            let (callee, call) = match function.dfg.insts[inst] {
                ir::InstructionData::Call {
                    opcode, func_ref, ..
                } => (func_ref, opcode == ir::Opcode::Call),
                ir::InstructionData::FuncAddr { func_ref, .. }
                | ir::InstructionData::TryCall { func_ref, .. } => (func_ref, false),
                _ => continue,
            };
            if let Some(target) = super::inlining::module_callee(function, callee) {
                let external = &function.dfg.ext_funcs[callee];
                let entry = referenced.entry(target).or_default();
                entry.0 += 1;
                entry.1 |= call && external.colocated && !external.patchable;
            }
        }
        let selected = self.once_called_helpers(bodies, &referenced, None);
        if selected.is_empty() {
            return Ok(false);
        }
        let mut candidate = prepared.into_recompile();
        if self
            .compiler_inputs
            .var_os("MECH_COMPACT_ROUTE_DUMP")
            .is_some()
        {
            candidate.set_disasm(true);
        }
        if !candidate
            .inline(super::inlining::OnceCalled {
                bodies: &selected,
                production: self.summaries.as_ref().filter(|_| self.production_scopes),
            })
            .map_err(|error| ModuleError::Backend(error.into()))?
        {
            return Ok(false);
        }
        if self.production_scopes {
            super::inlining::restore_production_loops(&mut candidate.func)
                .map_err(|error| ModuleError::Backend(error.into()))?;
        }
        candidate
            .verify(isa)
            .map_err(|error| ModuleError::Backend(error.into()))?;
        let bytes = candidate
            .compile(isa, &mut control_for_candidate)?
            .buffer
            .data()
            .len();
        eprintln!(
            "compact native preselected inline: {} bodies, {bytes} bytes",
            selected.len()
        );
        *context = candidate;
        *control = control_for_candidate;
        Ok(true)
    }

    pub(in crate::native_artifact::program) fn direct_runtime_calls(&self) -> DirectRuntimeCalls {
        self.direct_runtime_calls
    }

    pub(in crate::native_artifact::program) fn use_direct_runtime_calls(&mut self, mode: &str) {
        if cfg!(all(target_arch = "aarch64", target_os = "macos")) && self.isa().name() == "aarch64"
        {
            self.direct_runtime_calls = match mode {
                "1" => DirectRuntimeCalls::All,
                "allocation" => DirectRuntimeCalls::Allocation,
                "allocation-and-byte-appends" => DirectRuntimeCalls::AllocationAndByteAppends,
                "free" => DirectRuntimeCalls::Free,
                _ => DirectRuntimeCalls::Disabled,
            };
        }
    }

    fn linkage(&self, id: FuncOrDataId) -> Linkage {
        match id {
            FuncOrDataId::Func(id) => self.declarations.get_function_decl(id).linkage,
            FuncOrDataId::Data(id) => self.declarations.get_data_decl(id).linkage,
        }
    }

    fn record(&mut self, id: FuncOrDataId, body: Body) -> ModuleResult<()> {
        if !self.linkage(id).is_definable() {
            return Err(ModuleError::InvalidImportDefinition(format!("{id:?}")));
        }
        if self.bodies.contains_key(&id) {
            return Err(ModuleError::DuplicateDefinition(format!("{id:?}")));
        }
        self.bodies.insert(id, body);
        self.definition_order.push(id);
        Ok(())
    }

    fn reachable(&self) -> ModuleResult<BTreeSet<FuncOrDataId>> {
        if let Some((record, _)) = &self.checked_record {
            return self.reachable_from(vec![FuncOrDataId::Data(*record)]);
        }
        let pending = self
            .declaration_order
            .iter()
            .copied()
            // Keep nonlocal functions and all data, including function pointers
            // in data that can be passed outside this module.
            .filter(|&id| matches!(id, FuncOrDataId::Data(_)) || self.linkage(id) != Linkage::Local)
            .collect();
        self.reachable_from(pending)
    }

    fn reachable_from(
        &self,
        mut pending: Vec<FuncOrDataId>,
    ) -> ModuleResult<BTreeSet<FuncOrDataId>> {
        let mut reachable = BTreeSet::new();
        while let Some(id) = pending.pop() {
            if !reachable.insert(id) {
                continue;
            }
            match self.bodies.get(&id) {
                Some(Body::Text(text)) => {
                    pending.extend(text.relocs.iter().filter_map(|reloc| symbol(&reloc.name)));
                }
                Some(Body::Data(data)) => {
                    pending.extend(data.function_decls.values().filter_map(symbol));
                    pending.extend(data.data_decls.values().filter_map(symbol));
                }
                None if self.linkage(id).requires_definition() => {
                    return Err(ModuleError::Undeclared(format!("{id:?}")));
                }
                None => {}
            }
        }
        Ok(reachable)
    }

    pub(in crate::native_artifact::program) fn place_exports_first(&mut self) {
        let declarations = &self.declarations;
        self.definition_order.sort_by_key(|id| match *id {
            FuncOrDataId::Func(id) => declarations.get_function_decl(id).linkage != Linkage::Export,
            FuncOrDataId::Data(_) => true,
        });
    }

    pub(in crate::native_artifact::program) fn place_layout_regions_last(&mut self) {
        let declarations = &self.declarations;
        self.definition_order.sort_by_key(|id| match *id {
            FuncOrDataId::Func(id) => declarations
                .get_function_decl(id)
                .name
                .as_deref()
                .is_some_and(|name| name.starts_with("mech_compact_checked_layout_")),
            FuncOrDataId::Data(_) => false,
        });
    }

    pub(in crate::native_artifact::program) fn finish(
        mut self,
        pending: Option<&mut super::checked_entry::PendingContract>,
    ) -> ModuleResult<ObjectProduct> {
        let reachable = self.reachable()?;
        let mut symbols = BTreeMap::new();
        // Preserve declaration and definition order among the retained symbols.
        for &id in &self.declaration_order {
            if !reachable.contains(&id) {
                continue;
            }
            let linkage = self.linkage(id);
            let emitted = match id {
                FuncOrDataId::Func(id) => {
                    let decl = self.declarations.get_function_decl(id);
                    let collision = self
                        .checked_record
                        .as_ref()
                        .is_some_and(|(_, s)| decl.name.as_ref() == Some(s));
                    let emitted = match decl.name.as_ref().filter(|_| !collision) {
                        Some(name) => {
                            self.object
                                .declare_function(name, linkage, &decl.signature)?
                        }
                        None => self.object.declare_anonymous_function(&decl.signature)?,
                    };
                    FuncOrDataId::Func(emitted)
                }
                FuncOrDataId::Data(id) => {
                    let decl = self.declarations.get_data_decl(id);
                    let record = self.checked_record.as_ref();
                    let export = record.filter(|(public, _)| *public == id);
                    let collision = record.is_some_and(|(_, s)| decl.name.as_ref() == Some(s));
                    let name = export
                        .map(|(_, s)| s)
                        .or_else(|| decl.name.as_ref().filter(|_| !collision));
                    let linkage = if export.is_some() {
                        Linkage::Export
                    } else {
                        linkage
                    };
                    let emitted = match name {
                        Some(name) => {
                            self.object
                                .declare_data(name, linkage, decl.writable, decl.tls)?
                        }
                        None => self
                            .object
                            .declare_anonymous_data(decl.writable, decl.tls)?,
                    };
                    FuncOrDataId::Data(emitted)
                }
            };
            symbols.insert(id, emitted);
        }
        if let Some(contract) = pending {
            for slot in [&mut contract.record.data, &mut contract.record.binding] {
                let Some(&FuncOrDataId::Data(emitted)) = symbols.get(&FuncOrDataId::Data(*slot)) else {
                    return Err(ModuleError::Undeclared(format!("contract data {slot:?}")));
                };
                *slot = emitted;
            }
        }
        for id in self.definition_order {
            let body = self.bodies.remove(&id).unwrap();
            let Some(&emitted) = symbols.get(&id) else {
                continue;
            };
            match (emitted, body) {
                (FuncOrDataId::Func(emitted), Body::Text(mut text)) => {
                    for reloc in &mut text.relocs {
                        relocate(&symbols, &mut reloc.name)?;
                    }
                    self.object.define_function_bytes(
                        emitted,
                        text.alignment,
                        &text.bytes,
                        &text.relocs,
                    )?;
                }
                (FuncOrDataId::Data(id), Body::Data(mut data)) => {
                    for name in data
                        .function_decls
                        .values_mut()
                        .chain(data.data_decls.values_mut())
                    {
                        relocate(&symbols, name)?;
                    }
                    self.object.define_data(id, &data)?;
                }
                _ => unreachable!("Object symbol changed kind"),
            }
        }
        Ok(self.object.finish())
    }
}

fn symbol(name: &ModuleRelocTarget) -> Option<FuncOrDataId> {
    match *name {
        ModuleRelocTarget::User { namespace: 0, .. } => {
            Some(FuncOrDataId::Func(FuncId::from_name(name)))
        }
        ModuleRelocTarget::User { .. } => Some(FuncOrDataId::Data(DataId::from_name(name))),
        ModuleRelocTarget::FunctionOffset(id, _) => Some(FuncOrDataId::Func(id)),
        ModuleRelocTarget::LibCall(_) | ModuleRelocTarget::KnownSymbol(_) => None,
    }
}

fn relocate(
    symbols: &BTreeMap<FuncOrDataId, FuncOrDataId>,
    name: &mut ModuleRelocTarget,
) -> ModuleResult<()> {
    let Some(id) = symbol(name) else {
        return Ok(());
    };
    *name = match (symbols.get(&id), &*name) {
        (Some(FuncOrDataId::Func(id)), ModuleRelocTarget::FunctionOffset(_, offset)) => {
            ModuleRelocTarget::FunctionOffset(*id, *offset)
        }
        (Some(FuncOrDataId::Func(id)), _) => (*id).into(),
        (Some(FuncOrDataId::Data(id)), _) => (*id).into(),
        (None, _) => return Err(ModuleError::Undeclared(format!("{id:?}"))),
    };
    Ok(())
}

impl ResourceModule for PreparedObject {
    fn published_frame(&mut self, id: FuncId, frame: Result<u64, NativeCompileError>) {
        if let Some(Body::Text(text)) = self.bodies.get_mut(&FuncOrDataId::Func(id)) {
            text.frame = Some(frame);
        }
    }
    fn published_activation(&mut self, id: FuncId, activation: Activation) -> Result<(), NativeCompileError> {
        let Some(Body::Text(text)) = self.bodies.get_mut(&FuncOrDataId::Func(id)) else {
            return Err(NativeCompileError::StackMetadata { reason: "missing generated entry body" });
        };
        text.activation = activation;
        Ok(())
    }
    fn checked_resources(&self) -> bool {
        self.summaries.is_some()
    }
    fn prepare_production_scopes(&mut self) {
        self.production_scopes = self.checked_resources();
    }
    fn tracks_production_scopes(&self) -> bool {
        self.production_scopes
    }
    fn production_sites(&self) -> Option<&std::sync::Arc<super::checked_entry::provenance::LoopSites>> {
        self.production_sites.as_ref()
    }
    fn bind_production_sites(&mut self, sites: &super::checked_entry::provenance::LoopSites) {
        self.production_sites = Some(std::sync::Arc::new(sites.clone()));
    }
    fn published_summary(
        &mut self,
        id: FuncId,
        summary: Result<
            super::checked_entry::resources::FunctionFacts,
            crate::native_artifact::NativeCompileError,
        >,
    ) {
        if let Some(summaries) = &mut self.summaries {
            summaries.insert(id, summary);
        }
    }

    fn define_selected(
        &mut self,
        id: FuncId,
        context: &mut Context,
        control: &mut ControlPlane,
        bindings: resources::SelectedBindings<'_>,
    ) -> ModuleResult<()> {
        let declaration = self.declarations.get_function_decl(id);
        if let Some(symbol) = declaration.name.as_deref() {
            phase_layout::apply_comparison_options(&self.compiler_inputs, context, symbol);
        }
        let checked_root = declaration.name.as_deref() == Some("mech_compact_closed_checked");
        let checked_body = checked_root
            || declaration.name.as_deref().is_some_and(|name| {
                name.starts_with("mech_compact_checked_phase_")
                    || name.starts_with("mech_compact_early_region_")
            });
        let preselected = checked_body
            && self.isa().name() == "aarch64"
            && self
                .compiler_inputs
                .var_os("MECH_COMPACT_INLINE_SINGLE_CALLS")
                .as_deref()
                == Some(std::ffi::OsStr::new("preselected"))
            && self.compile_preselected_root(context, control)?;
        if !preselected {
            context.compile(self.isa(), control)?;
        }
        if checked_body {
            if !preselected {
                self.inline_private_helpers(id, context, control)?;
            }
        } else if declaration.linkage == Linkage::Local
            && context.compiled_code().unwrap().buffer.data().len() <= MAX_INLINE_BYTES
            && context.func.dfg.num_values() <= MAX_INLINE_VALUES
            && let Some(bodies) = &mut self.inline_bodies
            && self
                .compiler_inputs
                .var("MECH_COMPACT_INLINE_SYMBOLS")
                .ok()
                .is_none_or(|symbols| {
                    declaration
                        .name
                        .as_deref()
                        .is_some_and(|name| symbols.split(',').any(|symbol| symbol == name))
                })
            && bodies.len() < MAX_INLINE_BODIES
        {
            bodies.insert(id, context.func.clone());
        }
        let buffer = &context.compiled_code().unwrap().buffer;
        #[cfg(all(test, target_arch = "aarch64", target_os = "macos"))]
        super::super::footprint::raw_frames::record(self, id, context);
        let mut bytes = buffer.data().into();
        if checked_root
            && context.func.aarch64_branch_on_zero
            && let Some(profile) = self
                .compiler_inputs
                .var_os("MECH_COMPACT_ROOT_TAIL_PROFILE")
        {
            phase_layout::pad_checked_root_tail(
                &self.selected_profiles,
                std::path::Path::new(&profile),
                buffer.alignment,
                &mut bytes,
                self.production_scopes,
            )
            .map_err(|error| ModuleError::Backend(error.into()))?;
        }
        let relocs = buffer
            .relocs()
            .iter()
            .map(|reloc| ModuleReloc::from_mach_reloc(reloc, &context.func, id))
            .collect::<Vec<_>>();
        if let Some(summaries) = &mut self.summaries {
            summaries.insert(
                id,
                resources::summarize_with_bindings(
                    context, id, &relocs, bindings, Some(&self.declarations),
                ),
            );
        }
        self.record(
            FuncOrDataId::Func(id),
            Body::Text(Text {
                activation: Activation::Ordinary,
                alignment: u64::from(buffer.alignment),
                frame: Some(crate::native_artifact::compiler::compiled_stack_bytes(buffer)),
                bytes,
                relocs,
            }),
        )
    }
}
impl Module for PreparedObject {
    fn isa(&self) -> &dyn TargetIsa {
        self.object.isa()
    }

    fn declarations(&self) -> &ModuleDeclarations {
        &self.declarations
    }

    fn declare_func_in_func(&mut self, id: FuncId, f: &mut ir::Function) -> ir::FuncRef {
        self.direct_runtime_calls
            .declare_in(&self.declarations, id, f)
    }

    fn declare_function(
        &mut self,
        name: &str,
        linkage: Linkage,
        signature: &Signature,
    ) -> ModuleResult<FuncId> {
        let linkage = if self.summaries.is_some() && linkage == Linkage::Export {
            Linkage::Local
        } else {
            linkage
        };
        let known = self.declarations.get_name(name).is_some();
        let (id, _) = self
            .declarations
            .declare_function(name, linkage, signature)?;
        if !known {
            self.declaration_order.push(FuncOrDataId::Func(id));
        }
        Ok(id)
    }

    fn declare_anonymous_function(&mut self, signature: &Signature) -> ModuleResult<FuncId> {
        let id = self.declarations.declare_anonymous_function(signature)?;
        self.declaration_order.push(FuncOrDataId::Func(id));
        Ok(id)
    }

    fn declare_data(
        &mut self,
        name: &str,
        linkage: Linkage,
        writable: bool,
        tls: bool,
    ) -> ModuleResult<DataId> {
        let linkage = if self.summaries.is_some() && linkage == Linkage::Export {
            Linkage::Local
        } else {
            linkage
        };
        let known = self.declarations.get_name(name).is_some();
        let (id, _) = self
            .declarations
            .declare_data(name, linkage, writable, tls)?;
        if !known {
            self.declaration_order.push(FuncOrDataId::Data(id));
        }
        Ok(id)
    }

    fn declare_anonymous_data(&mut self, writable: bool, tls: bool) -> ModuleResult<DataId> {
        let id = self.declarations.declare_anonymous_data(writable, tls)?;
        self.declaration_order.push(FuncOrDataId::Data(id));
        Ok(id)
    }

    fn define_function_with_control_plane(
        &mut self,
        id: FuncId,
        context: &mut Context,
        control: &mut ControlPlane,
    ) -> ModuleResult<()> {
        self.define_selected(id, context, control, Default::default())
    }

    fn define_function_bytes(
        &mut self,
        id: FuncId,
        alignment: u64,
        bytes: &[u8],
        relocs: &[ModuleReloc],
    ) -> ModuleResult<()> {
        self.record(
            FuncOrDataId::Func(id),
            Body::Text(Text {
                activation: Activation::Ordinary,
                alignment,
                frame: None,
                bytes: bytes.into(),
                relocs: relocs.to_vec(),
            }),
        )
    }

    fn define_data(&mut self, id: DataId, data: &DataDescription) -> ModuleResult<()> {
        self.record(FuncOrDataId::Data(id), Body::Data(data.clone()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{ir::InstBuilder, settings};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};
    use cranelift_module::default_libcall_names;
    use cranelift_object::ObjectBuilder;

    fn module() -> PreparedObject {
        let isa = cranelift_native::builder()
            .unwrap()
            .finish(settings::Flags::new(settings::builder()))
            .unwrap();
        let builder = ObjectBuilder::new(isa, "compact_test", default_libcall_names()).unwrap();
        PreparedObject::new(
            ObjectModule::new(builder),
            &CompilationInputs::legacy(),
            &SelectedProfiles::new(),
        )
    }

    fn function(module: &mut PreparedObject, name: &str, linkage: Linkage) -> FuncId {
        module
            .declare_function(name, linkage, &module.make_signature())
            .unwrap()
    }

    fn define(module: &mut PreparedObject, function: FuncId, calls: &[FuncId]) {
        let mut context = module.make_context();
        let mut builder_context = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let block = builder.create_block();
        builder.switch_to_block(block);
        for &callee in calls {
            let callee = module.declare_func_in_func(callee, builder.func);
            builder.ins().call(callee, &[]);
        }
        builder.ins().return_(&[]);
        builder.seal_all_blocks();
        builder.finalize();
        module.define_function(function, &mut context).unwrap();
    }

    #[test]
    fn worker_address_starts_a_separate_stack_with_its_own_helpers() {
        let mut module = module();
        let entry = function(&mut module, "entry", Linkage::Export);
        let child = function(&mut module, "child", Linkage::Local);
        let worker = function(&mut module, "worker", Linkage::Local);
        define(&mut module, child, &[]);
        define(&mut module, worker, &[child]);
        module
            .published_activation(worker, Activation::Worker)
            .unwrap();
        let mut signature = module.make_signature();
        let pointer = module.isa().pointer_type();
        signature.params.push(ir::AbiParam::new(pointer));
        let spawn = module
            .declare_function("spawn", Linkage::Import, &signature)
            .unwrap();
        let mut context = module.make_context();
        let mut builder_context = FunctionBuilderContext::new();
        let mut b = FunctionBuilder::new(&mut context.func, &mut builder_context);
        let block = b.create_block();
        b.switch_to_block(block);
        let target = module.declare_func_in_func(worker, b.func);
        let address = b.ins().func_addr(pointer, target);
        let launch = module.declare_func_in_func(spawn, b.func);
        b.ins().call(launch, &[address]);
        b.ins().return_(&[]);
        b.seal_all_blocks();
        b.finalize();
        module.define_function(entry, &mut context).unwrap();
        // Fix the three frame sizes to isolate stack-domain composition from
        // the target architecture. The call and address relocations are real.
        for (id, bytes) in [(entry, 64), (worker, 96), (child, 160)] {
            module.published_frame(id, Ok(bytes));
        }
        let (usage, entries) = module.retained_footprint().unwrap();
        assert_eq!(usage.stack_bytes, 256);
        assert_eq!(entries["entry"], 64);

        let illegal = function(&mut module, "caller", Linkage::Export);
        define(&mut module, illegal, &[worker]);
        module.published_frame(illegal, Ok(32));
        assert!(matches!(
            module.retained_footprint(),
            Err(NativeCompileError::StackMetadata {
                reason: "worker root called on its parent's stack",
            })
        ));
    }

    #[test]
    fn a_reachable_retry_requires_its_own_frame_evidence() {
        use settings::Configurable;
        for missing in [false, true] {
            let mut flags = settings::builder();
            flags.set("preserve_frame_pointers", "true").unwrap();
            flags.set("unwind_info", "true").unwrap();
            let isa = cranelift_native::builder()
                .unwrap()
                .finish(settings::Flags::new(flags))
                .unwrap();
            let builder = ObjectBuilder::new(isa, "retry", default_libcall_names()).unwrap();
            let mut module = PreparedObject::new(
                ObjectModule::new(builder),
                &CompilationInputs::capture([]),
                &SelectedProfiles::new(),
            );
            let entry = function(&mut module, "entry", Linkage::Export);
            let retry = function(&mut module, "retry", Linkage::Local);
            define(&mut module, retry, &[]);
            define(&mut module, entry, &[retry, retry]);
            if missing {
                let Some(Body::Text(body)) = module.bodies.get_mut(&FuncOrDataId::Func(retry)) else {
                    unreachable!()
                };
                body.frame = None;
                assert!(matches!(
                    module.retained_footprint(),
                    Err(NativeCompileError::StackMetadata {
                        reason: "missing retained function frame",
                    })
                ));
            } else {
                let (usage, entries) = module.retained_footprint().unwrap();
                assert_eq!(entries.len(), 1);
                assert_eq!(entries["entry"], usage.stack_bytes);
                assert!(usage.stack_bytes >= 32);
                let product = module.finish(None).unwrap();
                let text = super::super::super::footprint::ObjectText::read(&product).unwrap();
                assert_eq!(text.symbols, usage.code_bytes);
            }
        }
    }

    #[test]
    fn retains_selected_dependencies_and_function_pointers() {
        let mut module = module();
        let discarded = function(&mut module, "unselected", Linkage::Local);
        let discarded_child = function(&mut module, "unselected_child", Linkage::Local);
        let selected = function(&mut module, "selected", Linkage::Local);
        let fallback = function(&mut module, "checked_fallback", Linkage::Local);
        let indirect = function(&mut module, "referenced_by_data", Linkage::Local);
        let entry = function(&mut module, "entry", Linkage::Export);
        define(&mut module, discarded, &[discarded_child]);
        for leaf in [discarded_child, fallback, indirect] {
            define(&mut module, leaf, &[]);
        }
        define(&mut module, selected, &[fallback]);
        define(&mut module, entry, &[selected]);
        let table = module
            .declare_data("callbacks", Linkage::Local, false, false)
            .unwrap();
        let mut data = DataDescription::new();
        let pointer = module.declare_func_in_data(indirect, &mut data);
        data.define_zeroinit(module.isa().pointer_bytes().into());
        data.write_function_addr(0, pointer);
        module.define_data(table, &data).unwrap();

        let product = module.finish(None).unwrap();
        for kept in [
            "entry",
            "selected",
            "checked_fallback",
            "referenced_by_data",
        ] {
            assert!(
                product.object.symbol_id(kept.as_bytes()).is_some(),
                "{kept}"
            );
        }
        for discarded in ["unselected", "unselected_child"] {
            assert!(product.object.symbol_id(discarded.as_bytes()).is_none());
        }
        assert!(!product.emit().unwrap().is_empty());
    }

    #[test]
    fn places_exported_entry_before_its_local_dependency() {
        let mut module = module();
        let local = function(&mut module, "checked_fallback", Linkage::Local);
        let layout = function(&mut module, "mech_compact_checked_layout_1", Linkage::Local);
        let entry = function(&mut module, "entry", Linkage::Export);
        define(&mut module, layout, &[]);
        define(&mut module, local, &[]);
        define(&mut module, entry, &[local, layout]);
        module.place_exports_first();
        module.place_layout_regions_last();

        let product = module.finish(None).unwrap();
        let position = |name| {
            let symbol = product.object.symbol_id(name).unwrap();
            product.object.symbol(symbol).value
        };
        assert!(position(b"entry") < position(b"checked_fallback"));
        assert!(position(b"checked_fallback") < position(b"mech_compact_checked_layout_1"));
        assert!(!product.emit().unwrap().is_empty());
    }

    #[test]
    fn requires_a_definition_for_a_retained_local_target() {
        let mut module = module();
        let missing = function(&mut module, "missing", Linkage::Local);
        let entry = function(&mut module, "entry", Linkage::Export);
        define(&mut module, entry, &[missing]);
        assert!(matches!(module.finish(None), Err(ModuleError::Undeclared(_))));
    }

    #[cfg(all(target_arch = "aarch64", target_os = "macos"))]
    #[test]
    fn compact_runtime_imports_can_use_direct_branches() {
        use cranelift_codegen::binemit::Reloc;
        let names = [
            "mech_compact_free",
            "mech_compact_allocate",
            "mech_compact_finish_byte_appends",
            "unrelated_import",
        ];
        for (mode, expected) in [
            ("free", &[0][..]),
            ("allocation-and-byte-appends", &[1, 2][..]),
        ] {
            let mut module = module();
            module.use_direct_runtime_calls(mode);
            let entry = function(&mut module, "entry", Linkage::Export);
            let providers = names.map(|name| function(&mut module, name, Linkage::Import));
            define(&mut module, entry, &providers);
            let Body::Text(body) = module.bodies.get(&FuncOrDataId::Func(entry)).unwrap() else {
                unreachable!();
            };
            for (index, provider) in providers.into_iter().enumerate() {
                let relocs = body
                    .relocs
                    .iter()
                    .filter(|r| symbol(&r.name) == Some(FuncOrDataId::Func(provider)))
                    .collect::<Vec<_>>();
                assert!(!relocs.is_empty());
                assert_eq!(
                    relocs.iter().any(|r| r.kind == Reloc::Arm64Call),
                    expected.contains(&index),
                    "function {} in {mode}",
                    names[index]
                );
            }
            assert!(!module.finish(None).unwrap().emit().unwrap().is_empty());
        }
    }
}
