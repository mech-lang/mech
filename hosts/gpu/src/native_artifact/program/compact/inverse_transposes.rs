//! An exclusive locally produced bank can supply both consecutive transposes.
//! Each source instruction still validates its own geometry and settles its
//! output and old owners. Only the intermediate has noncanonical cell order;
//! the sealed immediate consumer transposes it back before it can be observed.
use super::super::{flow::Flow, owner_flow::OwnerFlow, phases::Phase};
use super::*;
use crate::native_artifact::program::prepare::PreparedNativeProgram;
use cranelift_codegen::ir::FuncRef;
use cranelift_frontend::Variable;
use mech_engine::native_artifact::{
    NativeIterationAction as Action, NativeProgramFacts, NativeProgramProducerRole as Producer,
    NativeProgramReadRole as Read,
};

/// A collection's builder and its finished value share a logical home. The
/// finish must be the only completed producer and dominate the first use.
fn local_backing_site(facts: &NativeProgramFacts<'_>, value: Source) -> Option<u32> {
    let plan = facts.plan();
    match facts.definition_sites(value.get()).ok()? {
        [definition] if definition.role() == Producer::Library => {
            let site = definition.site()?;
            let Action::LibraryCall {
                template, output, ..
            } = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            (*output == value
                && (template.f64_matrix_product()
                    || template.f64_matrix_unary_op().is_some()
                    || template.f64_matrix_sum_axis().is_some()
                    || template.f64_matrix_binary_op().is_some()))
            .then_some(site)
        }
        [a, b] => {
            let (builder, finish) = if a.role() == Producer::CollectionBuilder {
                (a, b)
            } else {
                (b, a)
            };
            if builder.role() != Producer::CollectionBuilder
                || finish.role() != Producer::MaterializedCollection
            {
                return None;
            }
            let start = builder.site()?;
            let site = finish.site()?;
            let Action::CollectionBegin { collection } = plan.blocks()[start as usize].action()
            else {
                return None;
            };
            let Action::CollectionFinish {
                collection: completed,
            } = plan.blocks()[site as usize].action()
            else {
                return None;
            };
            (collection == completed && plan.collections()[*collection as usize].output() == value)
                .then_some(site)
        }
        _ => None,
    }
}

#[derive(Clone, Copy)]
enum Site {
    First { choice: Variable, source: usize },
    Second { choice: Variable },
}
pub(in crate::native_artifact::program::compact) struct Pairs {
    sites: BTreeMap<usize, Site>,
    ports: Vec<usize>,
    checks: Option<(FuncRef, FuncRef)>,
}
impl Pairs {
    pub(in crate::native_artifact::program::compact) fn derive<M: cranelift_module::Module>(
        module: &mut M,
        b: &mut FunctionBuilder<'_>,
        zero: Value,
        prepared: &PreparedNativeProgram,
        flow: &Flow,
        layout: &Layout,
        actions: &[Recipe],
        owners: &OwnerFlow,
        phases: &[&Phase],
        views: &BTreeMap<usize, ProductView>,
        enabled: bool,
    ) -> Result<Self, NativeCompileError> {
        let mut pairs = Self {
            sites: BTreeMap::new(),
            ports: Vec::new(),
            checks: None,
        };
        if !enabled {
            return Ok(pairs);
        }
        let plan = prepared.plan();
        let facts = plan.facts();
        // Every input span must be enumerable. Reusing a local result may
        // otherwise make an externally observable alias last beyond the call.
        let mut port = 0;
        for &id in &flow.inputs {
            let ty = layout.ty(id);
            match &ty.kind {
                LayoutKind::Scalar { .. } => {}
                LayoutKind::Array { element }
                    if matches!(
                        element.kind,
                        LayoutKind::Scalar {
                            bytes: 8,
                            float: true,
                            ..
                        }
                    ) =>
                {
                    pairs.ports.push(port)
                }
                _ => return Ok(pairs),
            }
            port += ty.words;
        }
        for (first, action) in actions.iter().enumerate() {
            let Recipe::Numeric {
                operation,
                operands,
                output: middle,
            } = action
            else {
                continue;
            };
            let [source] = operands.as_ref() else {
                continue;
            };
            if operation.kernel != Kernel::Transpose
                || !flow.reachable[first]
                || pairs.sites.contains_key(&first)
            {
                continue;
            }
            let [second] = flow.successors[first].as_slice() else {
                continue;
            };
            let second = *second;
            let Recipe::Numeric {
                operation: next,
                operands: uses,
                output,
            } = &actions[second]
            else {
                continue;
            };
            if next.kernel != Kernel::Transpose
                || uses.as_ref() != [*middle]
                || source == middle
                || middle == output
                || source == output
                || views.contains_key(&first)
                || views.contains_key(&second)
                || pairs.sites.contains_key(&second)
                || facts.read_roles(*middle).ok() != Some(&[Read::Action(second as u32)][..])
                || facts.read_roles(*source).ok() != Some(&[Read::Action(first as u32)][..])
                || plan.activation_boundary() == Some(second as u32)
            {
                continue;
            }
            let Ok([def]) = facts.definition_sites(middle.get()) else {
                continue;
            };
            if def.site() != Some(first as u32) {
                continue;
            }
            let Some(at) = local_backing_site(&facts, *source) else {
                continue;
            };
            if !facts.strictly_dominates(at, first as u32).unwrap_or(false)
                || !facts
                    .strictly_dominates(first as u32, second as u32)
                    .unwrap_or(false)
                || flow.successors.iter().enumerate().any(|(from, tos)| {
                    from != first && flow.reachable[from] && tos.contains(&second)
                })
            {
                continue;
            }
            let backing = layout.slot(source.get());
            let owner = backing + ARRAY_OWNER;
            if phases.iter().any(|phase| {
                phase
                    .view_conflict(
                        plan,
                        &[first, second],
                        &[layout.slot(middle.get()) + ARRAY_OWNER],
                        owner,
                        owners,
                    )
                    .is_some()
            }) {
                continue;
            }
            let choice = b.declare_var(types::I64);
            b.def_var(choice, zero);
            pairs.sites.insert(
                first,
                Site::First {
                    choice,
                    source: backing,
                },
            );
            pairs.sites.insert(second, Site::Second { choice });
        }
        if !pairs.sites.is_empty() {
            let bounded =
                arrays::declare_import(module, "mech_compact_requires_source_allocations", 1, 1)?;
            let private = arrays::declare_import(module, "mech_compact_exclusive_f64", 4, 1)?;
            pairs.checks = Some((
                module.declare_func_in_func(bounded, b.func),
                module.declare_func_in_func(private, b.func),
            ));
        }
        Ok(pairs)
    }

