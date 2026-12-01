use super::{
    invalid,
    provenance::{HEADER, LATCH, SITE_MASK},
};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::{Block, Function, Opcode};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug)]
pub(super) struct Cycle {
    pub id: u32,
    pub header: Block,
    pub latch: Block,
}
impl Cycle {
    pub fn edge(self, from: Block, to: Block) -> bool {
        from == self.latch && to == self.header
    }
}
fn order(f: &Function, entry: Block, cut: Option<Cycle>) -> Option<Vec<Block>> {
    let mut path = BTreeSet::new();
    let mut done = BTreeSet::new();
    let mut result = Vec::new();
    let mut stack = vec![(entry, false)];
    while let Some((b, exit)) = stack.pop() {
        if done.contains(&b) {
            continue;
        }
        if exit {
            path.remove(&b);
            done.insert(b);
            result.push(b)
        } else {
            if !path.insert(b) {
                return None;
            }
            stack.push((b, true));
            stack.extend(
                f.block_successors(b)
                    .filter(|&next| !cut.is_some_and(|c| c.edge(b, next)))
                    .map(|n| (n, false)),
            );
        }
    }
    Some(result)
}
pub(super) fn selected(
    f: &Function,
    entry: Block,
) -> Result<(Vec<Block>, Option<Cycle>), NativeCompileError> {
    if let Some(blocks) = order(f, entry, None) {
        return Ok((blocks, None));
    }
    let mut header = None;
    let mut latch = None;
    let mut all = BTreeSet::new();
    let mut todo = vec![entry];
    while let Some(b) = todo.pop() {
        if !all.insert(b) {
            continue;
        }
        todo.extend(f.block_successors(b));
        let terminator = f
            .layout
            .last_inst(b)
            .ok_or_else(|| invalid("empty generated control block"))?;
        for inst in f.layout.block_insts(b) {
            let bits = f.srcloc(inst).bits();
            let slot = match bits & !SITE_MASK {
                HEADER if inst == terminator => &mut header,
                LATCH if inst == terminator && f.dfg.insts[inst].opcode() == Opcode::Jump => {
                    &mut latch
                }
                HEADER | LATCH => {
                    return Err(invalid(
                        "generated loop provenance moved off its control edge",
                    ));
                }
                _ => continue,
            };
            if slot.replace((b, bits & SITE_MASK)).is_some() {
                return Err(invalid("duplicated generated loop marker"));
            }
        }
    }
    let ((header, id), (latch, back)) = header
        .zip(latch)
        .ok_or_else(|| invalid("generated cycle lacks certified header or backedge"))?;
    if id != back || header == latch || !f.block_successors(latch).eq([header]) {
        return Err(invalid(
            "generated backedge does not target its certified header",
        ));
    }
    let mut without_header = BTreeSet::new();
    let mut todo = vec![entry];
    while let Some(b) = todo.pop() {
        if b == header || !without_header.insert(b) {
            continue;
        }
        if b == latch {
            return Err(invalid("generated loop header does not dominate the latch"));
        }
        todo.extend(f.block_successors(b));
    }
    let cycle = Cycle { id, header, latch };
    let blocks =
        order(f, entry, Some(cycle)).ok_or_else(|| invalid("additional generated CFG cycle"))?;
    Ok((blocks, Some(cycle)))
}
