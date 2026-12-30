//! ARM 64-bit Instruction Set Architecture.

use crate::dominator_tree::DominatorTree;
use crate::ir::{self, Function, Type};
use crate::isa::aarch64::settings as aarch64_settings;
#[cfg(feature = "unwind")]
use crate::isa::unwind::systemv;
use crate::isa::{
    Aarch64CompilationOptions, Builder as IsaBuilder, FunctionAlignment, IsaFlagsHashKey,
    OwnedTargetIsa, TargetIsa,
};
#[cfg(feature = "unwind")]
use crate::machinst::CompiledCode;
use crate::machinst::{
    CompiledCodeStencil, MachInst, MachInstLabelUse, MachTextSectionBuilder, Reg, SigSet,
    TextSectionBuilder, VCode, compile,
};
use crate::result::CodegenResult;
use crate::settings::{self as shared_settings, Configurable};
use alloc::string::String;
use alloc::{boxed::Box, vec::Vec};
use core::fmt;
use cranelift_control::ControlPlane;
use target_lexicon::{Aarch64Architecture, Architecture, OperatingSystem, Triple, Vendor};

// New backend:
mod abi;
mod block_layout;
mod cold_tails;
mod fp_spill_cache;
pub mod inst;
mod lower;
pub mod settings;
mod spill_forwarding;

#[cfg(all(test, feature = "unwind"))]
mod cold_epilogues_tests;
#[cfg(test)]
mod integer_mla_tests;
#[cfg(test)]
mod pack_lanes_tests;
#[cfg(test)]
mod zero_branch_tests;

use self::inst::EmitInfo;

/// An AArch64 backend.
pub struct AArch64Backend {
    triple: Triple,
    flags: shared_settings::Flags,
    isa_flags: aarch64_settings::Flags,
    compilation_options: Aarch64CompilationOptions,
}

impl AArch64Backend {
    /// Create a new AArch64 backend with the given (shared) flags.
    pub fn new_with_flags(
        triple: Triple,
        flags: shared_settings::Flags,
        isa_flags: aarch64_settings::Flags,
    ) -> AArch64Backend {
        AArch64Backend {
            triple,
            flags,
            isa_flags,
            compilation_options: Aarch64CompilationOptions::default(),
        }
    }

