//! Compiler-local physical-work certificate for an optional numeric transaction.
//!
//! Source proofs supply prices, loop maxima and already-paid traversal edges.
//! This module independently checks their coverage against the emitted CFG. An
//! unsuccessful certificate disables the optional path; it is not a source error.
use super::readonly_numeric::post_write_calls::SourceCalls;
use cranelift_codegen::flowgraph::ControlFlowGraph;
use cranelift_codegen::ir::{Block, Function, Opcode};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Every newly emitted block must belong to exactly one price/epoch. Explicit
/// outer backedges are paid by actual traversal counters, rather than by one
/// summary invocation's price. Their source/debit correspondence is a caller
/// proof obligation; this module verifies that they are actual natural edges.
#[derive(Clone, Debug, Default)]
pub(super) struct Coverage {
    pub blocks: BTreeSet<Block>,
    pub entries: BTreeSet<Block>,
    pub exits: BTreeSet<Block>,
    pub paid_backedges: BTreeSet<(Block, Block)>,
}

/// The two attempts and any initialization/reset share the SAME original price.
/// Raw integer/float comparisons are compute instructions. `comparison_work`
/// bounds separately metered semantic comparison events, not `icmp` opcodes.
#[derive(Clone, Debug, Default)]
pub(super) struct Part {
    pub name: String,
    pub speculative: BTreeSet<Block>,
    pub baseline: BTreeSet<Block>,
    pub auxiliary: BTreeSet<Block>,
    pub static_limit: u64,
    pub compute_limit: u64,
    pub comparison_work: u64,
    pub comparison_limit: u64,
}

/// A source-emitter proof of at most `maximum` body iterations. Header/exit
/// visits are conservatively included by weighting ALL natural-loop members
/// by `maximum + 1`. These are action-internal loops, never outer phase trips.
#[derive(Clone, Debug)]
pub(super) struct LoopBound {
    pub header: Block,
    pub latches: BTreeSet<Block>,
    pub maximum: u64,
}

#[derive(Clone, Debug, serde::Serialize)]
pub(super) struct PartReport {
    pub name: String,
    pub static_instructions: u64,
    pub speculative_compute: u64,
    pub baseline_compute: u64,
    pub auxiliary_compute: u64,
    pub combined_compute: u64,
    pub static_limit: u64,
    pub compute_limit: u64,
    pub comparison_work: u64,
    pub comparison_limit: u64,
}

#[derive(Clone, Debug, serde::Serialize)]
pub(super) struct CertificateReport {
    pub parts: Vec<PartReport>,
    pub blocks: usize,
    pub loops: usize,
    pub paid_backedges: usize,
}

