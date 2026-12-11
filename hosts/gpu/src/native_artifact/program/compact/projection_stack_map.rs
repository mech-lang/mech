//! A fixed map whose only resulting matrix is read, never passed or returned.
//! Its private stack view survives the following checked consumers and their
//! ordinary replay, and cannot alias the next invocation of this producer.
use super::*;
use mech_engine::native_artifact::{
    NativeCollectionPrimitive as Primitive, NativeProgramReadRole as Read,
};

pub(in super::super) struct StackMap<'a> {
    pub source: &'a Replacement,
    pub sites: BTreeSet<usize>,
    pub bytes: u32,
    retire: Vec<usize>,
}

impl<'a> StackMap<'a> {
    pub fn derive(
        plan: &Plan,
        flow: &Flow,
        owners: &OwnerFlow,
        layout: &Layout,
        proof: &'a Proof,
        consumer: &ProjectionConsumers,
        normalized: u32,
        consumers: &BTreeSet<usize>,
    ) -> Option<Self> {
        let map = proof.actions.iter().find_map(|(_, op)| match op {
            Operation::Map { replacement }
                if replacement.target == consumer.normalized
                    && replacement.source.output == normalized
                    && replacement.source.after as usize == consumer.producer =>
            {
                Some(replacement.as_ref())
            }
            _ => None,
        })?;
        let src = &map.source;
        let region = &src.region;
        let bytes = u32::try_from(src.elements.checked_mul(8)?).ok()?;
        if src.extents != [consumer.rows, 1]
            || src.count != src.elements
            || bytes == 0
            || bytes > STACK_LIMIT
            || region.output_width != 8
            || region.rectangle.is_some()
            || region.reduction.is_some()
            || !region.nested.is_empty()
        {
            return None;
        }
        let last = *src.completion.last()?;
        let Action::LibraryCall {
            template, output, ..
        } = plan.blocks()[last as usize].action()
        else {
            return None;
        };
        if template.primitive() != Primitive::MatrixTranspose || output.get() != normalized {
            return None;
        }
        let at = src.entry as usize;
        let sites: BTreeSet<_> = src
            .source_sites()
            .chain([region.exit])
            .map(|s| s as usize)
            .collect();
        let inputs: BTreeSet<_> = region
            .matrices
            .iter()
            .map(|m| m.value)
            .chain(src.scalar_values())
            .collect();
        let owner = layout.slot(normalized) + ARRAY_OWNER;
        if owners.live_at_entry(at, owner)
            || !sites.is_disjoint(consumers)
            || !region_boundary(&flow.successors, &sites, at, consumer.producer)
            || !stable_inputs(
                &flow.defs,
                &flow.uses,
                &sites,
                &inputs,
                &BTreeSet::from([normalized]),
            )
            || plan
                .activation_boundary()
                .is_some_and(|s| sites.contains(&(s as usize)))
            || sites.iter().any(|&s| flow.complete[s])
        {
            return None;
        }
        let facts = plan.facts();
        let roles = facts.read_roles(*output).ok()?;
        if roles.is_empty() || !roles.iter().all(|role| {
            let Read::Action(site) = *role else { return false; };
            consumers.contains(&(site as usize))
                && matches!(plan.blocks()[site as usize].action(),
                    Action::LibraryCall { template, operands, output: cell, .. }
                    if plan.values()[cell.get() as usize].scalar_kind() == Some(NativeScalarKind::F64)
                        && operands.iter().skip(1).all(|index| plan.values()[index.get() as usize].scalar_kind() == Some(NativeScalarKind::U64))
                        && matches!(template.primitive(), Primitive::MatrixScalarAccess | Primitive::MatrixCellAccess)
                        && operands.first() == Some(output))
        }) {
            return None;
        }
        Some(Self {
            source: map,
            sites,
            bytes,
            retire: owners.retire_bypass(at, consumer.producer, &[owner]),
        })
    }

    pub fn emit<M: Module>(
        &self,
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        words: &Words,
        layout: &Layout,
        arrays: &Arrays,
        collections: &Collections,
        plan: &Plan,
        after: Block,
        error: Block,
    ) -> Result<(), NativeCompileError> {
        let src = &self.source.source;
        let region = &src.region;
        let ordinary = b.create_block();
        let builder = collections.view(b, region.collection);
        let fresh = b.ins().icmp_imm(IntCC::Equal, builder[5], 0);
        require(b, fresh, ordinary);
        let mode =
            arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
        let mode = module.declare_func_in_func(mode, b.func);
        let call = b.ins().call(mode, &[arrays.heap]);
        let bounded = b.inst_results(call)[0];
        let automatic = b.ins().icmp_imm(IntCC::Equal, bounded, 0);
        require(b, automatic, ordinary);

        let mut views = Vec::new();
        for matrix in &region.matrices {
            let base = layout.slot(matrix.value);
            let [ptr, len, cap, rows, cols] = [0, 1, 2, 3, 4].map(|n| words.read(b, base + n));
            let fits = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, len, cap);
            require(b, fits, ordinary);
            views.push([ptr, len, rows, cols]);
        }
        let captures = region
            .captures
            .iter()
            .map(|&v| (v, words.read(b, layout.slot(v))))
            .collect();
        let slot = b.create_sized_stack_slot(cranelift_codegen::ir::StackSlotData::new(
            cranelift_codegen::ir::StackSlotKind::ExplicitSlot,
            self.bytes,
            3,
        ));
        let backing = b.ins().stack_addr(types::I64, slot, 0);
        let bytes = b.ins().iconst(types::I64, i64::from(self.bytes));
        let count = b.ins().iconst(types::I64, src.count as i64);
        let first = words.read(b, layout.slot(src.first));
        emit_compact_map(
            b,
            region,
            plan,
            CompactMapInput::Range { first, count },
            &views,
            &captures,
            Some(CompactMapOutput {
                data: backing,
                bytes,
                write_back: None,
                // Every coordinate is evaluated into private scratch.
                deferred: false,
                current_rectangle: None,
                squares: None,
            }),
            None,
            ordinary,
        )?;
        let zero = b.ins().iconst(types::I64, 0);
        let one = b.ins().iconst(types::I64, 1);
        // The transpose of one populated row preserves physical cell order.
        // All read roles are scalar and confined to the following interval.
        arrays::write(
            words,
            b,
            layout.slot(src.output),
            &[backing, count, count, count, one, zero],
        );
        arrays.source(src.entry as usize);
        arrays.work(b, work_events::PHASE, |_| one);
        arrays.work(b, work_events::CELLS, |_| count);
        arrays.retire(b, words, &self.retire, error);
        b.ins().jump(after, &[]);
        b.switch_to_block(ordinary);
        Ok(())
    }
}
