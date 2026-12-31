//! Check the selected short append against the source trace of its input rows.

use super::{invalid, production_marks, production_operands::Operand};
use crate::native_artifact::NativeCompileError;
use cranelift_codegen::ir::{
    Block, Function, InstructionData, Opcode, SourceLoc, Value, ValueDef,
    condcodes::{CondCode, IntCC},
};
use cranelift_module::FuncId;
use std::collections::BTreeSet;

const CALL: usize = 12;
const FALLBACK: usize = 13;

/// The optional payload is the entire initialized borrowed row on the
/// proved length edge. The packed write has the source trace's exact width.
#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct Route {
    pub prefix: usize,
    pub span: Option<usize>,
    pub length_port: usize,
    pub range: (u64, u64),
    pub packed: u8,
}

#[derive(Clone, Copy)]
pub(in crate::native_artifact::program::compact) struct Marks(usize);

impl Marks {
    pub fn new(route: usize) -> Self {
        Self(route)
    }

    pub fn load(self, lane: usize) -> SourceLoc {
        assert!(lane < CALL);
        production_marks::terminal(self.0, lane)
    }

    pub fn call(self) -> SourceLoc {
        production_marks::terminal(self.0, CALL)
    }
}

fn input(port: usize, field: usize) -> Operand {
    Operand::PacketWord(((port * 6 + field) * 8) as i32)
}

pub(in crate::native_artifact::program::compact) fn fallback_location() -> SourceLoc {
    production_marks::terminal(0, FALLBACK)
}

/// Constructed only after checking retained operands and the control edges
/// from the actual length and space guards to each append call.
pub(in crate::native_artifact::program::compact) struct SelectedTerminal {
    fallback: FuncId,
    routes: Vec<Route>,
}

impl SelectedTerminal {
    pub(super) fn fallback(&self) -> FuncId {
        self.fallback
    }

    pub(super) fn routes(&self) -> &[Route] {
        &self.routes
    }

    pub fn validate(
        f: &Function,
        helper: FuncId,
        fallback: FuncId,
        routes: Vec<Route>,
    ) -> Result<Self, NativeCompileError> {
        use Operand::{Constant, Parameter};
        let expected_fallback = [Parameter(0), Parameter(1), Parameter(2)];
        let (target, forwarded, _) = marked_call(f, fallback_location())
            .ok_or_else(|| invalid("terminal entry lacks its ordinary fallback call"))?;
        if target != fallback || !same_values(f, forwarded, &expected_fallback) {
            return Err(invalid("terminal fallback changes the checked packet"));
        }
        for (i, route) in routes.iter().enumerate() {
            let mark = Marks::new(i);
            let (target, actual, block) = marked_call(f, mark.call())
                .ok_or_else(|| invalid("terminal entry lacks its selected append call"))?;
            let (span, count) = route.span.map_or((Constant(0), Constant(0)), |port| {
                (input(port, 0), input(port, 1))
            });
            let prefix_len = input(route.prefix, 1);
            let prefix_cap = input(route.prefix, 2);
            let prefix = Operand::add(Parameter(1), Constant((route.prefix * 48) as i64));
            let packed = Constant(i64::from(route.packed));
            let [heap, output, row, _, width, source, length] = actual else {
                return Err(invalid("terminal append changed its argument count"));
            };
            let expected = [
                Parameter(0),
                Parameter(2),
                prefix,
                packed.clone(),
                span,
                count.clone(),
            ];
            let actual = [*heap, *output, *row, *width, *source, *length];
            if target != helper || !same_values(f, &actual, &expected) {
                eprintln!(
                    "compact-stage: terminal route {i} expected {expected:?}, retained {:?}",
                    actual.map(|value| Operand::selected(f, value)),
                );
                return Err(invalid(
                    "terminal append changes its source row, span or destination",
                ));
            }
            let (low, high) = route.range;
            if low > high
                || route
                    .span
                    .is_some_and(|port| port != route.length_port || high >= 16)
            {
                return Err(invalid(
                    "terminal append source length is outside the helper range",
                ));
            }
            if (low, high) != (0, u64::MAX) {
                let len = input(route.length_port, 1);
                let test = match (low, high) {
                    (low, high) if low == high => (len, IntCC::Equal, Constant(high as i64)),
                    (low, u64::MAX) => {
                        (len, IntCC::UnsignedGreaterThanOrEqual, Constant(low as i64))
                    }
                    _ => {
                        let shifted = Operand::add(len, Constant((low as i64).wrapping_neg()));
                        (
                            shifted,
                            IntCC::UnsignedLessThanOrEqual,
                            Constant((high - low) as i64),
                        )
                    }
                };
                if !guarded_by(f, block, &test) {
                    return Err(invalid(
                        "terminal append lacks the current source length guard",
                    ));
                }
            }
            let space = Operand::difference(prefix_cap, prefix_len);
            let needed = Operand::add(count, packed);
            if !guarded_by(f, block, &(needed, IntCC::UnsignedLessThanOrEqual, space)) {
                return Err(invalid(
                    "terminal append lacks the current destination capacity guard",
                ));
            }
        }
        Ok(Self { fallback, routes })
    }
}

