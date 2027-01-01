//! Declarations and constants for interpreted text control. This module never
//! emits or maps machine code.

use cranelift_codegen::{Context, control::ControlPlane, ir, isa};
use cranelift_module::{
    DataDescription, DataId, FuncId, Init, Linkage, Module, ModuleDeclarations, ModuleError,
    ModuleReloc, ModuleResult,
};

pub(super) struct TextModule {
    isa: isa::OwnedTargetIsa,
    decls: ModuleDeclarations,
    constants: Vec<Option<Box<[u128]>>>,
}

impl TextModule {
    pub(super) fn new(isa: isa::OwnedTargetIsa) -> Self {
        Self {
            isa,
            decls: ModuleDeclarations::default(),
            constants: Vec::new(),
        }
    }

    pub(super) fn address(&self, id: usize) -> Option<u128> {
        Some(self.constants.get(id)?.as_ref()?.as_ptr() as usize as u128)
    }
}

impl Module for TextModule {
    fn isa(&self) -> &dyn isa::TargetIsa {
        self.isa.as_ref()
    }

    fn declarations(&self) -> &ModuleDeclarations {
        &self.decls
    }

    fn declare_function(
        &mut self,
        name: &str,
        linkage: Linkage,
        signature: &ir::Signature,
    ) -> ModuleResult<FuncId> {
        Ok(self.decls.declare_function(name, linkage, signature)?.0)
    }

    fn declare_anonymous_function(&mut self, signature: &ir::Signature) -> ModuleResult<FuncId> {
        self.decls.declare_anonymous_function(signature)
    }

    fn declare_data(
        &mut self,
        name: &str,
        linkage: Linkage,
        writable: bool,
        tls: bool,
    ) -> ModuleResult<DataId> {
        Ok(self.decls.declare_data(name, linkage, writable, tls)?.0)
    }

    fn declare_anonymous_data(&mut self, writable: bool, tls: bool) -> ModuleResult<DataId> {
        self.decls.declare_anonymous_data(writable, tls)
    }

    fn define_function_with_control_plane(
        &mut self,
        _func: FuncId,
        _context: &mut Context,
        _control: &mut ControlPlane,
    ) -> ModuleResult<()> {
        Err(ModuleError::IncompatibleDeclaration(
            "outlined functions in interpreted text control".into(),
        ))
    }

    fn define_function_bytes(
        &mut self,
        _func: FuncId,
        _alignment: u64,
        _bytes: &[u8],
        _relocations: &[ModuleReloc],
    ) -> ModuleResult<()> {
        Err(ModuleError::IncompatibleDeclaration(
            "machine code in interpreted text control".into(),
        ))
    }

    fn define_data(&mut self, id: DataId, data: &DataDescription) -> ModuleResult<()> {
        if !data.function_relocs.is_empty()
            || !data.data_relocs.is_empty()
            || data.align.is_some_and(|align| align > 16)
            || self.decls.get_data_decl(id).writable
            || self.decls.get_data_decl(id).tls
        {
            return Err(ModuleError::IncompatibleDeclaration(
                "nonconstant data in interpreted text control".into(),
            ));
        }
        let words = match &data.init {
            Init::Uninitialized => {
                return Err(ModuleError::IncompatibleDeclaration(
                    "uninitialized data in interpreted text control".into(),
                ));
            }
            Init::Zeros { size } => vec![0; size.div_ceil(16).max(1)],
            Init::Bytes { contents } => {
                let mut words = vec![0; contents.len().div_ceil(16).max(1)];
                for (word, chunk) in words.iter_mut().zip(contents.chunks(16)) {
                    let mut bytes = [0u8; 16];
                    bytes[..chunk.len()].copy_from_slice(chunk);
                    *word = u128::from_ne_bytes(bytes);
                }
                words
            }
        };
        let index = id.as_u32() as usize;
        if self.constants.len() <= index {
            self.constants.resize_with(index + 1, || None);
        }
        self.constants[index] = Some(words.into_boxed_slice());
        Ok(())
    }
}
