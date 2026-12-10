//! Selected memory effects of the ordinary checked numeric phase lowerer.
use super::super::{production_marks, provenance::LoopSites};
use super::{Error, invalid};
use cranelift_codegen::{
    Context,
    ir::{self, InstructionData, MemFlags, Opcode, types},
};
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeIterationAction as Action,
};

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program) struct PhaseAccessAnchor {
    instruction: ir::Inst,
    marker: u32,
    address: ir::Value,
    value: Option<ir::Value>,
    scope: Option<u32>,
    width: u8,
    write: bool,
}

pub(in crate::native_artifact::program) struct PhaseAccess {
    anchor: PhaseAccessAnchor,
    address: usize,
    value: Option<usize>,
}

impl PhaseAccessAnchor {
    pub fn record(
        sites: &LoopSites,
        site: usize,
        source_action: &Action,
        instruction: ir::Inst,
        width: u8,
        address: ir::Value,
        value: Option<ir::Value>,
    ) -> Result<Option<Self>, Error> {
        let write = value.is_some();
        let source = if write {
            sites.replacement(site)
        } else {
            sites.read(site)
        };
        let Some(source) = source else {
            return Ok(None);
        };
        let marker = production_marks::phase_access(source.site, write)
            .ok_or_else(|| invalid("numeric phase access exceeds its source marker range"))?;
        let operation = if write {
            Primitive::MatrixIndexedReplace
        } else {
            Primitive::MatrixScalarAccess
        };
        if width != source.width
            || !matches!(
                source_action,
                Action::LibraryCall { template, operands, output }
                    if template.primitive() == operation
                        && operands.first() == Some(&source.row.value)
                        && operands.last() == Some(&source.selector.value)
                        && *output == source.output
            )
        {
            return Err(invalid(
                "numeric phase access changed its certified source row, selector or width",
            ));
        }
        Ok(Some(Self {
            instruction,
            marker,
            address,
            value,
            scope: source.scope,
            width,
            write,
        }))
    }

    pub fn observe(self, context: &mut Context) -> PhaseAccess {
        context.observe_pruning(self.instruction);
        if !self.write {
            context.observe_load_forwarding(self.instruction);
        }
        let address =
            context.observe_operand(self.instruction, usize::from(self.write), self.address);
        let value = self
            .value
            .map(|value| context.observe_operand(self.instruction, 0, value));
        PhaseAccess {
            anchor: self,
            address,
            value,
        }
    }
}

impl PhaseAccess {
    pub(super) fn bind(
        &self,
        context: &Context,
    ) -> Result<Option<(ir::Inst, u32, Option<u32>)>, Error> {
        let f = &context.func;
        let at = self.anchor.instruction;
        if context.was_pruned_unreachable(at) {
            return Ok(None);
        }
        let missing = || invalid("selected numeric phase changed its current row access");
        if !self.anchor.write
            && context.was_load_forwarded(at)
            && matches!(f.dfg.inst_args(at), [address]
                if context.observed_value(self.address).is_some_and(|expected| f.dfg.try_resolve_aliases(*address) == Some(expected)))
        {
            return Ok(None);
        }
        if f.layout.inst_block(at).is_none() {
            return Err(missing());
        }
        let (width, flags, offset) = match f.dfg.insts[at] {
            InstructionData::Load {
                opcode,
                flags,
                offset,
                ..
            } if !self.anchor.write => {
                let width = match opcode {
                    Opcode::Load => f.dfg.ctrl_typevar(at).bytes(),
                    Opcode::Uload8 => 1,
                    Opcode::Uload16 => 2,
                    Opcode::Uload32 => 4,
                    _ => return Err(missing()),
                };
                (width, flags, offset)
            }
            InstructionData::Store {
                opcode,
                flags,
                offset,
                ..
            } if self.anchor.write => {
                let width = match opcode {
                    Opcode::Store => f.dfg.ctrl_typevar(at).bytes(),
                    Opcode::Istore8 => 1,
                    Opcode::Istore16 => 2,
                    Opcode::Istore32 => 4,
                    _ => return Err(missing()),
                };
                (width, flags, offset)
            }
            _ => return Err(missing()),
        };
        let args = f.dfg.inst_args(at);
        let address = args[usize::from(self.anchor.write)];
        if width != u32::from(self.anchor.width)
            || flags != MemFlags::new()
            || offset != 0.into()
            || f.dfg.value_type(address) != types::I64
            || context.observed_value(self.address) != f.dfg.try_resolve_aliases(address)
            || self.value.is_some_and(|value| {
                context.observed_value(value) != f.dfg.try_resolve_aliases(args[0])
            })
        {
            return Err(missing());
        }
        Ok(Some((at, self.anchor.marker, self.anchor.scope)))
    }
}