fn marked_call(f: &Function, at: SourceLoc) -> Option<(FuncId, &[Value], Block)> {
    let mut found = None;
    for block in f.layout.blocks() {
        for inst in f
            .layout
            .block_insts(block)
            .filter(|&inst| f.srcloc(inst) == at)
        {
            let InstructionData::Call { func_ref, .. } = f.dfg.insts[inst] else {
                return None;
            };
            let function = super::super::inlining::module_callee(f, func_ref)?;
            if found
                .replace((function, f.dfg.inst_args(inst), block))
                .is_some()
            {
                return None;
            }
        }
    }
    found
}

fn same_values(f: &Function, actual: &[Value], expected: &[Operand]) -> bool {
    actual.len() == expected.len()
        && actual
            .iter()
            .zip(expected)
            .all(|(&actual, expected)| Operand::selected(f, actual).as_ref() == Some(expected))
}

type Comparison = (Operand, IntCC, Operand);

fn implies(f: &Function, condition: Value, expected: &Comparison, budget: u8) -> bool {
    let Some(budget) = budget.checked_sub(1) else {
        return false;
    };
    let ValueDef::Result(inst, _) = f.dfg.value_def(f.dfg.resolve_aliases(condition)) else {
        return false;
    };
    let (left, relation, right) = match f.dfg.insts[inst] {
        InstructionData::IntCompare {
            cond,
            args: [left, right],
            ..
        } => (
            Operand::selected(f, left),
            cond,
            Operand::selected(f, right),
        ),
        InstructionData::IntCompareImm { cond, arg, imm, .. } => (
            Operand::selected(f, arg),
            cond,
            Some(Operand::Constant(imm.bits())),
        ),
        InstructionData::Binary {
            opcode: Opcode::Band,
            args: [left, right],
        } => return implies(f, left, expected, budget) || implies(f, right, expected, budget),
        _ => return false,
    };
    let same = |left: &Option<Operand>, relation, right: &Option<Operand>| {
        if left.as_ref() != Some(&expected.0) {
            return false;
        }
        if relation == expected.1 && right.as_ref() == Some(&expected.2) {
            return true;
        }
        matches!((relation, expected.1, right, &expected.2),
            (IntCC::UnsignedLessThan, IntCC::UnsignedLessThanOrEqual,
             Some(Operand::Constant(actual)), Operand::Constant(limit))
            if (*limit as u64).checked_add(1) == Some(*actual as u64))
    };
    same(&left, relation, &right) || same(&right, relation.swap_args(), &left)
}

fn guarded_by(f: &Function, dest: Block, expected: &Comparison) -> bool {
    f.layout.blocks().any(|block| {
        let Some(last) = f.layout.last_inst(block) else {
            return false;
        };
        let InstructionData::Brif { arg, blocks, .. } = &f.dfg.insts[last] else {
            return false;
        };
        let pass = blocks[0].block(&f.dfg.value_lists);
        let fail = blocks[1].block(&f.dfg.value_lists);
        if pass == fail {
            return false;
        }
        let required = if implies(f, *arg, expected, 8) {
            pass
        } else {
            let inverse = (
                expected.0.clone(),
                expected.1.complement(),
                expected.2.clone(),
            );
            // The false edge of a conjunction does not establish a given
            // false conjunct. Here only a single inverted comparison is valid.
            if !implies(f, *arg, &inverse, 1) {
                return false;
            }
            fail
        };
        // Every path to the selected call must take the edge proving this comparison.
        let mut pending: Vec<_> = f.layout.entry_block().into_iter().collect();
        let mut visited = BTreeSet::new();
        while let Some(at) = pending.pop() {
            if at == dest {
                return false;
            }
            if visited.insert(at) {
                pending.extend(
                    f.block_successors(at)
                        .filter(|&next| (at, next) != (block, required)),
                );
            }
        }
        true
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use cranelift_codegen::ir::{AbiParam, InstBuilder, types};
    use cranelift_frontend::{FunctionBuilder, FunctionBuilderContext};

    #[test]
    fn terminal_guard_requires_the_current_extent_and_every_call_path() {
        for (wrong_length, unguarded_path) in [(false, false), (true, false), (false, true)] {
            let mut function = Function::new();
            function.signature.params = vec![AbiParam::new(types::I64); 3];
            let mut frontend = FunctionBuilderContext::new();
            let mut b = FunctionBuilder::new(&mut function, &mut frontend);
            let entry = b.create_block();
            let guard = b.create_block();
            let pass = b.create_block();
            let fail = b.create_block();
            b.append_block_params_for_function_params(entry);
            b.switch_to_block(entry);
            let word = b.block_params(entry).to_vec();
            if unguarded_path {
                b.ins().brif(word[2], pass, &[], guard, &[]);
            } else {
                b.ins().jump(guard, &[]);
            }
            b.switch_to_block(guard);
            let len = word[usize::from(wrong_length)];
            let room = b.ins().icmp_imm(IntCC::UnsignedLessThanOrEqual, len, 7);
            b.ins().brif(room, pass, &[], fail, &[]);
            b.switch_to_block(pass);
            b.ins().return_(&[]);
            b.switch_to_block(fail);
            b.ins().return_(&[]);
            b.seal_all_blocks();
            b.finalize();
            assert_eq!(
                guarded_by(
                    &function,
                    pass,
                    &(
                        Operand::Parameter(0),
                        IntCC::UnsignedLessThanOrEqual,
                        Operand::Constant(7),
                    )
                ),
                !wrong_length && !unguarded_path
            );
        }
    }
}
