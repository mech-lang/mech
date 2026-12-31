//! Fuse a mapped pair of contractions across a sequence of row-local maps
//! and folds. Only one block of the intermediate is live per worker.
use super::*;
use crate::batched::{jit::rows::RowProgram, product::emit_product};
use mech_compute::{
    BinaryOperation as B, ComparisonOperation as C, ElementwiseOperation as E,
    ScalarComputation as S, ScalarInstruction, ScalarOperand::Register as R, UnaryOperation as U,
};

use rows::{Fold, Operation};

// A step consumes exactly the current row, so its result can replace
// that row in place. A broadcast must finish its fold before any writes.
pub(super) enum Step {
    Map(String),
    Broadcast(Fold, B, bool),
    Check,
}

pub(super) struct Products {
    pub packed: bool,
    pub bounded: bool,
    pub steps: Vec<Step>,
    pub left: usize,
    pub right: usize,
    pub last: usize,
    pub count: usize,
    pub rows: usize,
    pub inner: usize,
    pub depth: usize,
    pub columns: usize,
    pub shared: usize,
    pub private: usize,
}

fn map(objects: &mut BTreeMap<String, Vec<u8>>, name: &str, ops: &[U]) -> Result<()> {
    let instructions = ops
        .iter()
        .enumerate()
        .map(|(i, &op)| ScalarInstruction {
            output: i + 2,
            computation: S::Elementwise {
                operation: E::Unary(op),
                inputs: vec![R(if i == 0 { 0 } else { i + 1 })],
            },
        })
        .collect::<Vec<_>>();
    let plan = RowProgram {
        instructions: &instructions,
        register_count: 2 + instructions.len(),
        item_register: 0,
        other_register: 1,
        output: R(instructions.len() + 1),
        fold: false,
        keep_if_true: false,
    };
    objects.insert(name.into(), plan.emit(name).map_err(|e| format!("{e:?}"))?);
    Ok(())
}

// Each step must either discharge its finite-result obligation from the
// preceding row facts or test it before an operation can mask a failure.
// A selected extremum is an actual element. Subtracting it produces a zero
// and orders the entire row with respect to that zero.
#[derive(Clone, Copy, PartialEq)]
enum Range {
    Finite,
    NonPositiveWithZero,
    NonNegativeWithZero,
    UnitIntervalWithOne,
}

fn steps(ops: &[Operation], objects: &mut BTreeMap<String, Vec<u8>>) -> Result<Vec<Step>> {
    use Range::*;
    let mut steps = vec![Step::Check];
    let mut next_map = 0;
    let mut range = Finite;
    for &op in ops {
        let fact = match op {
            Operation::Map(u) => {
                let symbol = if next_map == 0 {
                    "mech_transform".to_owned()
                } else {
                    format!("mech_transform_{next_map}")
                };
                map(objects, &symbol, &[u])?;
                steps.push(Step::Map(symbol));
                next_map += 1;
                match (u, range) {
                    (U::Exp, NonPositiveWithZero) => Some(UnitIntervalWithOne),
                    (U::Sqrt, UnitIntervalWithOne) => Some(UnitIntervalWithOne),
                    (U::Sqrt, NonNegativeWithZero) => Some(NonNegativeWithZero),
                    (U::Sin | U::Cos, _) => Some(Finite),
                    _ => None,
                }
            }
            Operation::Broadcast(fold, op) => {
                // For add/sub/mul a nonfinite left operand always produces
                // a nonfinite result. Delay a pending check until that result
                // when the reduction only selects an operand.
                if matches!(fold, Fold::Select(_))
                    && matches!(op, B::Add | B::Subtract | B::Multiply)
                    && matches!(steps.last(), Some(Step::Check))
                {
                    steps.pop();
                }
                // At most 2^20 nonnegative terms bounded by one, one
                // of them exactly one. The ordered FP32 sum is finite
                // and at least one, so division cannot overflow.
                let bounded = range == UnitIntervalWithOne;
                steps.push(Step::Broadcast(
                    fold,
                    op,
                    matches!(fold, Fold::Sum) && !bounded,
                ));
                match (fold, op) {
                    (Fold::Select(cmp), B::Subtract) => {
                        steps.push(Step::Check);
                        Some(if matches!(cmp, C::Greater | C::GreaterEqual) {
                            NonPositiveWithZero
                        } else {
                            NonNegativeWithZero
                        })
                    }
                    (Fold::Sum, B::Divide) if bounded => Some(Finite),
                    _ => None,
                }
            }
        };
        range = fact.unwrap_or_else(|| {
            steps.push(Step::Check);
            Finite
        });
    }
    Ok(steps)
}

pub(super) fn plan(
    g: &Graph,
    root: Id,
    l: &mut Layout,
    objects: &mut BTreeMap<String, Vec<u8>>,
) -> Result<Products> {
    let graph = rows::lift(g, root, &l.inputs)?;
    let chain = rows::chain(&graph.nodes, graph.result).ok_or("unproved row product chain")?;
    let [a, b, c] = chain.inputs;
    let [left, right, last] = chain
        .inputs
        .map(|i| l.inputs[graph.nodes[i].args[0]].offset);
    let [rows, inner] = graph.nodes[a].shape;
    let [depth, columns] = graph.nodes[c].shape;
    let count = l.inputs[graph.count].offset;
    let steps = steps(&chain.ops, objects)?;
    for k in [inner, depth] {
        let name = format!("mech_product_{TILE}_{k}_{TILE}");
        if let std::collections::btree_map::Entry::Vacant(entry) = objects.entry(name) {
            entry.insert(emit_product(TILE, k, TILE)?);
        }
    }
    // Only full tiles may take part in row reductions in packed form.
    let [n, k] = graph.nodes[b].shape;
    let packed = grid::product([rows, inner], [k, n], [TILE, 1, TILE]).is_ok();
    l.schedule = "row-products";
    l.output_shape = [rows, columns];
    l.element = "f32";
    l.output_bytes = rows * columns * 4;
    let shared = (rows.next_multiple_of(TILE) * inner
        + depth.next_multiple_of(TILE) * inner
        + columns.next_multiple_of(TILE) * depth)
        * 4;
    let buffers = if packed { 1 } else { 2 };
    let private = (buffers * TILE * depth + TILE * TILE) * 4;
    l.scratch_bytes = shared + l.workers * private;
    Ok(Products {
        packed,
        bounded: bounds::finite(inner, depth, &chain.ops),
        steps,
        left,
        right,
        last,
        count,
        rows,
        inner,
        depth,
        columns,
        shared,
        private,
    })
}
