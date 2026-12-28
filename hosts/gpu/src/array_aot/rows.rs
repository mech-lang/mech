//! A typed, target-independent graph for pure row expressions. A mapped
//! register represents one value per generator row. Other registers are
//! shared. A row operation cannot fold or permute the generator axis.
use super::*;
use mech_compute::{BinaryOperation as B, ComparisonOperation as C, UnaryOperation as U};
use mech_engine::MatrixBlockRows;

#[derive(Serialize)]
pub(super) struct Node {
    pub op: &'static str,
    // For inputs this holds a port number. Otherwise, earlier registers.
    pub args: Vec<usize>,
    pub shape: [usize; 2],
    // Preserve the exact tie predicate for ordered CPU folds. Metal's
    // numerical profile may lower the two tie policies to the same op.
    #[serde(skip)]
    predicate: Option<C>,
}

#[derive(Clone, Copy)]
struct Value {
    reg: usize,
    shape: [usize; 2],
    mapped: bool,
}

struct Lift<'a> {
    index: Id,
    inputs: &'a [Port],
    nodes: Vec<Node>,
    values: BTreeMap<Id, Value>,
}

impl Lift<'_> {
    fn emit(&mut self, op: &'static str, args: &[usize], shape: [usize; 2], mapped: bool) -> Value {
        let reg = self.nodes.len();
        self.nodes.push(Node {
            op,
            args: args.to_vec(),
            shape,
            predicate: None,
        });
        Value { reg, shape, mapped }
    }

    fn value(&mut self, g: &Graph, id: Id) -> Result<Value> {
        if let Some(&v) = self.values.get(&id) {
            return Ok(v);
        }
        let v = match g.get(id) {
            Expr::Input(i) => {
                let port = &self.inputs[*i];
                let &[m, n] = port.shape.as_slice() else {
                    return Err("expected a matrix".into());
                };
                require(port.element == "f32", "row input must be f32")?;
                self.emit("input", &[*i], [m, n], false)
            }
            Expr::Call(name, args) => match (name.as_str(), args.as_slice()) {
                ("core/require-finite", &[source]) => {
                    let x = self.value(g, source)?;
                    // Both backends enforce the arithmetic obligations, even
                    // if several uses share this register. Never turn an
                    // assertion on an unexamined input into an identity.
                    require(
                        matches!(
                            self.nodes[x.reg].op,
                            "matmul"
                                | "add"
                                | "sub"
                                | "mul"
                                | "div"
                                | "exp"
                                | "sqrt"
                                | "sin"
                                | "cos"
                                | "sum"
                        ),
                        "no finite-result check for this operation",
                    )?;
                    x
                }
                ("access/rows", &[a, i]) => {
                    let x = self.value(g, a)?;
                    require(
                        i == self.index && !x.mapped,
                        "expected current generator row",
                    )?;
                    Value { mapped: true, ..x }
                }
                ("matrix/transpose", &[a]) => {
                    let x = self.value(g, a)?;
                    require(!x.mapped, "cannot transpose the generator axis")?;
                    self.emit("transpose", &[x.reg], [x.shape[1], x.shape[0]], false)
                }
                ("matrix/matmul", &[a, b]) => {
                    let x = self.value(g, a)?;
                    let y = self.value(g, b)?;
                    require(!y.mapped, "right operand depends on the generator")?;
                    let shape = grid::product(x.shape, y.shape, [1; 3])?;
                    self.emit("matmul", &[x.reg, y.reg], shape, x.mapped)
                }
                ("math/add" | "math/sub" | "math/mul" | "math/div", &[a, b]) => {
                    let x = self.value(g, a)?;
                    let y = self.value(g, b)?;
                    let [m, n] = x.shape;
                    let [r, s] = y.shape;
                    require(
                        x.mapped && y.mapped && m == r && (n == s || n == 1 || s == 1),
                        "expected compatible mapped rows",
                    )?;
                    let op = match name.as_str() {
                        "math/add" => "add",
                        "math/sub" => "sub",
                        "math/mul" => "mul",
                        _ => "div",
                    };
                    self.emit(op, &[x.reg, y.reg], [m, n.max(s)], true)
                }
                ("math/exp" | "math/sqrt" | "math/sin" | "math/cos", &[a]) => {
                    let x = self.value(g, a)?;
                    let op = match name.as_str() {
                        "math/exp" => "exp",
                        "math/sqrt" => "sqrt",
                        "math/sin" => "sin",
                        _ => "cos",
                    };
                    self.emit(op, &[x.reg], x.shape, x.mapped)
                }
                ("stats/sum/column", &[_]) | ("convert/kind", &[_]) => {
                    let (a, op, predicate) = if name == "convert/kind" {
                        // Accept widening only if a proved fold selects an original
                        // FP32 value and the inverse cast immediately narrows it.
                        let (a, cmp) = selection(g, id)?;
                        (
                            a,
                            match cmp {
                                C::Greater | C::GreaterEqual => "max",
                                C::Less | C::LessEqual => "min",
                                _ => return Err("unsupported selection".into()),
                            },
                            Some(cmp),
                        )
                    } else {
                        (args[0], "sum", None)
                    };
                    let x = self.value(g, a)?;
                    require(x.mapped, "expected a reduction inside the row map")?;
                    let value = self.emit(op, &[x.reg], [x.shape[0], 1], true);
                    self.nodes[value.reg].predicate = predicate;
                    value
                }
                _ => return Err(format!("unsupported row operation {name}")),
            },
            _ => return Err("unsupported row expression".into()),
        };
        // A mapped register contains a stack of logical 1 x width values.
        // Validate the logical schema, not the physical packed shape.
        let logical = if v.mapped { [1, v.shape[1]] } else { v.shape };
        require(
            matrix_type(g.schema(id), &logical)? == "f32",
            "expected FP32 matrix",
        )?;
        self.values.insert(id, v);
        Ok(v)
    }
}

