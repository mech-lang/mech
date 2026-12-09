//! Recheck the carried rank and its qualifying branch in selected SSA.
use super::{invalid, selected_loop};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::{
    Block, BlockCall, Function, InstructionData as D, Opcode as Op, Value, ValueDef,
    condcodes::{CondCode, IntCC},
    types,
};
use std::collections::{BTreeMap, BTreeSet};

pub(in crate::native_artifact::program::compact) enum Seed {
    Word(Value),
    Literal(u64),
}

pub(in crate::native_artifact::program::compact) struct CountdownValues {
    pub iteration: u32,
    pub rank: Value,
    pub seed: Seed,
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
enum Fact {
    Truth(Value),
    PositiveRank,
}
type Conditions = BTreeMap<Fact, bool>;

struct Edge {
    from: Block,
    call: BlockCall,
    conditions: Conditions,
}

struct Proof<'a> {
    f: &'a Function,
    rank: Value,
    repeating_children: BTreeSet<Block>,
    incoming: BTreeMap<Block, Vec<Edge>>,
    conditions: BTreeMap<Block, Conditions>,
}

impl CountdownValues {
    pub fn verify(self, f: &Function) -> Result<(), NativeCompileError> {
        let bad = |reason| Err(invalid(reason));
        let Some(entry) = f.layout.entry_block() else {
            return bad("selected countdown has no entry");
        };
        let selected_loop::Selected { order, cycles, .. } = selected_loop::selected(f, entry)?;
        let Some(root) = cycles
            .iter()
            .find(|c| c.id == self.iteration && c.parent.is_none())
        else {
            return bad("selected countdown has no certified root control region");
        };
        let rank = f.dfg.resolve_aliases(self.rank);
        let seed = match self.seed {
            Seed::Word(value) => Seed::Word(f.dfg.resolve_aliases(value)),
            literal => literal,
        };
        let ValueDef::Param(header, lane) = f.dfg.value_def(rank) else {
            return bad("selected countdown lost the carried rank parameter");
        };
        if header != root.header || f.dfg.value_type(rank) != types::I64 {
            return bad("selected countdown rank is not a word on the certified header");
        }

        let graph: BTreeMap<_, Vec<_>> = order
            .iter()
            .map(|&block| (block, f.block_successors(block).collect()))
            .collect();
        let pairs = cycles
            .iter()
            .map(|cycle| (cycle.id, (cycle.header, cycle.latch)))
            .collect();
        let regions = super::loop_regions::verify(entry, &graph, &pairs).map_err(invalid)?;
        let repeating_children = regions
            .blocks
            .into_iter()
            .filter(|(id, _)| {
                std::iter::successors(regions.parents[id], |id| regions.parents[id])
                    .any(|parent| parent == root.id)
            })
            .flat_map(|(_, region)| region)
            .collect();

        let mut proof = Proof {
            f,
            rank,
            repeating_children,
            incoming: BTreeMap::new(),
            conditions: BTreeMap::from([(entry, Conditions::new())]),
        };
        let mut carried = None;
        let mut seeded = false;
        for &block in order.iter().rev() {
            let end = f
                .layout
                .last_inst(block)
                .expect("selected control block terminator");
            let data = &f.dfg.insts[end];
            for (ordinal, &call) in data
                .branch_destination(&f.dfg.jump_tables, &f.dfg.exception_tables)
                .iter()
                .enumerate()
            {
                let target = call.block(&f.dfg.value_lists);
                if target == header {
                    let Some(arg) = proof.argument(call, lane) else {
                        return bad("selected countdown edge lost its carried rank argument");
                    };
                    if block == root.latch {
                        if carried.replace(arg).is_some() {
                            return bad("selected countdown has more than one carried edge");
                        }
                    } else if match seed {
                        Seed::Word(seed) => {
                            arg == seed
                                || proof
                                    .constant(arg)
                                    .is_some_and(|n| proof.constant(seed) == Some(n))
                        }
                        Seed::Literal(seed) => proof.constant(arg) == Some(seed as i64),
                    } {
                        seeded = true;
                    } else {
                        return bad("selected countdown starts with a different seed");
                    }
                }
                if cycles.iter().any(|cycle| cycle.edge(block, target)) {
                    continue;
                }
                let conditions = match *data {
                    D::Brif { arg, .. } => proof.branch(arg, ordinal == 0),
                    _ => Conditions::new(),
                };
                if let Some(mut known) = proof.conditions.get(&block).cloned()
                    && add_facts(&mut known, &conditions)
                {
                    proof
                        .conditions
                        .entry(target)
                        .and_modify(|old| old.retain(|k, v| known.get(k) == Some(v)))
                        .or_insert(known);
                }
                proof.incoming.entry(target).or_default().push(Edge {
                    from: block,
                    call,
                    conditions,
                });
            }
        }
        if !seeded || !carried.is_some_and(|value| proof.decreases(value, root.latch)) {
            return bad("selected countdown latch does not carry a checked decrement");
        }
        Ok(())
    }
}

