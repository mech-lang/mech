//! Translate the retained compact definitions into the common machine graph.
use super::{
    Activation, Body, FuncOrDataId, Linkage, ModuleRelocTarget, NativeCompileError, PreparedObject,
    symbol,
};
use crate::native_artifact::{
    compiler::backend,
    program::{footprint::MachineBodies, image::NativeCodeFootprint},
};
use cranelift_codegen::binemit::Reloc;
use std::collections::BTreeMap;

impl PreparedObject {
    pub(in crate::native_artifact::program) fn retained_footprint(
        &mut self,
    ) -> Result<(NativeCodeFootprint, BTreeMap<String, u64>), NativeCompileError> {
        let retained = self.reachable().map_err(backend)?;
        let sizes = self.retained_sizes(&retained)?;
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
            let calls = body.relocs.iter().filter_map(|reloc| {
                // FunctionOffset is a label inside code (e.g. jump tables).
                if !matches!(reloc.name, ModuleRelocTarget::User { namespace: 0, .. }) {
                    return None;
                }
                let key = symbol(&reloc.name)?;
                let FuncOrDataId::Func(child) = key else {
                    return None;
                };
                // Imports execute outside the generated stack contract.
                let Body::Text(target) = self.bodies.get(&key)? else {
                    return None;
                };
                if target.activation == Activation::Worker
                    && !matches!(
                        reloc.kind,
                        Reloc::Arm64Call | Reloc::X86CallPCRel4 | Reloc::X86CallPLTRel4
                    )
                {
                    return None;
                }
                Some(child)
            });
            bodies.define(
                id,
                NativeCodeFootprint {
                    stack_bytes,
                    code_bytes,
                },
                body.activation,
                calls,
            )?;
        }
        let measured = bodies.measure()?;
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
}
