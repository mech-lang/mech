//! Completed, initialized, disjoint selected spans use the target's bulk copy.
//! Source evaluation and fallible ownership/admission remain in the old caller.
use cranelift_codegen::{
    ir::{InstBuilder, Value, condcodes::IntCC},
    isa::TargetFrontendConfig,
};
use cranelift_frontend::FunctionBuilder;

/// Sealed compiler-local evidence for one exact bounded publication call.
/// Never serialized and never permission for a generic external operation.
pub(super) struct CopyCall {
    inst: cranelift_codegen::ir::Inst,
    function: cranelift_codegen::ir::FuncRef,
    arguments: [Value; 3],
    signature: cranelift_codegen::ir::Signature,
    maximum_bytes: u32,
}
impl CopyCall {
    pub(super) fn matches(
        &self,
        function: &cranelift_codegen::ir::Function,
        inst: cranelift_codegen::ir::Inst,
    ) -> bool {
        use cranelift_codegen::ir::{ExternalName, InstructionData, LibCall, Opcode};
        if inst != self.inst || function.dfg.insts[inst].opcode() != Opcode::Call {
            return false;
        }
        let InstructionData::Call { func_ref, .. } = function.dfg.insts[inst] else {
            return false;
        };
        let imported = &function.dfg.ext_funcs[func_ref];
        func_ref == self.function
            && matches!(imported.name, ExternalName::LibCall(LibCall::Memcpy))
            && function.dfg.signatures[imported.signature] == self.signature
            && function.dfg.inst_args(inst) == self.arguments
    }
    pub(super) fn maximum_bytes(&self) -> u32 {
        self.maximum_bytes
    }
}

pub(super) fn emit(
    b: &mut FunctionBuilder<'_>,
    target: TargetFrontendConfig,
    source: Value,
    destination: Value,
    width: u8,
    spans: &[(Value, Value)],
    maximum_bytes: u32,
) -> Vec<CopyCall> {
    debug_assert!([1, 2, 4, 8].contains(&width));
    let mut calls = Vec::new();
    for &(first, count) in spans {
        let copy = b.create_block();
        let done = b.create_block();
        let nonempty = b.ins().icmp_imm(IntCC::NotEqual, count, 0);
        b.ins().brif(nonempty, copy, &[], done, &[]);
        b.switch_to_block(copy);
        // Exact clipped source intervals fit the already checked complete
        // u32-sized spans. No pointer or memory access is reached when empty.
        let offset = b.ins().imul_imm(first, i64::from(width));
        let bytes = b.ins().imul_imm(count, i64::from(width));
        let input = b.ins().iadd(source, offset);
        let output = b.ins().iadd(destination, offset);
        b.call_memcpy(target, output, input, bytes);
        let inst = b.func.layout.last_inst(copy).expect("emitted memcpy call");
        let cranelift_codegen::ir::InstructionData::Call { func_ref, .. } = b.func.dfg.insts[inst]
        else {
            unreachable!("call_memcpy emitted another opcode")
        };
        calls.push(CopyCall {
            inst,
            function: func_ref,
            arguments: [output, input, bytes],
            signature: b.func.dfg.signatures[b.func.dfg.ext_funcs[func_ref].signature].clone(),
            maximum_bytes,
        });
        b.ins().jump(done, &[]);
        b.switch_to_block(done);
    }
    calls
}

#[cfg(test)]
#[path = "numeric_map_bulk_copy_tests.rs"]
mod tests;