    /// This performs lowering to VCode, register-allocates the code, computes block layout and
    /// finalizes branches. The result is ready for binary emission.
    fn compile_vcode(
        &self,
        func: &Function,
        domtree: &DominatorTree,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<(VCode<inst::Inst>, regalloc2::Output)> {
        let emit_info = EmitInfo::new(self.flags.clone(), self.isa_flags.clone());
        let sigs = SigSet::new::<abi::AArch64MachineDeps>(func, &self.flags)?;
        let abi = abi::AArch64Callee::new(func, self, &self.isa_flags, &sigs)?;
        compile::compile::<AArch64Backend>(func, domtree, self, abi, emit_info, sigs, ctrl_plane)
    }

    fn can_retry_profiled_return(&self, func: &Function) -> bool {
        func.aarch64_block_layout_retry_auth_return
            && !func.aarch64_block_layout.is_empty()
            && func.regalloc_block_frequencies.is_some()
            && self.triple.vendor == Vendor::Apple
            && matches!(
                self.triple.operating_system,
                OperatingSystem::Darwin(_) | OperatingSystem::MacOSX { .. }
            )
            && func.signature.call_conv == crate::isa::CallConv::AppleAarch64
            && self.isa_flags.sign_return_address()
            && self.isa_flags.sign_return_address_with_bkey()
            && !self.isa_flags.has_pauth()
    }
}

impl TargetIsa for AArch64Backend {
    fn compile_function(
        &self,
        func: &Function,
        domtree: &DominatorTree,
        want_disasm: bool,
        ctrl_plane: &mut ControlPlane,
    ) -> CodegenResult<CompiledCodeStencil> {
        let retry_control = self.can_retry_profiled_return(func).then(|| ctrl_plane.clone());
        let (vcode, mut regalloc_result) = self.compile_vcode(func, domtree, ctrl_plane)?;
        if func.forward_spill_reloads {
            spill_forwarding::forward(&vcode, &mut regalloc_result);
            if self.flags.regalloc_checker() {
                let mut checker = regalloc2::checker::Checker::new(&vcode, vcode.abi.machine_env());
                checker.prepare(&regalloc_result);
                checker
                    .run()
                    .expect("spill forwarding preserves register allocation");
            }
        }

        #[cfg(feature = "std")]
        let inspect_spills = self.compilation_options.inspect_spill_cache.as_ref();
        #[cfg(feature = "std")]
        let inspect_requested = inspect_spills.is_some();
        #[cfg(not(feature = "std"))]
        let inspect_requested = false;
        if func.aarch64_fp_spill_slots != 0 || inspect_requested {
            let plan = if func.debug_tags.is_empty() {
                fp_spill_cache::apply(
                    &vcode,
                    &mut regalloc_result,
                    func.aarch64_fp_spill_slots,
                    func.aarch64_fp_spill_keep_pairs,
                )
            } else {
                fp_spill_cache::Plan::rejected("source debug tags")
            };
            log::trace!("FP spill cache: {}", plan.report());
            if plan.rewritten_moves != 0 && self.flags.regalloc_checker() {
                let mut checker = regalloc2::checker::Checker::new(&vcode, vcode.abi.machine_env());
                checker.prepare(&regalloc_result);
                checker
                    .run()
                    .expect("FP spill storage preserves register allocation");
            }
            #[cfg(feature = "std")]
            if let Some(directory) = inspect_spills {
                use core::hash::{Hash, Hasher};
                let mut hash = std::collections::hash_map::DefaultHasher::new();
                func.stencil.hash(&mut hash);
                std::fs::create_dir_all(directory).map_err(|e| {
                    crate::CodegenError::Unsupported(alloc::format!(
                        "spill inspection directory: {e}"
                    ))
                })?;
                std::fs::write(
                    directory.join(alloc::format!("{}-{:016x}.txt", func.name, hash.finish())),
                    plan.report(),
                )
                .map_err(|e| {
                    crate::CodegenError::Unsupported(alloc::format!("spill inspection output: {e}"))
                })?;
            }
        }

        // The Apple AArch64 frame and return (including any authentication)
        // are function-wide. Its epilogue emits no separate unwind records.
        let cold_epilogue_branch_range = (func.share_cold_epilogues
            && func.signature.call_conv == crate::isa::CallConv::AppleAarch64
            && matches!(
                self.triple.operating_system,
                OperatingSystem::Darwin(_) | OperatingSystem::MacOSX { .. }
            ))
        .then(|| inst::LabelUse::Branch26.max_neg_range());
        let mut emit_result = vcode.emit_with_cold_epilogue_sharing(
            &regalloc_result,
            want_disasm,
            &self.flags,
            ctrl_plane,
            cold_epilogue_branch_range,
            func.aarch64_fold_single_use_cset,
        );
        if func.aarch64_reuse_branch_bit_fields
            && !want_disasm
            && emit_result.first_literal.is_none()
            && func.aarch64_block_layout.is_empty()
        {
            block_layout::reuse_branch_bit_fields(&mut emit_result.buffer, emit_result.body_len);
        }
        if cold_epilogue_branch_range.is_some()
            && (func.aarch64_share_cold_tails || func.aarch64_share_frame_copies)
            && !want_disasm
            && !self.flags.machine_code_cfg_info()
            && !self.isa_flags.use_bti()
            && emit_result.value_labels_ranges.is_empty()
            && func.aarch64_block_layout.is_empty()
            && let Some(cold) = emit_result.cold_code.clone()
        {
            // Unsupported metadata/layouts leave the emitted buffer unchanged.
            let cold_removed = if func.aarch64_share_cold_tails {
                cold_tails::apply(&mut emit_result.buffer, cold.clone())
            } else {
                Some(0)
            };
            if func.aarch64_share_frame_copies
                && func.dynamic_stack_slots.is_empty()
                && let Some(cold_removed) = cold_removed
                && let Ok(cold_removed) = u32::try_from(cold_removed)
                && let Some(end) = cold.end.checked_sub(cold_removed)
            {
                cold_tails::share_frame_copies(&mut emit_result.buffer, cold.start..end);
            }
        }
        if !func.aarch64_block_layout.is_empty() {
            if want_disasm
                || self.flags.machine_code_cfg_info()
                || self.isa_flags.use_bti()
                || !emit_result.value_labels_ranges.is_empty()
                || !matches!(func.signature.call_conv, crate::isa::CallConv::AppleAarch64)
            {
                return Err(crate::CodegenError::Unsupported(
                    "AArch64 block layout metadata".into(),
                ));
            }
            let layout = block_layout::apply(
                &mut emit_result.buffer,
                &func.aarch64_block_layout,
                func.aarch64_block_layout_literal_start,
                func.aarch64_block_layout_thread_jumps,
            )
            .or_else(|original| {
                // A saved literal offset may differ after final emission.
                // The same complete order must still match every emitted
                // block head, using only a verified trailing literal pool.
                match (func.aarch64_block_layout_literal_start, emit_result.first_literal) {
                    (Some(saved), Some(actual))
                        if saved != actual && actual >= emit_result.body_len =>
                    {
                        block_layout::apply_with_body(
                            &mut emit_result.buffer,
                            &func.aarch64_block_layout,
                            Some(actual),
                            Some(block_layout::BodyBoundary {
                                end: emit_result.body_len,
                                previous_literal: func.regalloc_block_frequencies.as_ref().map(|_| saved),
                            }),
                            func.aarch64_block_layout_thread_jumps,
                        ).map_err(|refusal| crate::CodegenError::Unsupported(alloc::format!(
                            "saved literal offset {saved}, emitted pool {actual}: {refusal}",
                        )))
                    }
                    _ => Err(original),
                }
            });
            if let Err(refusal) = layout {
                let Some(mut retry_control) = retry_control else {
                    return Err(refusal);
                };
                // Baseline mode may emit AUTIBSP; RET on a host where the
                // profile was measured with RETAB. Re-emit from the same IR
                // and require both the VCode and the entire block order again.
                let mut builder = IsaBuilder::from_target_isa(self);
                builder.enable("has_pauth").expect("AArch64 pointer authentication");
                let isa = builder.finish_with_aarch64_compilation_options(
                    self.flags.clone(),
                    self.compilation_options.clone(),
                )?;
                let code = isa
                    .compile_function(func, domtree, false, &mut retry_control)
                    .map_err(|retry| crate::CodegenError::Unsupported(alloc::format!(
                        "{refusal}; Apple RETAB profile check: {retry}"
                    )))?;
                *ctrl_plane = retry_control;
                #[cfg(feature = "std")]
                std::eprintln!("AArch64 block layout profile used Apple RETAB for {}", func.name);
                return Ok(code);
            }
        }
        let value_labels_ranges = emit_result.value_labels_ranges;
        let buffer = emit_result.buffer;

        if let Some(disasm) = emit_result.disasm.as_ref() {
            log::debug!("disassembly:\n{disasm}");
        }

        Ok(CompiledCodeStencil {
            buffer,
            vcode: emit_result.disasm,
            value_labels_ranges,
            bb_starts: emit_result.bb_offsets,
            bb_edges: emit_result.bb_edges,
        })
    }

