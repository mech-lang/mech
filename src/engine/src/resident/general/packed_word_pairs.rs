//! Checked execution of a numeric comprehension over two packed inputs.

use super::{Control, Pattern, Step, V, WordComparison, primitive};
use crate::ProgramArtifact;
use crate::native_scalar::{NativeScalarKind as Kind, NativeScalarOp as Op};
use crate::resident::collection_reductions::{CountKeyKind, packed_word_vector};
use crate::resident::general::{ActivatedCollectionStep, ActivatedTurnStep};
use crate::resident::native_collection_semantics::NativeCollectionPrimitive;
use crate::resident::native_semantics::validated_scalar;
use mech_core::snapshot::Value;
use mech_core::{
    FunctionCatalog, SchemaBody, SchemaId, ValueData, selector::PORTABLE_SELECTOR_INDEX_MAX,
};

// This path uses a small stack frame. Larger bodies use the full evaluator.
const LOCAL_LIMIT: usize = 16;
const STEP_LIMIT: usize = 24;

#[derive(Clone, Copy, Debug)]
enum Operand {
    Local(usize),
    Constant(u64),
}

impl Operand {
    fn read(self, locals: &[u64; LOCAL_LIMIT]) -> u64 {
        match self {
            Self::Local(local) => locals[local],
            Self::Constant(value) => value,
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Instruction {
    Binary {
        op: Binary,
        left: Operand,
        right: Operand,
        output: usize,
    },
    Lookup {
        matrix: usize,
        index: Operand,
        output: usize,
    },
    Filter(Operand),
}

#[derive(Clone, Copy, Debug)]
enum Binary {
    Compare(WordComparison),
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
}

impl Binary {
    fn from_scalar(op: Op) -> Option<Self> {
        if let Some(comparison) = WordComparison::from_scalar(op, false) {
            return Some(Self::Compare(comparison));
        }
        Some(match op {
            Op::U64Add => Self::Add,
            Op::U64Sub => Self::Subtract,
            Op::U64Mul => Self::Multiply,
            Op::U64Div => Self::Divide,
            Op::U64Rem => Self::Remainder,
            _ => return None,
        })
    }

    fn evaluate(self, left: u64, right: u64) -> Option<u64> {
        match self {
            Self::Compare(comparison) => Some(u64::from(comparison.test(left, right))),
            Self::Add => left.checked_add(right),
            Self::Subtract => left.checked_sub(right),
            Self::Multiply => left.checked_mul(right),
            Self::Divide => left.checked_div(right),
            Self::Remainder => left.checked_rem(right),
        }
    }
}

#[derive(Debug)]
pub(crate) struct PackedWordPairs {
    inputs: [u16; 2],
    bindings: [usize; 2],
    lookups: Box<[u16]>,
    body: Box<[Instruction]>,
    result: Operand,
}

fn kind(artifact: &ProgramArtifact, schema: SchemaId) -> Option<Kind> {
    let body = artifact.schemas().get(schema)?.body();
    if CountKeyKind::U64.matches(body) {
        Some(Kind::U64)
    } else if body == &SchemaBody::Bool {
        Some(Kind::Bool)
    } else {
        None
    }
}

fn operand(
    source: V,
    required: Kind,
    local_kinds: &[Option<Kind>; LOCAL_LIMIT],
    artifact: &ProgramArtifact,
) -> Option<Operand> {
    match source {
        V::Local(local) if *local_kinds.get(local as usize)? == Some(required) => {
            Some(Operand::Local(local as usize))
        }
        V::Constant(index) => match (required, artifact.constants().get(index)?.data()) {
            (Kind::U64, ValueData::U64(value)) => Some(Operand::Constant(*value)),
            (Kind::Bool, ValueData::Bool(value)) => Some(Operand::Constant(u64::from(*value))),
            _ => None,
        },
        _ => None,
    }
}

impl PackedWordPairs {
    pub(super) fn select(
        control: &Control,
        catalog: &FunctionCatalog,
        artifact: &ProgramArtifact,
        instructions: &[ActivatedCollectionStep],
        steps: &[ActivatedTurnStep],
    ) -> Option<Self> {
        let [
            Step::Generator {
                source: V::Input(first),
                pattern:
                    Pattern::Bind {
                        local: outer,
                        schema: left,
                    },
            },
            Step::Generator {
                source: V::Input(second),
                pattern:
                    Pattern::Bind {
                        local: inner,
                        schema: right,
                    },
            },
            body @ ..,
        ] = control.steps.as_ref()
        else {
            return None;
        };
        if kind(artifact, *left)? != Kind::U64
            || kind(artifact, *right)? != Kind::U64
            || outer == inner
            || body.len() > STEP_LIMIT
        {
            return None;
        }

        let bindings = [*outer as usize, *inner as usize];
        let mut locals = [None; LOCAL_LIMIT];
        for binding in bindings {
            *locals.get_mut(binding)? = Some(Kind::U64);
        }
        let mut lowered = Vec::with_capacity(body.len());
        let mut lookups = Vec::new();
        let activated_body = instructions.get(2..)?;
        if activated_body.len() != body.len() {
            return None;
        }

        for (step, activated) in body.iter().zip(activated_body) {
            match (step, activated) {
                (Step::Filter(read), ActivatedCollectionStep::Filter(_)) => {
                    lowered.push(Instruction::Filter(operand(
                        *read,
                        Kind::Bool,
                        &locals,
                        artifact,
                    )?));
                }
                (Step::Operation(op), ActivatedCollectionStep::Operation { node, .. }) => {
                    let &[left, right] = op.inputs.as_ref() else {
                        return None;
                    };
                    let output = op.local as usize;
                    if locals.get(output)?.is_some() {
                        return None;
                    }
                    let result = kind(artifact, op.schema)?;
                    let ActivatedTurnStep::Kernel(kernel) = steps.get(node.get() as usize)? else {
                        return None;
                    };
                    let instruction = if let Some(semantics) = validated_scalar(&kernel.kernel) {
                        let &[left_kind, right_kind] = semantics.inputs() else {
                            return None;
                        };
                        if semantics.output() != result {
                            return None;
                        }
                        Instruction::Binary {
                            op: Binary::from_scalar(semantics.op())?,
                            left: operand(left, left_kind, &locals, artifact)?,
                            right: operand(right, right_kind, &locals, artifact)?,
                            output,
                        }
                    } else {
                        let V::Input(input) = left else {
                            return None;
                        };
                        if result != Kind::U64
                            || primitive(&op.body, catalog)?
                                != NativeCollectionPrimitive::StringScalarAccess
                        {
                            return None;
                        }
                        let matrix = lookups
                            .iter()
                            .position(|current| *current == input)
                            .unwrap_or_else(|| {
                                lookups.push(input);
                                lookups.len() - 1
                            });
                        Instruction::Lookup {
                            matrix,
                            index: operand(right, Kind::U64, &locals, artifact)?,
                            output,
                        }
                    };
                    locals[output] = Some(result);
                    lowered.push(instruction);
                }
                _ => return None,
            }
        }
        Some(Self {
            inputs: [*first, *second],
            bindings,
            lookups: lookups.into_boxed_slice(),
            body: lowered.into_boxed_slice(),
            result: operand(control.yield_value, Kind::U64, &locals, artifact)?,
        })
    }

    pub(in crate::resident::general) fn first_input(&self) -> u16 {
        self.inputs[0]
    }

    pub(in crate::resident::general) fn bind<'a>(
        &'a self,
        snapshot: impl Fn(u16) -> Option<&'a Value>,
    ) -> Option<BoundPairs<'a>> {
        let outer = packed_word_vector(snapshot(self.inputs[0])?)?;
        let inner = packed_word_vector(snapshot(self.inputs[1])?)?;
        let mut lookups = [&[] as &[u64]; STEP_LIMIT];
        for (slot, &input) in lookups.iter_mut().zip(self.lookups.iter()) {
            *slot = packed_word_vector(snapshot(input)?)?;
        }
        Some(BoundPairs {
            plan: self,
            outer,
            inner,
            lookups,
        })
    }
}

pub(in crate::resident::general) struct BoundPairs<'a> {
    plan: &'a PackedWordPairs,
    outer: &'a [u64],
    inner: &'a [u64],
    lookups: [&'a [u64]; STEP_LIMIT],
}

impl BoundPairs<'_> {
    // The first walk counts the output and verifies all checked evaluations.
    // The second fills exactly that admitted output in the same lexical order.
    pub(in crate::resident::general) fn work(&self) -> Option<u64> {
        let pairs = u64::try_from(self.outer.len().checked_mul(self.inner.len())?).ok()?;
        let body = u64::try_from(self.plan.body.len() + 1).ok()?;
        pairs
            .checked_mul(body)?
            .checked_add(u64::try_from(self.outer.len()).ok()?)?
            .checked_mul(8)?
            .checked_add(64)
    }

