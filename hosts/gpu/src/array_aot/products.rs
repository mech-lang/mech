//! Fuse a mapped pair of contractions across a sequence of row-local maps
//! and folds. Only one block of the intermediate is live per worker.
use super::*;
use crate::batched::{jit::rows::RowProgram, product::emit_product};
use mech_compute::{
    BinaryOperation as B, ComparisonOperation as C, ElementwiseOperation as E,
    ScalarComputation as S, ScalarInstruction, ScalarOperand::Register as R, UnaryOperation as U,
};

#[derive(Clone, Copy)]
pub(super) struct Panel {
    pub compare: C,
    pub before: B,
    pub after: B,
}

pub(super) struct Products {
    pub panel: Option<Panel>,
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

fn row(objects: &mut BTreeMap<String, Vec<u8>>, name: &str, fold: bool, ops: Vec<S>) -> Result<()> {
    let instructions = ops
        .into_iter()
        .enumerate()
        .map(|(i, computation)| ScalarInstruction {
            output: i + 2,
            computation,
        })
        .collect::<Vec<_>>();
    let plan = RowProgram {
        instructions: &instructions,
        register_count: 2 + instructions.len(),
        item_register: 0,
        other_register: 1,
        output: R(instructions.len() + 1),
        fold,
        keep_if_true: fold,
    };
    objects.insert(name.into(), plan.emit(name).map_err(|e| format!("{e:?}"))?);
    Ok(())
}

fn binary(g: &Graph, id: Id) -> Result<(B, Id, Id)> {
    let Expr::Call(name, inputs) = g.get(id) else {
        return Err("expected row arithmetic".into());
    };
    let [x, y] = inputs[..] else {
        return Err("expected binary row operation".into());
    };
    let op = match name.as_str() {
        "math/sub" => B::Subtract,
        "math/add" => B::Add,
        "math/div" => B::Divide,
        "math/mul" => B::Multiply,
        _ => return Err("unsupported row arithmetic".into()),
    };
    Ok((op, x, y))
}
fn elementwise(op: B) -> S {
    S::Elementwise {
        operation: E::Binary(op),
        inputs: vec![R(0), R(1)],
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
    let (post, transformed, total) = binary(g, weights)?;
    require(
        g.args::<1>(total, "stats/sum/column")? == [transformed],
        "wrong reduction source",
    )?;
    let Expr::Call(unary, args) = g.get(transformed) else {
        return Err("expected row transform".into());
    };
    let [inner_map] = args[..] else {
        return Err("expected unary row transform".into());
    };
    let op = match unary.as_str() {
        "math/exp" => U::Exp,
        "math/sqrt" => U::Sqrt,
        "math/sin" => U::Sin,
        "math/cos" => U::Cos,
        _ => return Err("unsupported row transform".into()),
    };
    let (pre, values, scalar) = binary(g, inner_map)?;
    let (source, compare) = selection(g, scalar)?;
    require(source == values, "wrong selection source")?;
    let [slice, transposed] = g.args(values, "matrix/matmul")?;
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
    // A full first product tile is already in the left operand layout
    // for the second product. Only the unary call needs a scalar entry.
    // Keep the scalar row schedule for incomplete tiles to avoid feeding
    // padding into a fold, a library call, or the next contraction.
    let unary = |reg| S::Elementwise {
        operation: E::Unary(op),
        inputs: vec![R(reg)],
    };
    let panel = if rows % TILE == 0 && depth % TILE == 0 {
        row(objects, "mech_transform", false, vec![unary(0)])?;
        Some(Panel {
            compare,
            before: pre,
            after: post,
        })
    } else {
        row(
            objects,
            "mech_select",
            true,
            vec![S::Compare {
                operation: compare,
                left: R(1),
                right: R(0),
            }],
        )?;
        row(
            objects,
            "mech_transform",
            false,
            vec![elementwise(pre), unary(2)],
        )?;
        row(
            objects,
            "mech_total",
            true,
            vec![S::Elementwise {
                operation: E::Binary(B::Add),
                inputs: vec![R(1), R(0)],
            }],
        )?;
        row(objects, "mech_post", false, vec![elementwise(post)])?;
        None
    };
    l.schedule = "row-products";
    l.output_shape = [rows, columns];
    l.element = "f32";
    l.output_bytes = rows * columns * 4;
    let shared = (rows.next_multiple_of(TILE) * inner
        + depth.next_multiple_of(TILE) * inner
        + columns.next_multiple_of(TILE) * depth)
        * 4;
    let buffers = if panel.is_some() { 1 } else { 2 };
    let private = (buffers * TILE * depth + TILE * TILE) * 4;
    l.scratch_bytes = shared + l.workers * private;
    Ok(Products {
        panel,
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