struct Graph {
    blocks: Vec<Block>,
    index: BTreeMap<Block, usize>,
    successors: Vec<Vec<usize>>,
    predecessors: Vec<Vec<usize>>,
    entries: BTreeSet<usize>,
    reachable: Vec<bool>,
    dominators: Vec<Vec<u64>>,
}
impl Graph {
    fn new(
        function: &Function,
        coverage: &Coverage,
        source_calls: &SourceCalls,
    ) -> Result<Self, &'static str> {
        // Bound compiler-only audit storage; larger graphs retain the baseline.
        if coverage.blocks.is_empty() || coverage.blocks.len() > 8192 {
            return Err("transaction certificate graph size is unsupported");
        }
        if coverage.entries.is_empty()
            || !coverage.entries.is_subset(&coverage.blocks)
            || !coverage.exits.is_disjoint(&coverage.blocks)
        {
            return Err("transaction certificate entry/exit inventory differs");
        }
        let inserted = function.layout.blocks().collect::<BTreeSet<_>>();
        if !coverage.blocks.is_subset(&inserted) {
            return Err("transaction certificate contains an uninserted block");
        }
        let cfg = ControlFlowGraph::with_function(function);
        let blocks = coverage.blocks.iter().copied().collect::<Vec<_>>();
        let index = blocks
            .iter()
            .enumerate()
            .map(|(i, &b)| (b, i))
            .collect::<BTreeMap<_, _>>();
        let mut successors = vec![Vec::new(); blocks.len()];
        let mut predecessors = vec![Vec::new(); blocks.len()];
        for (i, &block) in blocks.iter().enumerate() {
            let Some(last) = function.layout.last_inst(block) else {
                return Err("transaction certificate contains an unfinished block");
            };
            if !function.dfg.insts[last].opcode().is_terminator() {
                return Err("transaction certificate contains an unfinished terminator");
            }
            for inst in function.layout.block_insts(block) {
                let opcode = function.dfg.insts[inst].opcode();
                if opcode == Opcode::Debugtrap
                    || (opcode.is_call() && !source_calls.contains(inst, block))
                    || opcode.is_return()
                    || function.dfg.insts[inst].trap_code().is_some()
                {
                    return Err("transaction work contains an observable call or exit");
                }
            }
            for to in cfg.succ_iter(block) {
                if let Some(&j) = index.get(&to) {
                    successors[i].push(j);
                } else if !coverage.exits.contains(&to) {
                    return Err("transaction certificate omits an outgoing edge");
                }
            }
            for pred in cfg.pred_iter(block) {
                if let Some(&j) = index.get(&pred.block) {
                    predecessors[i].push(j);
                } else if !coverage.entries.contains(&block) {
                    return Err("transaction certificate omits an incoming edge");
                }
            }
        }
        let entries = coverage
            .entries
            .iter()
            .map(|b| index[b])
            .collect::<BTreeSet<_>>();
        let mut reachable = vec![false; blocks.len()];
        let mut pending = entries.iter().copied().collect::<Vec<_>>();
        while let Some(i) = pending.pop() {
            if !reachable[i] {
                reachable[i] = true;
                pending.extend(successors[i].iter().copied());
            }
        }
        // Bitsets keep the closed-region dominator audit bounded even for
        // duplicated phases. Multiple entries have a common virtual predecessor.
        let words = blocks.len().div_ceil(64);
        let mut live_bits = vec![0u64; words];
        for (i, &live) in reachable.iter().enumerate() {
            if live {
                live_bits[i / 64] |= 1u64 << (i % 64);
            }
        }
        let mut dominators = vec![live_bits; blocks.len()];
        for &entry in &entries {
            dominators[entry].fill(0);
            dominators[entry][entry / 64] |= 1u64 << (entry % 64);
        }
        loop {
            let mut changed = false;
            for i in 0..blocks.len() {
                if !reachable[i] || entries.contains(&i) {
                    continue;
                }
                let mut incoming = predecessors[i].iter().copied().filter(|&j| reachable[j]);
                let Some(first) = incoming.next() else {
                    return Err("transaction live block has no inventoried entry");
                };
                let mut next = dominators[first].clone();
                for j in incoming {
                    for (word, &other) in next.iter_mut().zip(&dominators[j]) {
                        *word &= other;
                    }
                }
                next[i / 64] |= 1u64 << (i % 64);
                if next != dominators[i] {
                    dominators[i] = next;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        Ok(Self {
            blocks,
            index,
            successors,
            predecessors,
            entries,
            reachable,
            dominators,
        })
    }
    fn dominates(&self, header: usize, block: usize) -> bool {
        self.reachable[block] && self.dominators[block][header / 64] & (1u64 << (header % 64)) != 0
    }
    fn edge(&self, from: usize, to: usize) -> bool {
        self.successors[from].contains(&to)
    }
    fn acyclic_without(&self, removed: &BTreeSet<(usize, usize)>) -> bool {
        let mut degree = vec![0usize; self.blocks.len()];
        for (i, successors) in self.successors.iter().enumerate() {
            if !self.reachable[i] {
                continue;
            }
            for &j in successors {
                if !removed.contains(&(i, j)) {
                    degree[j] += 1;
                }
            }
        }
        let mut pending = degree
            .iter()
            .enumerate()
            .filter_map(|(i, &n)| (self.reachable[i] && n == 0).then_some(i))
            .collect::<VecDeque<_>>();
        let mut visited = 0;
        while let Some(i) = pending.pop_front() {
            visited += 1;
            for &j in &self.successors[i] {
                if !removed.contains(&(i, j)) {
                    degree[j] -= 1;
                    if degree[j] == 0 {
                        pending.push_back(j);
                    }
                }
            }
        }
        visited == self.reachable.iter().filter(|&&live| live).count()
    }
}

/// Check actual graph coverage and both attempts against unchanged prices.
/// Maxima and paid-edge/source correspondences must come from checked emitters;
/// neither caller metadata nor a serialized descriptor can supply this authority.
/// Source/typed-view proofs must separately establish that every implicit trap
/// (e.g. a load or integer division) is guarded. This cost certificate does not
/// turn a possibly invalid address or divisor into a valid operand. Exit targets
/// must be real source-proved loan boundaries, not omitted same-loan bridges.
pub(super) fn certify_with_context(
    function: &Function,
    coverage: &Coverage,
    parts: &[Part],
    loops: &[LoopBound],
    source_calls: &SourceCalls,
    detail: &mut Option<String>,
) -> Result<CertificateReport, &'static str> {
    let graph = Graph::new(function, coverage, source_calls)?;
    let mut owners = BTreeMap::<Block, (usize, usize)>::new();
    for (part, price) in parts.iter().enumerate() {
        for (epoch, blocks) in [&price.speculative, &price.baseline, &price.auxiliary]
            .into_iter()
            .enumerate()
        {
            for &block in blocks {
                if !coverage.blocks.contains(&block)
                    || owners.insert(block, (part, epoch)).is_some()
                {
                    return Err("transaction certificate block prices overlap or escape");
                }
            }
        }
    }
    if source_calls
        .blocks()
        .any(|block| !matches!(owners.get(&block), Some((_, 1))))
    {
        return Err("a canonical source hook is outside the baseline epoch");
    }
    if owners.len() != coverage.blocks.len() {
        return Err("transaction certificate leaves emitted work unpriced");
    }
    let mut removed = BTreeSet::new();
    for &(from, to) in &coverage.paid_backedges {
        let (Some(&from), Some(&to)) = (graph.index.get(&from), graph.index.get(&to)) else {
            return Err("transaction paid traversal edge escapes its graph");
        };
        if !graph.edge(from, to) || !graph.dominates(to, from) {
            return Err("transaction paid traversal edge is not an actual natural backedge");
        }
        removed.insert((from, to));
    }
    let mut headers = BTreeSet::new();
    let mut natural = Vec::<(BTreeSet<usize>, u64)>::new();
    for loop_ in loops {
        let Some(&header) = graph.index.get(&loop_.header) else {
            return Err("transaction bounded header escapes its graph");
        };
        if !headers.insert(header) || loop_.latches.is_empty() || !graph.reachable[header] {
            return Err("transaction bounded loop header is duplicate or unreachable");
        }
        let visits = loop_
            .maximum
            .checked_add(1)
            .ok_or("transaction loop visit bound overflows")?;
        let mut members = BTreeSet::from([header]);
        let mut pending = Vec::new();
        let mut latches = BTreeSet::new();
        for latch in &loop_.latches {
            let Some(&latch) = graph.index.get(latch) else {
                return Err("transaction bounded latch escapes its graph");
            };
            if !graph.edge(latch, header)
                || !graph.dominates(header, latch)
                || !removed.insert((latch, header))
            {
                return Err("transaction bounded latch is not a unique natural backedge");
            }
            latches.insert(latch);
            if members.insert(latch) {
                pending.push(latch);
            }
        }
        for &pred in &graph.predecessors[header] {
            if graph.dominates(header, pred) && !latches.contains(&pred) {
                return Err("transaction bounded header has an unlisted latch");
            }
        }
        while let Some(block) = pending.pop() {
            if graph.entries.contains(&block) && block != header {
                return Err("transaction bounded loop has another entry");
            }
            for &pred in &graph.predecessors[block] {
                // Dominance and loop membership are defined on the graph
                // reachable from the admitted entries. Detached emitted code
                // can have an edge into a live body but cannot execute it.
                if !graph.reachable[pred] {
                    continue;
                }
                if !graph.dominates(header, pred) {
                    *detail = Some(format!(
                        "transaction bounded loop is not single entry: header={}, body={}, predecessor={}, predecessor_reachable=true",
                        graph.blocks[header], graph.blocks[block], graph.blocks[pred]
                    ));
                    return Err("transaction bounded loop is not single entry");
                }
                if members.insert(pred) && pred != header {
                    pending.push(pred);
                }
            }
        }
        let owner = owners[&loop_.header];
        if members.iter().any(|&i| owners[&graph.blocks[i]] != owner) {
            return Err("transaction bounded loop crosses a source price or epoch");
        }
        natural.push((members, visits));
    }
    for (i, (a, _)) in natural.iter().enumerate() {
        for (b, _) in natural.iter().skip(i + 1) {
            if !a.is_disjoint(b) && !a.is_subset(b) && !b.is_subset(a) {
                return Err("transaction bounded loops are not properly nested");
            }
        }
    }
    if !graph.acyclic_without(&removed) {
        return Err("transaction graph has an unbounded or irreducible cycle");
    }
    let mut costs = vec![[0u64; 3]; parts.len()];
    let mut static_cost = vec![0u64; parts.len()];
    for (i, &block) in graph.blocks.iter().enumerate() {
        let (part, epoch) = owners[&block];
        let instructions = u64::try_from(function.layout.block_insts(block).count())
            .map_err(|_| "transaction instruction count overflows")?;
        static_cost[part] = static_cost[part]
            .checked_add(instructions)
            .ok_or("transaction static work overflows")?;
        if !graph.reachable[i] {
            continue;
        }
        let mut weight = 1u64;
        for (members, visits) in &natural {
            if members.contains(&i) {
                weight = weight
                    .checked_mul(*visits)
                    .ok_or("transaction nested visits overflow")?;
            }
        }
        let compute = instructions
            .checked_mul(weight)
            .ok_or("transaction weighted work overflows")?;
        costs[part][epoch] = costs[part][epoch]
            .checked_add(compute)
            .ok_or("transaction source work overflows")?;
    }
    let mut reports = Vec::new();
    for (i, part) in parts.iter().enumerate() {
        let combined = costs[i]
            .iter()
            .try_fold(0u64, |n, &cost| n.checked_add(cost))
            .ok_or("transaction combined work overflows")?;
        if static_cost[i] > part.static_limit
            || combined > part.compute_limit
            || part.comparison_work > part.comparison_limit
        {
            return Err("transaction combined attempts exceed an unchanged source price");
        }
        reports.push(PartReport {
            name: part.name.clone(),
            static_instructions: static_cost[i],
            speculative_compute: costs[i][0],
            baseline_compute: costs[i][1],
            auxiliary_compute: costs[i][2],
            combined_compute: combined,
            static_limit: part.static_limit,
            compute_limit: part.compute_limit,
            comparison_work: part.comparison_work,
            comparison_limit: part.comparison_limit,
        });
    }
    Ok(CertificateReport {
        parts: reports,
        blocks: graph.blocks.len(),
        loops: loops.len(),
        paid_backedges: coverage.paid_backedges.len(),
    })
}

#[cfg(test)]
fn certify(
    function: &Function,
    coverage: &Coverage,
    parts: &[Part],
    loops: &[LoopBound],
) -> Result<CertificateReport, &'static str> {
    certify_with_context(
        function,
        coverage,
        parts,
        loops,
        &SourceCalls::default(),
        &mut None,
    )
}

#[cfg(test)]
#[path = "transactional_numeric_phases_tests.rs"]
mod tests;
