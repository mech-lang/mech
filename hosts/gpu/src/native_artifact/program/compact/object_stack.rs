//! Translate the retained compact definitions into the common machine graph.
use super::{
    Body, FuncOrDataId, Linkage, ModuleRelocTarget, NativeCompileError, PreparedObject, symbol,
};
use crate::native_artifact::{
    compiler::backend,
    program::{
        footprint::{Activation, Calls, MachineBodies},
        NativeCodeFootprint,
    },
};
use cranelift_codegen::binemit::Reloc;
use cranelift_module::FuncId;
use std::collections::BTreeMap;

impl PreparedObject {
    pub(in crate::native_artifact::program) fn retained_footprint(
        &mut self,
    ) -> Result<(NativeCodeFootprint, BTreeMap<String, u64>), NativeCompileError> {
        let retained = self.reachable().map_err(backend)?;
        let sizes = self.retained_sizes(&retained)?;
        let measured = self.machine_bodies(sizes)?.measure()?;
        let entries = measured
            .peaks
            .into_iter()
            .filter_map(|(id, stack)| {
                let decl = self.declarations.get_function_decl(id);
                if decl.linkage == Linkage::Local {
                    return None;
                }
                Some((decl.name.clone()?, stack))
            })
            .collect();
        Ok((measured.footprint, entries))
    }

    pub(in crate::native_artifact::program::compact) fn machine_bodies(
        &self,
        sizes: BTreeMap<FuncId, u64>,
    ) -> Result<MachineBodies, NativeCompileError> {
        let mut bodies = MachineBodies::default();
        for (id, code_bytes) in sizes {
            let Body::Text(body) = &self.bodies[&FuncOrDataId::Func(id)] else {
                unreachable!()
            };
            let stack_bytes = body
                .frame
                .clone()
                .ok_or(NativeCompileError::StackMetadata {
                    reason: "missing retained function frame",
                })??;
            let mut calls = Calls::default();
            for reloc in &body.relocs {
                // FunctionOffset is a label inside code (e.g. jump tables).
                if !matches!(reloc.name, ModuleRelocTarget::User { namespace: 0, .. }) {
                    continue;
                }
                let Some(key @ FuncOrDataId::Func(child)) = symbol(&reloc.name) else {
                    continue;
                };
                let Some(Body::Text(target)) = self.bodies.get(&key) else {
                    continue; // Imported calls carry no generated text.
                };
                let direct = matches!(
                    reloc.kind,
                    Reloc::Arm64Call | Reloc::X86CallPCRel4 | Reloc::X86CallPLTRel4
                );
                if direct || target.activation != Activation::Worker {
                    calls.invoke(child, 0);
                }
            }
            bodies.publish(
                id,
                NativeCodeFootprint {
                    stack_bytes,
                    code_bytes,
                },
                body.activation,
                calls,
            )?;
        }
        Ok(bodies)
    }
}
