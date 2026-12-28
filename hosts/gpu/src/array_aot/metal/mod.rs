//! Lift independent, pure row computations to rank-two tensor operations.
//! One register represents either a shared matrix or a stack of row values.
//! The leading axis of the latter is reserved for the generator. No operation
//! may combine rows across it. Mech selects and emits the Metal kernels.
use super::*;
mod elementary;
mod stream;

use mech_compute::ComparisonOperation as C;
use mech_engine::MatrixBlockRows;

#[derive(Serialize)]
pub struct MetalPlan {
    profile: &'static str,
    layout: TensorLayout,
    count: usize,
    nodes: Vec<Node>,
    result: usize,
    schedule: Schedule,
}

#[derive(Serialize)]
struct Schedule {
    kind: &'static str,
    kernels: Vec<Kernel>,
    source: String,
}

#[derive(Serialize)]
struct Kernel {
    name: String,
    inputs: Vec<usize>,
    output: usize,
    groups: usize,
    threads: usize,
}

#[derive(Serialize)]
struct TensorLayout {
    inputs: Vec<Port>,
    element: &'static str,
    output_shape: [usize; 2],
    output_bytes: usize,
}

#[derive(Serialize)]
struct Node {
    op: &'static str,
    // For inputs this holds a port number. Otherwise, earlier registers.
    args: Vec<usize>,
    shape: [usize; 2],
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
                require(port.element == "f32", "Metal input must be f32")?;
                self.emit("input", &[*i], [m, n], false)
            }
            Expr::Call(name, args) => match (name.as_str(), args.as_slice()) {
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
                    require(
                        !y.mapped && x.shape[1] == y.shape[0],
                        "invalid lifted contraction",
                    )?;
                    self.emit(
                        "matmul",
                        &[x.reg, y.reg],
                        [x.shape[0], y.shape[1]],
                        x.mapped,
                    )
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
                    let (a, op) = if name == "convert/kind" {
                        // Accept widening only if a proved fold selects an original
                        // FP32 value and the inverse cast immediately narrows it.
                        let (a, cmp) = products::selection(g, id)?;
                        (
                            a,
                            match cmp {
                                C::Greater | C::GreaterEqual => "max",
                                C::Less | C::LessEqual => "min",
                                _ => return Err("unsupported selection".into()),
                            },
                        )
                    } else {
                        (args[0], "sum")
                    };
                    let x = self.value(g, a)?;
                    require(x.mapped, "expected a reduction inside the row map")?;
                    self.emit(op, &[x.reg], [x.shape[0], 1], true)
                }
                _ => return Err(format!("unsupported Metal array operation {name}")),
            },
            _ => return Err("unsupported Metal array expression".into()),
        };
        self.values.insert(id, v);
        Ok(v)
    }
}

impl crate::ComputeLowerer {
    /// Opt-in numerical profile for finite FP32 data. Permits reassociation,
    /// contracted arithmetic, and differences in signed zero and transcendentals.
    /// Scalar row count must match the specialization at execution time.
    pub fn metal_array_f32(
        &self,
        art: &ProgramArtifact,
        shapes: &BTreeMap<String, [usize; 2]>,
    ) -> Result<MetalPlan> {
        let (g, root) = Graph::build(art)?;
        let inputs = input_layout(art, shapes, 1)?.inputs;
        let (bound, index, body, rows) = g.row_generator(root)?;
        let count = g.input(bound)?;
        require(inputs[count].element == "u64", "expected u64 row count")?;
        let mut lift = Lift {
            index,
            inputs: &inputs,
            nodes: vec![],
            values: BTreeMap::new(),
        };
        let result = lift.value(&g, body)?;
        let [m, n] = result.shape;
        require(
            result.mapped
                && m * n <= 16_777_216
                && (rows == MatrixBlockRows::InferOrZero
                    || rows == MatrixBlockRows::Fixed(n as u64)),
            "invalid mapped output shape",
        )?;
        require(
            matrix_type(g.ty(root), &result.shape)? == "f32",
            "wrong output precision",
        )?;
        let nodes = lift.nodes;
        let schedule = match stream::lower(&nodes, result.reg) {
            Some(plan) => plan,
            None => elementary::lower(&nodes, result.reg)?,
        };
        Ok(MetalPlan {
            schedule,
            profile: "metal",
            count,
            nodes,
            result: result.reg,
            layout: TensorLayout {
                inputs,
                element: "f32",
                output_shape: result.shape,
                output_bytes: 4 * m * n,
            },
        })
    }
}
