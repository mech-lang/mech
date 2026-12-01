//! The ordinary first-write hook runs before the paid private entry. Scalar
//! bounds failures may only call the original settlement/library pair and exit.
//! These hooks keep their original runtime metering; every surrounding native
//! instruction is still charged by the two-epoch physical-work certificate.
use super::*;
use crate::native_artifact::program::{
    prepare::numeric_phase::post_write::PostWrite, protocol::GlobalHelper,
};
use cranelift_codegen::{
    flowgraph::ControlFlowGraph,
    ir::{Function, Inst, InstructionData, Opcode, ValueDef},
};

#[derive(Default)]
pub(crate) struct SourceCalls {
    issued: BTreeMap<Inst, Block>,
    errors: BTreeSet<Block>,
}
impl SourceCalls {
    pub(crate) fn contains(&self, inst: Inst, block: Block) -> bool {
        self.issued.get(&inst) == Some(&block)
    }
    pub(crate) fn blocks(&self) -> impl Iterator<Item = Block> + '_ {
        self.issued.values().copied()
    }
    pub(super) fn exits_to_error(&self, from: Block) -> bool {
        self.errors.contains(&from)
    }
    pub(super) fn derive(
        func: &Function,
        cfg: &ControlFlowGraph,
        proof: &Proof,
        prefix: PostWrite,
        code: CodePlan<'_>,
        groups: &BTreeMap<(bool, usize), BTreeSet<Block>>,
        failures: &BTreeMap<usize, Block>,
        sealed: [Value; 7],
        first_write_debits: [Value; 2],
        region_words: usize,
        error: Block,
    ) -> Result<Self, String> {
        let [_, locals, hook, context, result, arguments, _] = sealed;
        let same = |a, b| func.dfg.resolve_aliases(a) == func.dfg.resolve_aliases(b);
        let paid_local = |v: Value, word: usize| {
            let v = func.dfg.resolve_aliases(v);
            let Some(inst) = func.dfg.value_def(v).inst() else {
                return false;
            };
            let InstructionData::Load {
                opcode: Opcode::Load,
                arg,
                offset: at,
                ..
            } = func.dfg.insts[inst]
            else {
                return false;
            };
            func.dfg.value_type(v) == types::I64
                && same(arg, locals)
                && offset(word).ok() == Some(i32::from(at))
        };
        let literal = |v| {
            let ValueDef::Result(inst, 0) = func.dfg.value_def(func.dfg.resolve_aliases(v)) else {
                return None;
            };
            match func.dfg.insts[inst] {
                InstructionData::UnaryImm {
                    opcode: Opcode::Iconst,
                    imm,
                    ..
                } => Some(imm.bits() as u64),
                _ => None,
            }
        };
        let mut out = Self::default();
        let mut preparations = 0;
        for (site, action) in &proof.actions {
            if !matches!(action, Operation::Read { .. } | Operation::Write { .. }) {
                continue;
            }
            let group = groups
                .get(&(false, *site))
                .ok_or("canonical scalar source blocks are absent")?;
            let Action::LibraryCall { operands, .. } = code.blocks()[*site].action() else {
                return Err("canonical scalar source has no checked library call".into());
            };
            let mut failed = BTreeSet::new();
            let mut pending = failures.get(site).copied().into_iter().collect::<Vec<_>>();
            while let Some(block) = pending.pop() {
                if block == error || !failed.insert(block) {
                    continue;
                }
                if !group.contains(&block) {
                    return Err("canonical bounds failure may rejoin live code".into());
                }
                let successors = cfg.succ_iter(block).collect::<Vec<_>>();
                if successors.is_empty() {
                    return Err("canonical bounds failure has an unknown exit".into());
                }
                pending.extend(successors);
            }
            let mut ends = 0;
            let mut libraries = 0;
            for &block in group {
                if cfg.succ_iter(block).any(|next| next == error) {
                    out.errors.insert(block);
                }
                for inst in func.layout.block_insts(block) {
                    let opcode = func.dfg.insts[inst].opcode();
                    if !opcode.is_call() {
                        continue;
                    }
                    let args = func.dfg.inst_args(inst);
                    if opcode != Opcode::CallIndirect
                        || args.len() != 8
                        || !same(args[0], hook)
                        || !same(args[1], context)
                        || literal(args[2]) != Some(*site as u64)
                        || !same(args[7], result)
                    {
                        return Err(
                            "canonical scalar helper has a different source or authority".into(),
                        );
                    }
                    let role = literal(args[3]);
                    if failed.contains(&block)
                        && role == Some(GlobalHelper::ClosedTailEnd.raw())
                        && literal(args[6]) == Some(2)
                        && paid_local(args[4], region_words + 1)
                        && paid_local(args[5], region_words + 2)
                    {
                        ends += 1;
                    } else if failed.contains(&block)
                        && role == Some(GlobalHelper::Library.raw())
                        && same(args[4], arguments)
                        && literal(args[5]) == Some(operands.len() as u64)
                        && literal(args[6]) == Some(0)
                    {
                        libraries += 1;
                    } else if !failed.contains(&block)
                        && *site == prefix.write_site
                        && matches!(action,Operation::Write{array,..} if *array==prefix.array)
                        && role == Some(GlobalHelper::NumericWritePrepare.raw())
                        && literal(args[6]) == Some(0)
                        && same(args[4], first_write_debits[0])
                        && same(args[5], first_write_debits[1])
                    {
                        preparations += 1;
                    } else {
                        return Err(format!(
                            "canonical scalar hook at site {site}, {block}, role {role:?}, rejecting path {}: mode {:?}, settlement operands {:?}, preparation operands {:?}",
                            failed.contains(&block),
                            literal(args[6]),
                            [
                                paid_local(args[4], region_words + 1),
                                paid_local(args[5], region_words + 2)
                            ],
                            [
                                same(args[4], first_write_debits[0]),
                                same(args[5], first_write_debits[1])
                            ],
                        ));
                    }
                    out.issued.insert(inst, block);
                }
            }
            let count = usize::from(!failed.is_empty());
            if (ends, libraries) != (count, count) {
                return Err("scalar bounds handoff differs from its source".into());
            }
        }
        if preparations != 1 {
            return Err("post-write source does not have one canonical preparation".into());
        }
        Ok(out)
    }
}
