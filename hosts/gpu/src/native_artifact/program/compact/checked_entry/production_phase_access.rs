//! Selected memory effects of the ordinary checked numeric phase lowerer.
use super::super::{production_marks, production_values::Words, provenance::LoopSites};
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
    division: Option<(ir::Inst, [ir::Value; 2])>,
    scope: Option<u32>,
    width: u8,
    write: bool,
}

pub(in crate::native_artifact::program) struct PhaseAccess {
    anchor: PhaseAccessAnchor,
    address: usize,
    value: Option<usize>,
    division: Option<(ir::Inst, [usize; 2])>,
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
        division: Option<(ir::Inst, [ir::Value; 2])>,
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
            division,
            scope: source.scope,
            width,
            write,
        }))
    }

    pub(in crate::native_artifact::program::compact) fn collection_read(
        sites: &LoopSites,
        site: usize,
        iteration: u32,
        source: mech_engine::native_artifact::NativeMatchValue,
        element: mech_engine::native_artifact::NativeMatchValue,
        instruction: ir::Inst,
        address: ir::Value,
        width: u8,
    ) -> Result<Option<Self>, Error> {
        let site = u32::try_from(site).map_err(|_| invalid("collection read site overflows"))?;
        let Some(expected) = sites.collection_reads.get(&site) else { return Ok(None) };
        if *expected != (iteration, source, element, width) {
            return Err(invalid("collection read lost its current row and cursor"));
        }
        let marker = production_marks::phase_access(site, false)
            .ok_or_else(|| invalid("collection read exceeds its marker range"))?;
        Ok(Some(Self { instruction, marker, address, value: None, division: None, scope: Some(iteration), width, write: false }))
    }

    pub(in crate::native_artifact::program::compact) fn before_collection_compaction(
        self, function: &ir::Function,
    ) -> Result<CompactedCollectionRead, Error> {
        let address = Words::before_compaction(function, [self.address])
            .ok_or_else(|| invalid("collection read lost its selected address"))?;
        Ok(CompactedCollectionRead { anchor: self, address })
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
        let division = self.division.map(|(at, [ordinal, rows])| {
            (
                at,
                [
                    context.observe_operand(at, 0, ordinal),
                    context.observe_operand(at, 1, rows),
                ],
            )
        });
        PhaseAccess {
            anchor: self,
            address,
            value,
            division,
        }
    }
}

pub(in crate::native_artifact::program::compact) struct CompactedCollectionRead {
    anchor: PhaseAccessAnchor,
    address: Words<1>,
}

impl CompactedCollectionRead {
    pub fn observe(self, context: &mut Context) -> Result<PhaseAccess, Error> {
        let [address] = self.address.after_compaction(&context.func)
            .ok_or_else(|| invalid("collection read address did not survive value compaction"))?;
        Ok(PhaseAccessAnchor { address, ..self.anchor }.observe(context))
    }
}

impl PhaseAccess {
    // The existing checked ordinal establishes a nonempty current matrix.
    // Its layout has length = rows * columns, so the retained division by
    // these exact rows is defined even on the general matrix-order branch.
    pub(super) fn division(&self, context: &Context) -> Result<Option<ir::Inst>, Error> {
        let Some((at, operands)) = self.division else {
            return Ok(None);
        };
        let f = &context.func;
        if f.layout.inst_block(at).is_none() {
            return Ok(None);
        }
        let same = |index, value| {
            context
                .observed_value(index)
                .is_some_and(|expected| f.dfg.try_resolve_aliases(value) == Some(expected))
        };
        if !matches!(f.dfg.insts[at], InstructionData::Binary { opcode: Opcode::Udiv, args: [ordinal, rows] }
            if f.dfg.ctrl_typevar(at) == types::I64 && same(operands[0], ordinal) && same(operands[1], rows))
        {
            return Err(invalid(
                "selected numeric matrix division changed its current ordinal or rows",
            ));
        }
        Ok(Some(at))
    }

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