    pub(in crate::resident::general) fn visit(&self, mut emit: impl FnMut(u64)) -> Option<()> {
        let [outer, inner] = self.plan.bindings;
        let mut locals = [0_u64; LOCAL_LIMIT];
        for &first in self.outer {
            locals[outer] = first;
            'candidate: for &second in self.inner {
                locals[inner] = second;
                for &instruction in self.plan.body.iter() {
                    match instruction {
                        Instruction::Filter(predicate) => {
                            if predicate.read(&locals) == 0 {
                                continue 'candidate;
                            }
                        }
                        Instruction::Binary {
                            op,
                            left,
                            right,
                            output,
                        } => {
                            locals[output] =
                                op.evaluate(left.read(&locals), right.read(&locals))?;
                        }
                        Instruction::Lookup {
                            matrix,
                            index,
                            output,
                        } => {
                            let selector = index.read(&locals);
                            if selector > PORTABLE_SELECTOR_INDEX_MAX {
                                return None;
                            }
                            let ordinal = usize::try_from(selector.checked_sub(1)?).ok()?;
                            locals[output] = *self.lookups[matrix].get(ordinal)?;
                        }
                    }
                }
                emit(self.plan.result.read(&locals));
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_preserve_order_and_skip_guarded_errors() {
        let plan = PackedWordPairs {
            inputs: [0, 1],
            bindings: [0, 1],
            lookups: Box::new([2]),
            body: Box::new([
                Instruction::Binary {
                    op: Binary::Compare(WordComparison::Gt),
                    left: Operand::Local(1),
                    right: Operand::Local(0),
                    output: 2,
                },
                Instruction::Filter(Operand::Local(2)),
                Instruction::Lookup {
                    matrix: 0,
                    index: Operand::Local(0),
                    output: 3,
                },
                Instruction::Lookup {
                    matrix: 0,
                    index: Operand::Local(1),
                    output: 4,
                },
                Instruction::Binary {
                    op: Binary::Compare(WordComparison::Ne),
                    left: Operand::Local(4),
                    right: Operand::Local(3),
                    output: 5,
                },
                Instruction::Filter(Operand::Local(5)),
                Instruction::Binary {
                    op: Binary::Subtract,
                    left: Operand::Local(1),
                    right: Operand::Local(0),
                    output: 6,
                },
            ]),
            result: Operand::Local(6),
        };
        let mut lookups = [&[] as &[u64]; STEP_LIMIT];
        lookups[0] = &[1, 2, 1, 3];
        let mut pairs = BoundPairs {
            plan: &plan,
            outer: &[3, 1, 3],
            inner: &[0, 1, 2, 2, 4],
            lookups,
        };
        let mut words = Vec::new();
        assert_eq!(pairs.visit(|word| words.push(word)), Some(()));
        assert_eq!(words, [1, 1, 1, 3, 1]);
        pairs.inner = &[5];
        assert_eq!(pairs.visit(|_| panic!("out of bounds")), None);
        pairs.outer = &[];
        assert_eq!(pairs.visit(|_| panic!("empty input")), Some(()));
    }
}