    fn name(&self) -> &'static str {
        "aarch64"
    }

    fn triple(&self) -> &Triple {
        &self.triple
    }

    fn flags(&self) -> &shared_settings::Flags {
        &self.flags
    }

    fn isa_flags(&self) -> Vec<shared_settings::Value> {
        self.isa_flags.iter().collect()
    }

    fn isa_flags_hash_key(&self) -> IsaFlagsHashKey<'_> {
        IsaFlagsHashKey(self.isa_flags.hash_key())
    }

    fn aarch64_compilation_options(&self) -> Option<&Aarch64CompilationOptions> {
        Some(&self.compilation_options)
    }

    fn is_branch_protection_enabled(&self) -> bool {
        self.isa_flags.use_bti()
    }

    fn dynamic_vector_bytes(&self, _dyn_ty: Type) -> u32 {
        16
    }

    #[cfg(feature = "unwind")]
    fn emit_unwind_info(
        &self,
        result: &CompiledCode,
        kind: crate::isa::unwind::UnwindInfoKind,
    ) -> CodegenResult<Option<crate::isa::unwind::UnwindInfo>> {
        use crate::isa::unwind::UnwindInfo;
        use crate::isa::unwind::UnwindInfoKind;
        Ok(match kind {
            UnwindInfoKind::SystemV => {
                let mapper = self::inst::unwind::systemv::RegisterMapper;
                Some(UnwindInfo::SystemV(
                    crate::isa::unwind::systemv::create_unwind_info_from_insts(
                        &result.buffer.unwind_info[..],
                        result.buffer.data().len(),
                        &mapper,
                    )?,
                ))
            }
            UnwindInfoKind::Windows => Some(UnwindInfo::WindowsArm64(
                crate::isa::unwind::winarm64::create_unwind_info_from_insts(
                    &result.buffer.unwind_info[..],
                )?,
            )),
            _ => None,
        })
    }

    #[cfg(feature = "unwind")]
    fn create_systemv_cie(&self) -> Option<gimli::write::CommonInformationEntry> {
        let is_apple_os = match self.triple.operating_system {
            OperatingSystem::Darwin(_)
            | OperatingSystem::IOS(_)
            | OperatingSystem::MacOSX { .. }
            | OperatingSystem::TvOS(_) => true,
            _ => false,
        };

        if self.isa_flags.sign_return_address()
            && self.isa_flags.sign_return_address_with_bkey()
            && !is_apple_os
        {
            unimplemented!(
                "Specifying that the B key is used with pointer authentication instructions in the CIE is not implemented."
            );
        }

        Some(inst::unwind::systemv::create_cie())
    }

    fn text_section_builder(&self, num_funcs: usize) -> Box<dyn TextSectionBuilder> {
        Box::new(MachTextSectionBuilder::<inst::Inst>::new(num_funcs))
    }

    #[cfg(feature = "unwind")]
    fn map_regalloc_reg_to_dwarf(&self, reg: Reg) -> Result<u16, systemv::RegisterMappingError> {
        inst::unwind::systemv::map_reg(reg).map(|reg| reg.0)
    }

    fn function_alignment(&self) -> FunctionAlignment {
        inst::Inst::function_alignment()
    }

    fn page_size_align_log2(&self) -> u8 {
        use target_lexicon::*;
        match self.triple().operating_system {
            OperatingSystem::MacOSX { .. }
            | OperatingSystem::Darwin(_)
            | OperatingSystem::IOS(_)
            | OperatingSystem::TvOS(_) => {
                debug_assert_eq!(1 << 14, 0x4000);
                14
            }
            _ => {
                debug_assert_eq!(1 << 16, 0x10000);
                16
            }
        }
    }

    #[cfg(feature = "disas")]
    fn to_capstone(&self) -> Result<capstone::Capstone, capstone::Error> {
        use capstone::prelude::*;
        let mut cs = Capstone::new()
            .arm64()
            .mode(arch::arm64::ArchMode::Arm)
            .detail(true)
            .build()?;
        // AArch64 uses inline constants rather than a separate constant pool right now.
        // Without this option, Capstone will stop disassembling as soon as it sees
        // an inline constant that is not also a valid instruction. With this option,
        // Capstone will print a `.byte` directive with the bytes of the inline constant
        // and continue to the next instruction.
        cs.set_skipdata(true)?;
        Ok(cs)
    }

    fn pretty_print_reg(&self, reg: Reg, _size: u8) -> String {
        inst::regs::pretty_print_reg(reg)
    }

    fn has_native_fma(&self) -> bool {
        true
    }

    fn has_round(&self) -> bool {
        true
    }

    fn has_blendv_lowering(&self, _: Type) -> bool {
        false
    }

    fn has_x86_pshufb_lowering(&self) -> bool {
        false
    }

    fn has_x86_pmulhrsw_lowering(&self) -> bool {
        false
    }

    fn has_x86_pmaddubsw_lowering(&self) -> bool {
        false
    }

    fn default_argument_extension(&self) -> ir::ArgumentExtension {
        // This is copied/carried over from a historical piece of code in
        // Wasmtime:
        //
        // https://github.com/bytecodealliance/wasmtime/blob/a018a5a9addb77d5998021a0150192aa955c71bf/crates/cranelift/src/lib.rs#L366-L374
        //
        // Whether or not it is still applicable here is unsure, but it's left
        // the same as-is for now to reduce the likelihood of problems arising.
        ir::ArgumentExtension::Uext
    }
}

impl fmt::Display for AArch64Backend {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.debug_struct("MachBackend")
            .field("name", &self.name())
            .field("triple", &self.triple())
            .field("flags", &format!("{}", self.flags()))
            .finish()
    }
}

/// Create a new `isa::Builder`.
pub fn isa_builder(triple: Triple) -> IsaBuilder {
    assert!(triple.architecture == Architecture::Aarch64(Aarch64Architecture::Aarch64));
    IsaBuilder {
        triple,
        setup: aarch64_settings::builder(),
        constructor: |triple, shared_flags, builder| {
            let isa_flags = aarch64_settings::Flags::new(&shared_flags, builder);
            let backend = AArch64Backend::new_with_flags(triple, shared_flags, isa_flags);
            Ok(backend.wrapped())
        },
    }
}

pub(super) fn finish_with_options(
    triple: Triple,
    flags: shared_settings::Flags,
    builder: &shared_settings::Builder,
    compilation_options: Aarch64CompilationOptions,
) -> OwnedTargetIsa {
    let isa_flags = aarch64_settings::Flags::new(&flags, builder);
    AArch64Backend {
        triple,
        flags,
        isa_flags,
        compilation_options,
    }
    .wrapped()
}
