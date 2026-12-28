//! Fuse a mapped pair of contractions across a sequence of row-local maps
//! and folds. Only one block of the intermediate is live per worker.
use super::*;
use crate::batched::{jit::rows::RowProgram, product::emit_product};
use mech_compute::{
    BinaryOperation as B, ElementwiseOperation as E, ScalarComputation as S, ScalarInstruction,
    ScalarOperand::Register as R, UnaryOperation as U,
};

use rows::{Fold, Operation};

// A step consumes exactly the current row, so its result can replace
// that row in place. A broadcast must finish its fold before any writes.
pub(super) enum Step {
    Map(String),
    Broadcast(Fold, B),
}

pub(super) struct Products {
    pub packed: bool,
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

// Collapse adjacent unary maps into one row entry without crossing a
// reduction. Both scalar and SIMD schedules consume this same sequence.
fn steps(ops: &[Operation], objects: &mut BTreeMap<String, Vec<u8>>) -> Result<Vec<Step>> {
    let mut steps = vec![];
    let mut ops = ops.iter().peekable();
    let mut next_map = 0;
    while let Some(&op) = ops.next() {
        match op {
            Operation::Map(u) => {
                let mut maps = vec![u];
                while let Some(&&Operation::Map(v)) = ops.peek() {
                    maps.push(v);
                    ops.next();
                }
                let symbol = if next_map == 0 {
                    "mech_transform".to_owned()
                } else {
                    format!("mech_transform_{next_map}")
                };
                map(objects, &symbol, &maps)?;
                steps.push(Step::Map(symbol));
                next_map += 1;
            }
            Operation::Broadcast(fold, op) => steps.push(Step::Broadcast(fold, op)),
        }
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
