//! Save a planar expression only at the same graph node and coordinates.
//! At level z the banks hold the values computed at z-2 and z-1 for
//! their next plane. Consume both before saving the result for z+1.
//! The ordinary loop remains available for wide rows and shifted writes.
use super::*;
use crate::native_artifact::compiler::{backend, compiled_stack_bytes};
use cranelift_codegen::ir::AbiParam;
use cranelift_frontend::FunctionBuilderContext;

// Stop at the stored nodes, then include their next-plane definitions.
// If traversal exceeds the graph budget, discard this cut entirely.
fn taps(g: &Graph, root: usize, shared: &[usize]) -> Option<BTreeSet<Key>> {
    let mut all = BTreeSet::new();
    for &i in shared {
        for z in [-1, 0] {
            all.insert((i, [0, 0, z]));
        }
    }
    for &i in shared {
        visit(g, (i, [0, 0, 1]), &mut all).then_some(())?;
    }
    visit(g, (root, [0; 3]), &mut all).then_some(())?;
    for &i in shared {
        for z in [-1, 0] {
            all.remove(&(i, [0, 0, z]));
        }
    }
    Some(all)
}

// Cost each cut with its saved operands removed, including the work to
// refresh it. Limit live storage to two expressions and require at least
// three vector operations saved per additional pair of banks.
fn select(g: &Graph, root: usize, all: &BTreeSet<Key>) -> Vec<usize> {
    let mut choices = vec![];
    let mut cost = all
        .iter()
        .filter(|&&(i, _)| matches!(g.nodes[i], Node::Binary(..)))
        .count();
    for _ in 0..2 {
        let mut best = None;
        for (i, n) in g.nodes.iter().enumerate() {
            if !matches!(n, Node::Binary(..))
                || choices.contains(&i)
                || ![-1, 1].iter().all(|&z| all.contains(&(i, [0, 0, z])))
            {
                continue;
            }
            let mut tmp = choices.clone();
            tmp.push(i);
            let Some(live) = taps(g, root, &tmp) else {
                continue;
            };
            let ops = live
                .iter()
                .filter(|&&(i, _)| matches!(g.nodes[i], Node::Binary(..)))
                .count();
            if ops + 3 <= cost && best.is_none_or(|(_, saved)| ops < saved) {
                best = Some((i, ops));
            }
        }
        let Some((id, ops)) = best else {
            break;
        };
        choices.push(id);
        cost = ops;
    }
    choices
}

fn neighbors(b: &mut FunctionBuilder<'_>, at: Value, step: Value, end: Value) -> [Value; 3] {
    let first = b.ins().icmp_imm(IntCC::Equal, at, 0);
    let before = b.ins().select(first, end, at);
    let before = b.ins().isub(before, step);
    let next = b.ins().iadd(at, step);
    let wraps = b.ins().icmp(IntCC::Equal, next, end);
    let zero = b.ins().iconst(types::I64, 0);
    let after = b.ins().select(wraps, zero, next);
    [before, at, after]
}