impl Proof<'_> {
    fn argument(&self, call: BlockCall, lane: usize) -> Option<Value> {
        call.args(&self.f.dfg.value_lists)
            .nth(lane)?
            .as_value()
            .map(|value| self.f.dfg.resolve_aliases(value))
    }

    fn constant(&self, value: Value) -> Option<i64> {
        let data = &self.f.dfg;
        let inst = data.value_def(data.resolve_aliases(value)).inst()?;
        match data.insts[inst] {
            D::UnaryImm {
                opcode: Op::Iconst,
                imm,
            } => Some(imm.bits()),
            _ => None,
        }
    }

    fn defining_block(&self, value: Value) -> Option<Block> {
        match self.f.dfg.value_def(value) {
            ValueDef::Param(block, _) => Some(block),
            ValueDef::Result(inst, _) => self.f.layout.inst_block(inst),
            _ => None,
        }
    }

    fn boolean(&self, mut value: Value) -> bool {
        let data = &self.f.dfg;
        loop {
            let Some(inst) = data.value_def(data.resolve_aliases(value)).inst() else {
                return false;
            };
            match data.insts[inst] {
                D::IntCompare { .. } | D::IntCompareImm { .. } => return true,
                D::Unary {
                    opcode: Op::Uextend,
                    arg,
                } => value = arg,
                _ => return false,
            }
        }
    }

    fn branch(&self, value: Value, truth: bool) -> Conditions {
        let data = &self.f.dfg;
        let mut result = Conditions::new();
        let mut pending = vec![(value, truth)];
        let mut seen = BTreeSet::new();
        while let Some((value, truth)) = pending.pop() {
            let value = data.resolve_aliases(value);
            if !seen.insert(value) {
                continue;
            }
            if self
                .defining_block(value)
                .is_some_and(|block| !self.repeating_children.contains(&block))
            {
                result.insert(Fact::Truth(value), truth);
            }
            let Some(inst) = data.value_def(value).inst() else {
                continue;
            };
            let comparison = match data.insts[inst] {
                D::IntCompareImm { cond, arg, imm, .. } => Some((cond, arg, imm.bits())),
                D::IntCompare {
                    cond, args: [a, b], ..
                } => self
                    .constant(b)
                    .map(|n| (cond, a, n))
                    .or_else(|| self.constant(a).map(|n| (cond.swap_args(), b, n))),
                D::Unary {
                    opcode: Op::Uextend,
                    arg,
                } => {
                    pending.push((arg, truth));
                    None
                }
                D::BinaryImm64 {
                    opcode: Op::BxorImm,
                    arg,
                    imm,
                } if imm.bits() == 1 && (!truth || self.boolean(arg)) => {
                    pending.push((arg, !truth));
                    None
                }
                D::BinaryImm64 {
                    opcode: Op::BandImm,
                    arg,
                    ..
                } if truth => {
                    pending.push((arg, true));
                    None
                }
                D::Unary {
                    opcode: Op::Ireduce,
                    arg,
                } if truth => {
                    pending.push((arg, true));
                    None
                }
                D::Binary {
                    opcode: Op::Band,
                    args: [a, b],
                } if truth => {
                    pending.extend([(a, true), (b, true)]);
                    None
                }
                _ => None,
            };
            if let Some((cond, arg, n)) = comparison {
                let cond = if truth { cond } else { cond.complement() };
                if n == 0 && matches!(cond, IntCC::Equal | IntCC::NotEqual) {
                    pending.push((arg, cond == IntCC::NotEqual));
                }
                if n == 1 {
                    if cond == IntCC::Equal {
                        pending.push((arg, true));
                    } else if cond == IntCC::NotEqual && self.boolean(arg) {
                        pending.push((arg, false));
                    }
                }
                if data.resolve_aliases(arg) == self.rank {
                    match (cond, n) {
                        (IntCC::NotEqual | IntCC::UnsignedGreaterThan, 0)
                        | (IntCC::UnsignedGreaterThanOrEqual, 1) => {
                            result.insert(Fact::PositiveRank, true);
                        }
                        (IntCC::Equal, 0) | (IntCC::UnsignedLessThan, 1) => {
                            result.insert(Fact::PositiveRank, false);
                        }
                        _ => {}
                    }
                }
            }
        }
        result
    }

    fn decreases(&self, value: Value, latch: Block) -> bool {
        let Some(conditions) = self.conditions.get(&latch) else {
            return false;
        };
        let data = &self.f.dfg;
        let mut pending = vec![(value, conditions.clone())];
        let mut seen = BTreeSet::new();
        let mut witnessed = false;
        while let Some((value, mut facts)) = pending.pop() {
            let value = data.resolve_aliases(value);
            if value == self.rank || !seen.insert((value, facts.clone())) {
                if value == self.rank {
                    return false;
                }
                continue;
            }
            match data.value_def(value) {
                ValueDef::Param(block, lane) => {
                    if self.repeating_children.contains(&block) {
                        return false;
                    }
                    let Some(edges) = self.incoming.get(&block) else {
                        return false;
                    };
                    for edge in edges {
                        let Some(known) = self.conditions.get(&edge.from) else {
                            continue;
                        };
                        let mut path = facts.clone();
                        if add_facts(&mut path, known) && add_facts(&mut path, &edge.conditions) {
                            let Some(arg) = self.argument(edge.call, lane) else {
                                return false;
                            };
                            pending.push((arg, path));
                        }
                    }
                }
                ValueDef::Result(inst, _) => {
                    let same_rank = |arg| data.resolve_aliases(arg) == self.rank;
                    match data.insts[inst] {
                        D::Ternary {
                            opcode: Op::Select,
                            args: [condition, yes, no],
                        } => {
                            for (value, truth) in [(yes, true), (no, false)] {
                                let mut path = facts.clone();
                                if add_facts(&mut path, &self.branch(condition, truth)) {
                                    pending.push((value, path));
                                }
                            }
                            continue;
                        }
                        D::Binary {
                            opcode: Op::Isub,
                            args: [a, b],
                        } if same_rank(a) && self.constant(b) == Some(1) => {}
                        D::Binary {
                            opcode: Op::Iadd,
                            args: [a, b],
                        } if (same_rank(a) && self.constant(b) == Some(-1))
                            || (same_rank(b) && self.constant(a) == Some(-1)) => {}
                        D::BinaryImm64 {
                            opcode: Op::IaddImm,
                            arg,
                            imm,
                        } if same_rank(arg) && imm.bits() == -1 => {}
                        _ => return false,
                    }
                    let Some(block) = self.f.layout.inst_block(inst) else {
                        return false;
                    };
                    if self.repeating_children.contains(&block) {
                        return false;
                    }
                    if let Some(known) = self.conditions.get(&block)
                        && add_facts(&mut facts, known)
                    {
                        if facts.get(&Fact::PositiveRank) != Some(&true) {
                            return false;
                        }
                        witnessed = true;
                    }
                }
                _ => return false,
            }
        }
        witnessed
    }
}

