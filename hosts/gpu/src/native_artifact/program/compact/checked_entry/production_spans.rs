//! Bind a proved logical append span to the current selected row operands.

use super::{
    invalid,
    production_entry::RowVersion,
    production_marks,
    production_operands::{CopySpan, Operand},
};
use crate::native_artifact::{
    NativeCompileError,
    program::{compact::recipes::Recipe, compact_invocation::production_work::Expr},
};
use cranelift_codegen::{
    Context,
    ir::{self, ValueDef},
};
use mech_engine::native_artifact::{NativeCollectionPrimitive, NativeMatchValue};
use std::collections::BTreeMap;

pub(super) struct SourceSpan {
    pub site: u32,
    pub scope: Option<u32>,
    pub previous: RowVersion,
    pub payload: RowVersion,
    pub start: NativeMatchValue,
    pub count: NativeMatchValue,
    pub result: RowVersion,
    pub width: u8,
    pub maximum_bytes: Expr,
}

impl SourceSpan {
    pub(super) fn verify_recipe(&self, actions: &[Recipe]) -> Result<(), NativeCompileError> {
        let expected = [
            self.previous.value,
            self.payload.value,
            self.start,
            self.count,
        ];
        if production_marks::span_copy(self.site).is_none()
            || !matches!(self.width, 1 | 2 | 4 | 8)
            || !matches!(actions.get(self.site as usize), Some(Recipe::Buffer {
                operation: NativeCollectionPrimitive::SequenceAppendSublist, operands, output,
            }) if operands.as_ref() == expected && *output == self.result.value)
        {
            return Err(invalid(
                "prepared append lost the certified source or span operands",
            ));
        }
        Ok(())
    }
}

/// Instructions and block parameters retain their definitions through value
/// compaction, which renumbers the original SSA handles.
#[derive(Clone, Copy)]
enum Origin {
    Result(ir::Inst, usize),
    Parameter(ir::Block, usize),
}

impl Origin {
    fn capture(function: &ir::Function, value: ir::Value) -> Option<Self> {
        match function
            .dfg
            .value_def(function.dfg.try_resolve_aliases(value)?)
        {
            ValueDef::Result(inst, lane) => Some(Self::Result(inst, lane)),
            ValueDef::Param(block, lane) => Some(Self::Parameter(block, lane)),
            _ => None,
        }
    }

    fn value(self, function: &ir::Function) -> Option<ir::Value> {
        match self {
            Self::Result(inst, lane) => function.dfg.inst_results(inst).get(lane).copied(),
            Self::Parameter(block, lane) => function.dfg.block_params(block).get(lane).copied(),
        }
    }
}

pub(in crate::native_artifact::program::compact) struct SpanAnchor {
    marker: u32,
    width: u8,
    operands: [ir::Value; 6],
}

impl SpanAnchor {
    pub fn capture(
        marker: ir::SourceLoc,
        width: usize,
        operands: [ir::Value; 6],
    ) -> Result<Self, NativeCompileError> {
        let width = u8::try_from(width)
            .ok()
            .filter(|width| matches!(width, 1 | 2 | 4 | 8))
            .ok_or_else(|| invalid("append span has unsupported byte width"))?;
        Ok(Self {
            marker: marker.bits(),
            width,
            operands,
        })
    }

    pub fn before_compaction(
        self,
        function: &ir::Function,
    ) -> Result<CompactedSpan, NativeCompileError> {
        let origins = self.operands.map(|value| Origin::capture(function, value));
        let [
            Some(destination),
            Some(previous),
            Some(source),
            Some(length),
            Some(start),
            Some(requested),
        ] = origins
        else {
            return Err(invalid(
                "append span uses an unsupported source word definition",
            ));
        };
        Ok(CompactedSpan {
            marker: self.marker,
            width: self.width,
            operands: [destination, previous, source, length, start, requested],
        })
    }
}

pub(in crate::native_artifact::program::compact) struct CompactedSpan {
    marker: u32,
    width: u8,
    operands: [Origin; 6],
}

