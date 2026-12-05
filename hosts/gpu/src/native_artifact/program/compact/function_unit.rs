//! Bound compact units compile to machine information before publication.
use super::checked_entry::resources::{self, FunctionFacts, ResourceModule};
use crate::native_artifact::{NativeCompileError, compiler::backend};
use cranelift_codegen::{CompiledCode, Context, control::ControlPlane, ir, isa::TargetIsa};
use cranelift_module::{FuncId, Module, ModuleError, ModuleReloc};

pub(super) struct ReadyFunction {
    function: FuncId,
    context: Context,
    // Field drop order releases the context before disconnecting the witness.
    #[cfg(test)]
    ir_alive: Option<std::sync::mpsc::Sender<()>>,
}

pub(super) struct MachineFunction {
    function: FuncId,
    summary: Option<Result<FunctionFacts, NativeCompileError>>,
    signature: ir::Signature,
    code: CompiledCode,
    relocs: Vec<ModuleReloc>,
}

pub(super) struct DefinedFunction {
    function: FuncId,
    code: Option<CompiledCode>,
}

impl ReadyFunction {
    pub(super) fn new(function: FuncId, context: Context) -> Self {
        Self {
            function,
            context,
            #[cfg(test)]
            ir_alive: None,
        }
    }

    pub(super) fn function(&self) -> FuncId {
        self.function
    }

    pub(super) fn comparison_ir(&self) -> Option<&ir::Function> {
        (!self.context.want_disasm).then_some(&self.context.func)
    }

    pub(super) fn compile(
        mut self,
        isa: &dyn TargetIsa,
        checked: bool,
    ) -> Result<MachineFunction, NativeCompileError> {
        self.context
            .compile(isa, &mut ControlPlane::default())
            .map_err(ModuleError::from)
            .map_err(backend)?;
        let code = self
            .context
            .compiled_code()
            .ok_or_else(|| backend("compiled job lacks code"))?;
        let relocs = code
            .buffer
            .relocs()
            .iter()
            .map(|reloc| ModuleReloc::from_mach_reloc(reloc, &self.context.func, self.function))
            .collect::<Vec<_>>();
        let summary = checked.then(|| resources::summarize(&self.context, self.function, &relocs));
        let signature = &mut self.context.func.signature;
        let call_conv = signature.call_conv;
        let signature = std::mem::replace(signature, ir::Signature::new(call_conv));
        let machine = MachineFunction {
            summary,
            function: self.function,
            signature,
            code: self
                .context
                .take_compiled_code()
                .expect("compiled code is present"),
            relocs,
        };
        drop(self);
        Ok(machine)
    }

    pub(super) fn define<M: Module>(
        self,
        module: &mut M,
    ) -> Result<DefinedFunction, NativeCompileError> {
        self.define_with_countdown(module, None)
    }

    pub(super) fn define_with_countdown<M: Module>(
        mut self,
        module: &mut M,
        countdown: Option<super::checked_entry::selected_countdown::CountdownValues>,
    ) -> Result<DefinedFunction, NativeCompileError> {
        // The module adapter owns the direct-definition path, including any
        // checks, inlining and retention of the defined body's IR.
        module
            .define_function(self.function, &mut self.context)
            .map_err(backend)?;
        if let Some(countdown) = countdown {
            countdown.verify(&self.context.func)?;
        }
        Ok(DefinedFunction {
            function: self.function,
            code: self.context.take_compiled_code(),
        })
    }

    #[cfg(test)]
    pub(super) fn observe_ir_drop(&mut self) -> std::sync::mpsc::Receiver<()> {
        let (alive, released) = std::sync::mpsc::channel();
        assert!(self.ir_alive.replace(alive).is_none());
        released
    }
}

impl MachineFunction {
    pub(super) fn function(&self) -> FuncId {
        self.function
    }

    pub(super) fn signature(&self) -> &ir::Signature {
        &self.signature
    }

    pub(super) fn code(&self) -> &CompiledCode {
        &self.code
    }

    pub(super) fn relocations(&self) -> &[ModuleReloc] {
        &self.relocs
    }

    pub(super) fn publish<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<DefinedFunction, NativeCompileError> {
        self.publish_with_body_identity(module)
            .map(|(defined, _, _)| defined)
    }

    pub(super) fn publish_with_body_identity<M: ResourceModule>(
        self,
        module: &mut M,
    ) -> Result<(DefinedFunction, ir::Signature, Vec<ModuleReloc>), NativeCompileError> {
        let Self {
            function,
            signature,
            code,
            relocs,
            summary,
        } = self;
        module
            .define_function_bytes(
                function,
                code.buffer.alignment.into(),
                code.buffer.data(),
                &relocs,
            )
            .map_err(backend)?;
        if let Some(s) = summary {
            module.published_summary(function, s);
        }
        Ok((
            DefinedFunction {
                function,
                code: Some(code),
            },
            signature,
            relocs,
        ))
    }

    /// Use the retained target after the body comparison has proved equality.
    pub(super) fn reuse(self, function: FuncId) -> DefinedFunction {
        DefinedFunction {
            function,
            code: Some(self.code),
        }
    }
}

impl DefinedFunction {
    pub(super) fn function(&self) -> FuncId {
        self.function
    }

    pub(super) fn code(&self) -> Option<&CompiledCode> {
        self.code.as_ref()
    }
}