fn add_facts(target: &mut Conditions, more: &Conditions) -> bool {
    if more
        .iter()
        .any(|(fact, value)| target.get(fact).is_some_and(|old| old != value))
    {
        return false;
    }
    target.extend(more);
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, SourceLoc};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn countdown_refuses_selected_changes_even_with_intact_loop_markers() {
        use super::super::provenance::{HEADER, LATCH};
        for mutation in ["none", "unchanged", "unguarded", "extra cycle"] {
            let mut f = Function::new();
            f.signature.params.push(AbiParam::new(types::I64));
            let mut builder = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut f, &mut builder);
            let entry = b.create_block();
            let header = b.create_block();
            let body = b.create_block();
            let latch = b.create_block();
            let exit = b.create_block();
            let extra = b.create_block();
            b.append_block_param(header, types::I64);
            b.switch_to_block(entry);
            b.append_block_params_for_function_params(entry);
            let seed = b.block_params(entry)[0];
            b.ins().jump(header, &[seed.into()]);
            b.switch_to_block(header);
            let rank = b.block_params(header)[0];
            let head = b.ins().jump(body, &[]);
            b.func.set_srcloc(head, SourceLoc::new(HEADER));
            b.switch_to_block(body);
            let positive = b.ins().icmp_imm(IntCC::UnsignedGreaterThan, rank, 0);
            match mutation {
                "unguarded" => {
                    b.ins().jump(latch, &[]);
                }
                "extra cycle" => {
                    b.ins().brif(positive, latch, &[], extra, &[]);
                }
                _ => {
                    b.ins().brif(positive, latch, &[], exit, &[]);
                }
            }
            b.switch_to_block(latch);
            let update = if mutation == "unchanged" {
                rank
            } else {
                b.ins().iadd_imm(rank, -1)
            };
            let back = b.ins().jump(header, &[update.into()]);
            b.func.set_srcloc(back, SourceLoc::new(LATCH));
            if mutation == "extra cycle" {
                b.switch_to_block(extra);
                b.ins().jump(extra, &[]);
            } else if mutation != "unguarded" {
                b.switch_to_block(exit);
                b.ins().return_(&[]);
            }
            b.seal_all_blocks();
            b.finalize();
            assert_eq!(f.srcloc(head).bits(), HEADER);
            assert_eq!(f.srcloc(back).bits(), LATCH);
            let result = CountdownValues {
                iteration: 0,
                rank,
                seed: Seed::Word(seed),
            }
            .verify(&f);
            match mutation {
                "none" => result.unwrap(),
                "extra cycle" => assert!(matches!(
                    result,
                    Err(NativeCompileError::InvalidPlan {
                        reason: "additional CFG cycle outside certified backedges",
                        ..
                    })
                )),
                _ => assert!(matches!(
                    result,
                    Err(NativeCompileError::InvalidPlan {
                        reason: "selected countdown latch does not carry a checked decrement",
                        ..
                    })
                )),
            }
        }
    }
}