impl CompactedSpan {
    pub fn after_compaction(
        self,
        function: &ir::Function,
    ) -> Result<SelectedSpan, NativeCompileError> {
        let values = self.operands.map(|origin| origin.value(function));
        let [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)] = values else {
            return Err(invalid(
                "value compaction lost a certified append span operand",
            ));
        };
        Ok(SelectedSpan {
            marker: self.marker,
            width: self.width,
            operands: [a, b, c, d, e, f],
        })
    }
}

pub(in crate::native_artifact::program::compact) struct SelectedSpan {
    marker: u32,
    width: u8,
    operands: [ir::Value; 6],
}

impl SelectedSpan {
    pub fn observe(self, context: &mut Context) -> ObservedSpan {
        ObservedSpan {
            marker: self.marker,
            width: self.width,
            operands: self.operands.map(|value| context.observe_value(value)),
        }
    }
}

pub(in crate::native_artifact::program::compact) struct ObservedSpan {
    pub marker: u32,
    pub width: u8,
    operands: [usize; 6],
}

impl ObservedSpan {
    pub(super) fn bind(&self, context: &Context, call: ir::Inst) -> Option<[Operand; 3]> {
        let function = &context.func;
        let mut roots = BTreeMap::new();
        let [Some(a), Some(b), Some(c), Some(d), Some(e), Some(f)] =
            self.operands.map(|index| context.observed_value(index))
        else {
            return None;
        };
        let operands = [a, b, c, d, e, f];
        for value in operands {
            let identity = match Operand::selected(function, value) {
                Some(known @ Operand::Constant(_)) => known,
                _ => Operand::CurrentWord(value),
            };
            roots.insert(value, identity);
        }
        let [destination, offset, source, length, start, requested] =
            operands.map(|value| roots[&value].clone());
        let start = Operand::minimum(start, length.clone());
        let elements = Operand::minimum(requested, Operand::difference(length, start.clone()));
        let expected = CopySpan {
            destination,
            offset,
            source,
            start,
            elements,
            width: self.width,
        }
        .operands()?;
        let &[actual_destination, actual_source, actual_count] = function.dfg.inst_args(call)
        else {
            return None;
        };
        let [Some(a), Some(b), Some(c)] = [actual_destination, actual_source, actual_count]
            .map(|value| Operand::selected_with(function, value, &roots))
        else {
            return None;
        };
        (expected == [a, b, c]).then_some(expected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::{
        ir::{AbiParam, ExtFuncData, ExternalName, InstBuilder, Signature, types},
        isa::CallConv,
    };
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn selected_append_binds_both_addresses_current_length_and_element_width() {
        let marker = production_marks::span_copy(17).unwrap();
        for mutation in 0..6 {
            let mut function = ir::Function::new();
            function
                .signature
                .params
                .extend([AbiParam::new(types::I64); 6]);
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut frontend);
            let entry = b.create_block();
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let words: [_; 6] = b.block_params(entry).try_into().unwrap();
            let [destination, previous, source, length, start, requested] = words;
            let mut signature = Signature::new(CallConv::SystemV);
            signature.params.extend([AbiParam::new(types::I64); 3]);
            let signature = b.import_signature(signature);
            let callee = b.import_function(ExtFuncData {
                name: ExternalName::testcase("copy"),
                signature,
                colocated: false,
                patchable: false,
            });
            let start = b
                .ins()
                .umin(start, if mutation == 1 { previous } else { length });
            let remaining = b.ins().isub(length, start);
            let count = b.ins().umin(requested, remaining);
            let previous = b.ins().imul_imm(previous, 2);
            let destination = b
                .ins()
                .iadd(if mutation == 2 { source } else { destination }, previous);
            let offset = b.ins().imul_imm(start, 2);
            let payload = b
                .ins()
                .iadd(if mutation == 3 { previous } else { source }, offset);
            let count = if mutation == 4 { requested } else { count };
            let bytes = b.ins().imul_imm(count, if mutation == 5 { 4 } else { 2 });
            let call = b.ins().call(callee, &[destination, payload, bytes]);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            let pending = SpanAnchor::capture(marker, 2, words)
                .unwrap()
                .before_compaction(&function)
                .unwrap();
            function.dfg.compact_values();
            let selected = pending.after_compaction(&function).unwrap();
            let mut context = Context::for_function(function);
            let selected = selected.observe(&mut context);
            assert_eq!(selected.bind(&context, call).is_some(), mutation == 0);
        }
    }
}