impl Fusion {
    pub(super) fn strips<M: cranelift_module::Module>(
        &self,
        module: &mut M,
        parent: &mut FunctionBuilder<'_>,
        inputs: &BTreeMap<usize, Value>,
        checks: &BTreeSet<usize>,
        side: Value,
        output: Value,
        peer: Option<(usize, cranelift_codegen::ir::StackSlot)>,
        decline: Block,
    ) -> Result<Option<(usize, u32, usize)>, NativeCompileError> {
        let mut all = BTreeSet::new();
        // Keep the argument packet small and require at least six
        // vector operations saved per output pair before outlining.
        if self.compression.is_some()
            || inputs.len() > 14
            || !visit(&self.graph, (self.root, [0; 3]), &mut all)
        {
            return Ok(None);
        }
        let shared = select(&self.graph, self.root, &all);
        if shared.is_empty() {
            return Ok(None);
        }
        let ops = |set: &BTreeSet<Key>| {
            set.iter()
                .filter(|&&(i, _)| matches!(self.graph.nodes[i], Node::Binary(..)))
                .count()
        };
        let Some(hot) = taps(&self.graph, self.root, &shared) else {
            return Ok(None);
        };
        let saved = ops(&all).saturating_sub(ops(&hot));
        if saved < 6 {
            return Ok(None);
        }
        // A separate leaf lets all grid sites use the same bounded stack
        // space. Pass only the proved pointers and original scalar bits.
        let mut args = vec![side, output];
        for (&i, &v) in inputs {
            args.push(if matches!(self.graph.nodes[i], Node::Grid(_)) {
                v
            } else {
                let word = parent.ins().extractlane(v, 0);
                parent.ins().bitcast(types::I64, MemFlags::new(), word)
            });
        }
        if let Some((_, slot)) = peer {
            args.push(parent.ins().stack_addr(types::I64, slot, 0));
        }
        let mut sig = module.make_signature();
        sig.params = vec![AbiParam::new(types::I64); args.len()];
        sig.returns.push(AbiParam::new(types::I64));
        let id = module.declare_anonymous_function(&sig).map_err(backend)?;
        let mut ctx = module.make_context();
        ctx.func.signature = sig;
        let mut frontend = FunctionBuilderContext::new();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut frontend);
        let b = &mut builder;
        let entry = b.create_block();
        let decline_leaf = b.create_block();
        b.append_block_param(decline_leaf, types::I64);
        b.set_cold_block(decline_leaf);
        b.append_block_params_for_function_params(entry);
        b.switch_to_block(entry);
        let params = b.block_params(entry).to_vec();
        let n = params[0];
        let output = params[1];
        let plane = b.ins().imul(n, n);
        let count = b.ins().imul(n, plane);
        let mut values = BTreeMap::new();
        for (&i, &v) in inputs.keys().zip(&params[2..]) {
            let word = if matches!(self.graph.nodes[i], Node::Grid(_)) {
                v
            } else {
                let c = b.ins().bitcast(types::F64, MemFlags::new(), v);
                b.ins().splat(types::F64X2, c)
            };
            values.insert(i, word);
        }
        let loaded = &values;
        let repeated = peer.map(|(i, _)| {
            let tbl = crate::native_artifact::program::codegen::Repeated::prepare(
                b,
                *params.last().unwrap(),
                loaded[&i],
                count,
            );
            (i, tbl)
        });
        let bytes = b.ins().ishl_imm(n, 3);
        let zero = b.ins().iconst(types::I64, 0);
        let span = b.ins().ishl_imm(plane, 3);
        let volume = b.ins().ishl_imm(count, 3);

        bands::emit(
            b,
            Some((shared.as_slice(), shared.len())),
            n,
            plane,
            count,
            None,
            |b, y, z, band| {
                let steady = band.as_ref().is_some_and(|cache| cache.steady);
                let live = if steady { &hot } else { &all };
                let mut offsets = BTreeMap::new();
                let sy = b.ins().ishl_imm(y, 3);
                let sz = b.ins().ishl_imm(z, 3);
                let ys = neighbors(b, sy, bytes, span);
                let zs = neighbors(b, sz, span, volume);
                for dz in -1i8..=1 {
                    for dy in -1i8..=1 {
                        offsets.insert(
                            [dy, dz],
                            b.ins().iadd(ys[(dy + 1) as usize], zs[(dz + 1) as usize]),
                        );
                    }
                }
                let rows_for_peer = repeated.as_ref().map(|(i, table)| {
                    let off = table.offset(b, offsets[&[0, 0]], bytes);
                    let base = b.ins().iadd(loaded[i], off);
                    (*i, [base, base])
                });
                let reads = live
                    .iter()
                    .copied()
                    .filter(|&(i, _)| matches!(self.graph.nodes[i], Node::Grid(_)))
                    .collect::<BTreeSet<_>>();
                let split = reads.iter().any(|&(_, [x, _, _])| x != 0);
                let last = b.ins().iadd_imm(n, -2);
                let dst = PlaneOutput::Single {
                    data: output,
                    bank: band.as_ref(),
                };
                self.emit_rows(
                    b,
                    loaded,
                    checks,
                    n,
                    &offsets,
                    rows_for_peer,
                    &reads,
                    split,
                    last,
                    dst,
                    decline_leaf,
                );
            },
        );
        b.ins().return_(&[zero]);
        b.switch_to_block(decline_leaf);
        let one = b.ins().iconst(types::I64, 1);
        b.ins().return_(&[one]);
        b.seal_all_blocks();
        builder.finalize();
        module.define_function(id, &mut ctx).map_err(backend)?;
        let code = ctx
            .compiled_code()
            .ok_or_else(|| backend("periodic strip has no code"))?;
        let stack = compiled_stack_bytes(&code.buffer)? as usize;
        let call = module.declare_func_in_func(id, parent.func);
        let v = parent.ins().call(call, &args);
        let status = parent.inst_results(v)[0];
        let ok = parent.ins().icmp_imm(IntCC::Equal, status, 0);
        guard(parent, ok, decline, STATUS_ARITHMETIC);
        Ok(Some((saved, code.code_info().total_size, stack)))
    }
}
