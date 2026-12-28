//! Fuse a mapped pair of contractions across a sequence of row-local maps
//! and folds. Only one block of the intermediate is live per worker.
use super::*;
use crate::batched::{jit::rows::RowProgram, product::emit_product};
use mech_compute::{
    BinaryOperation as B, ComparisonOperation as C, ElementwiseOperation as E,
    ScalarComputation as S, ScalarInstruction, ScalarOperand::Register as R, UnaryOperation as U,
};

#[derive(Clone, Copy)]
pub(super) enum Fold {
    Select(C),
    Sum,
}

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

// Walk backwards to the producing contraction. No stage is mandatory.
// Collapse adjacent unary maps into one row entry, but never move a map
// across a fold or recompute a reduction from a different row value.
fn steps(
    g: &Graph,
    mut id: Id,
    objects: &mut BTreeMap<String, Vec<u8>>,
) -> Result<([Id; 2], Vec<Step>)> {
    let mut steps = Vec::new();
    let mut maps = Vec::new();
    let mut next_map = 0;
    loop {
        let Expr::Call(name, args) = g.get(id) else {
            return Err("expected row computation".into());
        };
        if let &[x] = args.as_slice() {
            maps.push(match name.as_str() {
                "math/exp" => U::Exp,
                "math/sqrt" => U::Sqrt,
                "math/sin" => U::Sin,
                "math/cos" => U::Cos,
                _ => return Err("unsupported row transform".into()),
            });
            id = x;
            continue;
        }
        if !maps.is_empty() {
            maps.reverse();
            let symbol = if next_map == 0 {
                "mech_transform".to_owned()
            } else {
                format!("mech_transform_{next_map}")
            };
            map(objects, &symbol, &maps)?;
            steps.push(Step::Map(symbol));
            next_map += 1;
            maps.clear();
        }
        let &[x, rhs] = args.as_slice() else {
            return Err("expected binary row operation".into());
        };
        let op = match name.as_str() {
            "matrix/matmul" => {
                steps.reverse();
                return Ok(([x, rhs], steps));
            }
            "math/sub" => B::Subtract,
            "math/add" => B::Add,
            "math/div" => B::Divide,
            "math/mul" => B::Multiply,
            _ => return Err("unsupported row arithmetic".into()),
        };
        let (source, fold) = if let Ok([v]) = g.args(rhs, "stats/sum/column") {
            (v, Fold::Sum)
        } else {
            let (v, cmp) = selection(g, rhs)?;
            (v, Fold::Select(cmp))
        };
        require(source == x, "wrong reduction source")?;
        steps.push(Step::Broadcast(fold, op));
        id = x;
    }
}

// A widening cast, followed solely by selection of an existing element,
// can be erased together with the inverse cast. Preserve operand order,
// including ties. Prove the entire lexical fold (seed, guard and back edge).
pub(super) fn selection(g: &Graph, id: Id) -> Result<(Id, C)> {
    let [packed] = g.args(id, "convert/kind")?;
    let [fold] = g.args(packed, "matrix/horzcat")?;
    let (init, [visit, stop]) = g.cases(fold)? else {
        return Err("expected a selection fold".into());
    };
    require(
        visit.pattern == Pattern::Tuple
            && stop.pattern == Pattern::Tuple
            && stop.guard.is_none()
            && stop.vars.len() == 2
            && stop.result == stop.vars[0],
        "unexpected fold exit",
    )?;
    let [seed, start] = g.args(init, "core/composite-pack")?;
    let [wide, first] = g.args(seed, "access/scalar")?;
    g.integer(first, 1)?;
    g.integer(start, 1)?;
    let [base] = g.args(wide, "convert/kind")?;
    let precision = |v, w| matches!(g.ty(v),SchemaBody::Matrix{element,..} if **element==SchemaBody::FloatingPoint(w));
    require(
        precision(base, FloatWidth::W32)
            && precision(wide, FloatWidth::W64)
            && precision(id, FloatWidth::W32),
        "unproved fold conversion",
    )?;
    let &[acc, i] = visit.vars.as_slice() else {
        return Err("unexpected fold carrier".into());
    };
    let [test, len] = g.args(visit.guard.ok_or("missing fold guard")?, "compare/lte")?;
    require(
        test == i && g.args::<1>(len, "sequence/length")? == [wide],
        "wrong fold extent",
    )?;
    let [selected, next] = g.args(g.recur(visit.result)?, "core/composite-pack")?;
    let [prev, one] = g.args(next, "math/add")?;
    require(prev == i, "wrong fold index")?;
    g.integer(one, 1)?;
    let (condition, [yes, no]) = g.cases(selected)? else {
        return Err("expected a selection".into());
    };
    require(
        yes.pattern == Pattern::Bool(true)
            && no.pattern == Pattern::Bool(false)
            && yes.guard.is_none()
            && no.guard.is_none()
            && yes.result == acc
            && g.args::<2>(no.result, "access/scalar")? == [wide, i],
        "selection must preserve an input element",
    )?;
    let Expr::Call(op, args) = g.get(condition) else {
        return Err("missing selection predicate".into());
    };
    require(args == &[acc, no.result], "wrong predicate operands")?;
    match op.as_str() {
        "compare/gt" => Ok((base, C::Greater)),
        "compare/lt" => Ok((base, C::Less)),
        "compare/gte" => Ok((base, C::GreaterEqual)),
        "compare/lte" => Ok((base, C::LessEqual)),
        _ => Err("unsupported selection predicate".into()),
    }
}

pub(super) fn plan(
    g: &Graph,
    root: Id,
    l: &mut Layout,
    objects: &mut BTreeMap<String, Vec<u8>>,
) -> Result<Products> {
    // The second product's columns determine the row-map output width.
    let [map] = g.args(root, "matrix/transpose")?;
    let Expr::Map { value, .. } = *g.get(map) else {
        return Err("expected a row map".into());
    };
    let [product] = g.args(value, "matrix/transpose")?;
    let [weights, last_id] = g.args(product, "matrix/matmul")?;
    let (last, depth, columns) = l.matrix(g, last_id, "f32")?;
    let (bound, index, _) = g.row_map(root, columns)?;
    let ([slice, transposed], steps) = steps(g, weights, objects)?;
    let [left_id, selector] = g.args(slice, "access/rows")?;
    let [right_id] = g.args(transposed, "matrix/transpose")?;
    let (left, rows, inner) = l.matrix(g, left_id, "f32")?;
    let (right, other_rows, other_inner) = l.matrix(g, right_id, "f32")?;
    require(
        selector == index
            && other_rows == depth
            && other_inner == inner
            && rows * columns <= 16_777_216,
        "unproved contraction dimensions or selector",
    )?;
    let count = l.scalar(g, bound, "u64")?;
    for k in [inner, depth] {
        let name = format!("mech_product_{TILE}_{k}_{TILE}");
        if let std::collections::btree_map::Entry::Vacant(entry) = objects.entry(name) {
            entry.insert(emit_product(TILE, k, TILE)?);
        }
    }
    // Only full tiles may take part in row reductions in packed form.
    let packed = rows % TILE == 0 && depth % TILE == 0;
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
