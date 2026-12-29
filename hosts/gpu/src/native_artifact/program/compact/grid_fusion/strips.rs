//! Save a planar expression only at the same graph node and coordinates.
//! At level z the banks hold the values computed at z-2 and z-1 for
//! their next plane. Consume both before saving the result for z+1.
//! The ordinary loop remains available for wide rows and shifted writes.
use super::*;

// Stop at the stored nodes, then include their next-plane definitions.
// If traversal exceeds the graph budget, discard this cut entirely.
pub(super) fn taps(g: &Graph, root: usize, shared: &[usize]) -> Option<BTreeSet<Key>> {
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
pub(super) fn select(g: &Graph, root: usize, all: &BTreeSet<Key>) -> Vec<usize> {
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
        graph: &Graph,
        module: &mut M,
        parent: &mut FunctionBuilder<'_>,
        inputs: &BTreeMap<usize, Value>,
        checks: &BTreeSet<usize>,
        side: Value,
        output: Value,
        peer: Option<(usize, cranelift_codegen::ir::StackSlot)>,
        heap: Value,
    ) -> Result<Option<(usize, u32, usize, Option<Value>)>, NativeCompileError> {
        let mut all = BTreeSet::new();
        // Keep the argument packet small and require at least six
        // vector operations saved per output pair before outlining.
        if self.compression.is_some()
            || inputs.len() > 14
            || !visit(graph, (self.root, [0; 3]), &mut all)
        {
            return Ok(None);
        }
        let shared = select(graph, self.root, &all);
        if shared.is_empty() {
            return Ok(None);
        }
        let ops = |set: &BTreeSet<Key>| {
            set.iter()
                .filter(|&&(i, _)| matches!(graph.nodes[i], Node::Binary(..)))
                .count()
        };
        let Some(hot) = taps(graph, self.root, &shared) else {
            return Ok(None);
        };
        let saved = ops(&all).saturating_sub(ops(&hot));
        if saved < 6 {
            return Ok(None);
        }
        // A separate leaf lets all grid sites use the same bounded stack
        // space. Pass only the proved pointers and original scalar bits.
        let team = (self.workers > 1).then_some((heap, self.workers, side));
        // Build the immutable prefix directory before sharing it. The
        // workers see a fully initialized directory for this extent.
        if team.is_some()
            && let Some((i, slot)) = peer
        {
            let directory = parent.ins().stack_addr(types::I64, slot, 0);
            let plane = parent.ins().imul(side, side);
            let count = parent.ins().imul(plane, side);
            crate::native_artifact::program::codegen::Repeated::prepare(
                parent, directory, inputs[&i], count,
            );
        }
        let leaf = leaf::outline(
            module,
            parent,
            graph,
            inputs,
            vec![side, output],
            peer.map(|(_, slot)| slot),
            true,
            team,
            |b, params, loaded, range| {
                let n = params[0];
                let output = params[1];
                let plane = b.ins().imul(n, n);
                let count = b.ins().imul(n, plane);
                let repeated = peer.map(|(i, _)| {
                    use crate::native_artifact::program::codegen::Repeated;
                    let table = *params.last().unwrap();
                    let tbl = if range.is_some() {
                        Repeated::prepared(b, table, count)
                    } else {
                        Repeated::prepare(b, table, loaded[&i], count)
                    };
                    (i, tbl)
                });
                let bytes = b.ins().ishl_imm(n, 3);
                let peak = Peak::start(b, checks);
                let span = b.ins().ishl_imm(plane, 3);
                let volume = b.ins().ishl_imm(count, 3);

                let window = range.map(|r| {
                    [
                        b.ins().imul(r.begin, n),
                        b.ins().imul(r.end, n),
                        b.ins().iconst(types::I64, 0),
                        count,
                    ]
                });
                bands::emit(
                    b,
                    Some((shared.as_slice(), shared.len())),
                    n,
                    plane,
                    count,
                    window,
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
                            .filter(|&(i, _)| matches!(graph.nodes[i], Node::Grid(_)))
                            .collect::<BTreeSet<_>>();
                        let split = reads.iter().any(|&(_, [x, _, _])| x != 0);
                        let last = b.ins().iadd_imm(n, -2);
                        let dst = PlaneOutput::Single {
                            data: output,
                            bank: band.as_ref(),
                        };
                        self.emit_rows(
                            graph,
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
                            peak,
                        );
                    },
                );
                let exponent = match peak {
                    Some(p) => p.finish(b),
                    None => b.ins().iconst(types::I64, 0),
                };
                Some(exponent)
            },
        )?;
        let exponent = if checks.is_empty() { None } else { leaf.result };
        Ok(Some((saved, leaf.code, leaf.stack, exponent)))
    }
}