    pub(in crate::native_artifact::program::compact) fn sites(
        &self,
    ) -> impl Iterator<Item = usize> + '_ {
        self.sites.keys().copied()
    }

    pub(in crate::native_artifact::program::compact) fn select(
        &self,
        b: &mut FunctionBuilder<'_>,
        packet: Value,
        words: &Words,
        arrays: &Arrays,
        site: usize,
        ordinary: bool,
    ) -> Result<Option<Value>, NativeCompileError> {
        let Some(step) = self.sites.get(&site) else {
            return Ok(None);
        };
        let (bounded, exclusive) = self.checks.expect("proved pair has heap guards");
        let zero = b.ins().iconst(types::I64, 0);
        let choice = match *step {
            Site::First { choice, source } => {
                b.def_var(choice, zero);
                if !ordinary {
                    return Ok(None);
                }
                let old = words.read(b, source);
                let cells = words.read(b, source + 1);
                let owner = words.read(b, source + ARRAY_OWNER);
                let join = b.create_block();
                b.append_block_param(join, types::I64);
                let inspect = b.create_block();
                let call = b.ins().call(bounded, &[arrays.heap]);
                let restricted = b.inst_results(call)[0];
                b.ins().brif(restricted, join, &[zero.into()], inspect, &[]);
                b.switch_to_block(inspect);
                let bytes = b.ins().imul_imm(cells, 8);
                let (end, overflow) = b.ins().uadd_overflow(old, bytes);
                let cap = b.ins().icmp_imm(
                    IntCC::UnsignedLessThanOrEqual,
                    cells,
                    (isize::MAX / 8) as i64,
                );
                let in_range = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                let mut valid = b.ins().band(in_range, cap);
                for &port in &self.ports {
                    let offset = crate::native_artifact::compiler::offset;
                    let base = b
                        .ins()
                        .load(types::I64, MemFlags::new(), packet, offset(port)?);
                    let len = b
                        .ins()
                        .load(types::I64, MemFlags::new(), packet, offset(port + 1)?);
                    let small = b.ins().icmp_imm(
                        IntCC::UnsignedLessThanOrEqual,
                        len,
                        (isize::MAX / 8) as i64,
                    );
                    let size = b.ins().imul_imm(len, 8);
                    let (limit, overflow) = b.ins().uadd_overflow(base, size);
                    let fits = b.ins().icmp_imm(IntCC::Equal, overflow, 0);
                    let before = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, limit, old);
                    let after = b.ins().icmp(IntCC::UnsignedLessThanOrEqual, end, base);
                    let empty = b.ins().icmp_imm(IntCC::Equal, len, 0);
                    let outside = b.ins().bor(before, after);
                    let outside = b.ins().bor(outside, empty);
                    let ok = b.ins().band(small, fits);
                    let ok = b.ins().band(ok, outside);
                    valid = b.ins().band(valid, ok);
                }
                let inspect_owner = b.create_block();
                b.ins()
                    .brif(valid, inspect_owner, &[], join, &[zero.into()]);
                b.switch_to_block(inspect_owner);
                let call = b.ins().call(exclusive, &[arrays.heap, owner, old, cells]);
                let unique = b.inst_results(call)[0];
                b.ins().jump(join, &[unique.into()]);
                b.switch_to_block(join);
                let chosen = b.block_params(join)[0];
                b.def_var(choice, chosen);
                chosen
            }
            Site::Second { choice } => {
                let chosen = b.use_var(choice);
                b.def_var(choice, zero);
                chosen
            }
        };
        arrays.work(b, arrays::work_events::PHASE, |_| choice);
        Ok(Some(b.ins().icmp_imm(IntCC::NotEqual, choice, 0)))
    }
}

#[cfg(test)]
#[path = "inverse_transposes_tests.rs"]
mod tests;
