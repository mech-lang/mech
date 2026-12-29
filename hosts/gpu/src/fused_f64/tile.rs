//! Interchange independent destinations into lanes, keeping the source fold
//! serial. Each logical column is one lane vector (or a broadcast scalar).
use super::*;
use crate::array_aot::{
    TILE,
    graph::{Expr, Graph, Id},
};

pub(crate) mod pairs;

type Columns = Vec<Tensor>;

fn inputs(f: &mut FusedProgram, name: &str, count: usize, lanes: usize) -> Columns {
    let offset = f.initial.len();
    f.inputs.push(NativeInput {
        name: name.into(),
        offset,
        rows: lanes,
        columns: count,
    });
    f.initial.resize(offset + count * lanes, 0.);
    (0..count)
        .map(|c| {
            let start = offset + c * lanes;
            Tensor {
                rows: lanes,
                columns: 1,
                values: (start..start + lanes).map(Operand::Register).collect(),
            }
        })
        .collect()
}

struct Tile<'a> {
    program: FusedProgram,
    values: BTreeMap<Id, Columns>,
    // The only index allowed in a streamed expression is the current
    // destination. An unindexed matrix reference reads the source row.
    destination: Option<(Id, Id, Columns)>,
    source_dependent: BTreeSet<Id>,
    g: &'a Graph<'a>,
}
impl<'a> Tile<'a> {
    fn new(g: &'a Graph) -> Self {
        Self {
            program: FusedProgram {
                finite: Some(vec![]),
                ..FusedProgram::empty()
            },
            values: BTreeMap::new(),
            destination: None,
            source_dependent: BTreeSet::new(),
            g,
        }
    }
    fn eval(&mut self, id: Id) -> Result<Columns, String> {
        if let Some(value) = self.values.get(&id) {
            return Ok(value.clone());
        }
        let columns = match self.g.get(id) {
            Expr::Float(x) => vec![Tensor {
                rows: 1,
                columns: 1,
                values: vec![Operand::Constant(*x)],
            }],
            Expr::Call(name, args) if name == "access/rows" => {
                let Some((matrix, index, target)) = &self.destination else {
                    return Err("indexed update".into());
                };
                if args.as_slice() != [*matrix, *index] {
                    return Err("non-local destination selector".into());
                }
                target.clone()
            }
            Expr::Call(name, args) => {
                let xs = args
                    .iter()
                    .map(|&v| self.eval(v))
                    .collect::<Result<Vec<_>, _>>()?;
                if args.iter().any(|a| self.source_dependent.contains(a)) {
                    self.source_dependent.insert(id);
                }
                match (name.as_str(), xs.as_slice()) {
                    ("stats/sum/column", [values]) if self.destination.is_some() => {
                        let mut sum = Tensor {
                            rows: 1,
                            columns: 1,
                            values: vec![Operand::Constant(0.)],
                        };
                        for (i, x) in values.iter().enumerate() {
                            // +0 is an exact identity for a proven nonnegative
                            // first term, including the sign of a squared zero.
                            sum = if i == 0 && x.values.iter().all(|&v| self.program.nonnegative(v))
                            {
                                x.clone()
                            } else {
                                self.program.operation("math/add", &[sum, x.clone()])?
                            };
                        }
                        vec![sum]
                    }
                    ("core/require-finite" | "math/neg" | "math/sqrt", [values]) => values
                        .iter()
                        .map(|v| self.program.operation(name, std::slice::from_ref(v)))
                        .collect::<Result<_, _>>()?,
                    ("math/add" | "math/sub" | "math/mul" | "math/div", [a, b])
                        if a.len() == b.len() || a.len() == 1 || b.len() == 1 =>
                    {
                        (0..a.len().max(b.len()))
                            .map(|i| {
                                self.program.operation(
                                    name,
                                    &[a[i % a.len()].clone(), b[i % b.len()].clone()],
                                )
                            })
                            .collect::<Result<_, _>>()?
                    }
                    _ => return Err(format!("unsupported tile operation {name}")),
                }
            }
            _ => return Err("non-local tile input".into()),
        };
        self.values.insert(id, columns.clone());
        Ok(columns)
    }
}

mod metal;
mod single;

/// Both backends consume the same checked, scalar instruction lists. CPU
/// groups adjacent destinations into lanes. Metal assigns one per thread.
pub(crate) struct Expressions {
    fold: FusedProgram,
    step: FusedProgram,
    pub pairs: Option<pairs::PairMap>,
}

impl Expressions {
    pub(crate) fn objects(&self) -> Result<(Vec<u8>, Vec<u8>), String> {
        Ok((
            self.fold.aot_stream_object(&["source", "column"], true)?,
            self.step.aot_object_with_output("result", true)?,
        ))
    }
}

pub(crate) fn lower(
    lanes_per_row: usize,
    g: &Graph,
    n: usize,
    width: usize,
    [matrix, column, index, terms]: [Id; 4],
    [p, v, a, dt]: [Id; 4],
    updates: [Id; 2],
) -> Result<Expressions, String> {
    let mut fold = Tile::new(g);
    let lanes = width * lanes_per_row;
    let f = &mut fold.program;
    f.initial.resize(lanes, 0.);
    f.states.push((CellSlotId::new(0), 0, lanes));
    // Pair adjacent destinations in the physical frame. A logical
    // lanes_per_row x width state would instead pair different columns, requiring
    // lane permutations on every reduction back edge.
    f.state_shapes.push((lanes, 1));
    fold.values.insert(matrix, inputs(f, "source", width, 1));
    fold.values.insert(column, inputs(f, "column", 1, 1));
    fold.destination = Some((
        matrix,
        index,
        inputs(f, "destination", width, lanes_per_row),
    ));
    fold.source_dependent.extend([matrix, column]);
    let values = fold.eval(terms)?;
    if values.len() != width || !fold.source_dependent.contains(&terms) {
        return Err("reduction must visit all sources and preserve the carrier width".into());
    }
    let pairs = if lanes_per_row == TILE || lanes_per_row == 1 {
        pairs::PairMap::prove(&fold, &values, matrix, column, n)
    } else {
        None
    };
    let f = &mut fold.program;
    for (j, x) in values.into_iter().enumerate() {
        let acc = Tensor {
            rows: lanes_per_row,
            columns: 1,
            values: (j * lanes_per_row..(j + 1) * lanes_per_row)
                .map(Operand::Register)
                .collect(),
        };
        let next = f.operation("math/add", &[acc, x])?;
        // A finite term cannot restore a nonfinite sum. The ordinary
        // stream checks each prefix. PairMap proves finite prefixes from
        // its guarded term range before it can replace that stream.
        f.finite.as_mut().unwrap().extend_from_slice(&next.values);
        f.updates.extend(next.values);
    }

    let mut step = Tile::new(g);
    for (id, name) in [(p, "first"), (v, "second"), (a, "reduced")] {
        step.values
            .insert(id, inputs(&mut step.program, name, width, lanes_per_row));
    }
    step.values
        .insert(dt, inputs(&mut step.program, "scalar", 1, 1));
    let mut values = vec![];
    for id in updates {
        let next = step.eval(id)?;
        if next.len() != width || next.iter().any(|v| v.rows != lanes_per_row) {
            return Err("update must preserve the carrier shape".into());
        }
        values.extend(next.into_iter().flat_map(|col| col.values));
    }
    step.program.outputs.insert(
        "result".into(),
        Tensor {
            rows: lanes_per_row,
            columns: 2 * width,
            values,
        },
    );
    Ok(Expressions {
        fold: fold.program,
        step: step.program,
        pairs,
    })
}