pub(super) struct Rows {
    pub count: usize,
    pub nodes: Vec<Node>,
    pub result: usize,
}

pub(super) fn lift(g: &Graph, root: Id, inputs: &[Port]) -> Result<Rows> {
    let (bound, index, body, rows) = g.row_generator(root)?;
    let count = g.input(bound)?;
    require(inputs[count].element == "u64", "expected u64 row count")?;
    let mut lift = Lift {
        index,
        inputs,
        nodes: vec![],
        values: BTreeMap::new(),
    };
    let result = lift.value(g, body)?;
    let [m, n] = result.shape;
    require(
        result.mapped
            && m * n <= 16_777_216
            && (rows == MatrixBlockRows::InferOrZero || rows == MatrixBlockRows::Fixed(n as u64)),
        "invalid mapped output shape",
    )?;
    require(
        matrix_type(g.schema(root), &result.shape)? == "f32",
        "wrong output precision",
    )?;
    Ok(Rows {
        count,
        nodes: lift.nodes,
        result: result.reg,
    })
}

// A widening cast, followed solely by selection of an existing element,
// can be erased together with the inverse cast. Preserve operand order,
// including ties. Prove the entire lexical fold (seed, guard and back edge).
fn selection(g: &Graph, id: Id) -> Result<(Id, C)> {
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

#[derive(Clone, Copy)]
pub(super) enum Fold {
    Select(C),
    Sum,
}

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Map(U),
    Broadcast(Fold, B),
}

/// Witness for two contractions separated by a linear chain of in-place
/// row operations. Arguments are node IDs, independent of input order.
pub(super) struct Chain {
    pub inputs: [usize; 3],
    pub ops: Vec<Operation>,
}

// Only consume the current row and its own reductions. In particular,
// identical dimensions cannot justify replacing one register by another.
pub(super) fn chain(nodes: &[Node], result: usize) -> Option<Chain> {
    let &[mut v, c] = nodes[result].args.as_slice() else {
        return None;
    };
    if nodes[result].op != "matmul" {
        return None;
    }
    let mut ops = Vec::new();
    let (a, bt) = loop {
        let node = &nodes[v];
        match (node.op, node.args.as_slice()) {
            ("matmul", &[a, b]) => break (a, b),
            (name, &[x]) => {
                ops.push(Operation::Map(match name {
                    "exp" => U::Exp,
                    "sin" => U::Sin,
                    "cos" => U::Cos,
                    "sqrt" => U::Sqrt,
                    _ => return None,
                }));
                v = x;
            }
            (name, &[x, y]) => {
                let op = match name {
                    "add" => B::Add,
                    "sub" => B::Subtract,
                    "div" => B::Divide,
                    "mul" => B::Multiply,
                    _ => return None,
                };
                let rhs = &nodes[y];
                if rhs.args.as_slice() != [x] {
                    return None;
                }
                let fold = match rhs.op {
                    "sum" => Fold::Sum,
                    "max" | "min" => Fold::Select(rhs.predicate?),
                    _ => return None,
                };
                ops.push(Operation::Broadcast(fold, op));
                v = x;
            }
            _ => return None,
        }
    };
    let ("transpose", &[b]) = (nodes[bt].op, nodes[bt].args.as_slice()) else {
        return None;
    };
    let inputs = [a, b, c];
    if !inputs.iter().all(|&i| nodes[i].op == "input") {
        return None;
    }
    ops.reverse();
    Some(Chain { inputs, ops })
}
