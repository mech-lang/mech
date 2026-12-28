//! Prove that swapping the two rows negates each folded term. Work on the
//! same lowered instructions as the ordinary stream, after broadcasting,
//! column folds and scalar rewrites. Never build a replacement expression.
use super::*;
use cranelift_codegen::ir::{InstBuilder, Value, types::F64X2};
use cranelift_frontend::FunctionBuilder;

pub(crate) const ROW_LIMIT: f64 = 1e30;
pub(crate) const WEIGHT_LIMIT: f64 = 1e20;

#[derive(Clone, Copy, PartialEq)]
enum Exchange {
    Source(usize),
    Destination(usize),
    Even,
    Odd,
}

#[derive(Clone, Copy)]
struct Fact {
    swap: Exchange,
    lo: f64,
    hi: f64,
}

impl Fact {
    fn bounded(swap: Exchange, limit: f64) -> Self {
        Self {
            swap,
            lo: -limit,
            hi: limit,
        }
    }

    // Round each endpoint with the actual operation. For finite inputs the
    // extrema occur at endpoints (all four corners for products/quotients).
    // Exclude exceptional operations even if a later op would mask them.
    fn apply(op: Op, args: &[Self], square: bool) -> Option<Self> {
        use Exchange::*;
        let a = args[0];
        let (swap, lo, hi) = match op {
            Op::Neg if matches!(a.swap, Odd | Even) => (a.swap, -a.hi, -a.lo),
            Op::Sqrt if a.swap == Even && a.lo >= 0. => (Even, a.lo.sqrt(), a.hi.sqrt()),
            Op::Add | Op::Sub => {
                let b = args[1];
                let swap = match (a.swap, b.swap) {
                    (Odd, Odd) | (Even, Even) => a.swap,
                    (Source(i), Destination(j)) | (Destination(i), Source(j)) if i == j => {
                        if op == Op::Sub { Odd } else { Even }
                    }
                    _ => return None,
                };
                if op == Op::Add {
                    (swap, a.lo + b.lo, a.hi + b.hi)
                } else {
                    (swap, a.lo - b.hi, a.hi - b.lo)
                }
            }
            Op::Mul | Op::Div => {
                let b = args[1];
                let swap = match (a.swap, b.swap) {
                    (Odd, Odd) | (Even, Even) => Even,
                    (Odd, Even) | (Even, Odd) => Odd,
                    _ => return None,
                };
                if op == Op::Div && b.lo <= 0. && b.hi >= 0. {
                    return None;
                }
                let mut lo = f64::INFINITY;
                let mut hi = f64::NEG_INFINITY;
                for x in [a.lo, a.hi] {
                    for y in [b.lo, b.hi] {
                        let z = if op == Op::Mul { x * y } else { x / y };
                        lo = lo.min(z);
                        hi = hi.max(z);
                    }
                }
                (swap, if square { lo.max(0.) } else { lo }, hi)
            }
            _ => return None,
        };
        (lo.is_finite() && hi.is_finite()).then_some(Self { swap, lo, hi })
    }
}

pub(crate) struct PairMap {
    pub(super) code: Vec<Instruction>,
    pub(super) outputs: Vec<usize>,
}

impl PairMap {
    pub(super) fn prove(
        tile: &Tile,
        values: &Columns,
        matrix: Id,
        column: Id,
        n: usize,
    ) -> Option<Self> {
        use Exchange::*;
        // Tile::eval is lane independent. Choose lane zero for each logical
        // column. Unmapped registers (including every other lane) stay dead.
        let mut known = BTreeMap::new();
        let mut bind = |x: &Tensor, fact| {
            let Operand::Register(r) = x.at(0, 0) else {
                return None;
            };
            known.insert(r, (Operand::Register(known.len()), fact));
            Some(())
        };
        for (i, x) in tile.values[&matrix].iter().enumerate() {
            bind(x, Fact::bounded(Source(i), ROW_LIMIT))?;
        }
        for (i, x) in tile.destination.as_ref()?.2.iter().enumerate() {
            bind(x, Fact::bounded(Destination(i), ROW_LIMIT))?;
        }
        // All rows must have a bit-identical weight at runtime.
        bind(&tile.values[&column][0], Fact::bounded(Even, WEIGHT_LIMIT))?;
        let inputs = known.len();
        let mut code = Vec::new();
        for (i, inst) in tile.program.instructions.iter().enumerate() {
            let resolve = |&operand: &Operand| match operand {
                Operand::Register(r) => known.get(&r).copied(),
                Operand::Constant(v) if v.is_finite() => Some((
                    operand,
                    Fact {
                        swap: Even,
                        lo: v,
                        hi: v,
                    },
                )),
                _ => None,
            };
            let Some(args) = inst.inputs.iter().map(resolve).collect::<Option<Vec<_>>>() else {
                continue;
            };
            let (operands, facts): (Vec<_>, Vec<_>) = args.into_iter().unzip();
            let square = inst.op == Op::Mul
                && matches!(operands.as_slice(),
                [Operand::Register(a), Operand::Register(b)] if a == b);
            let fact = Fact::apply(inst.op, &facts, square)?;
            let result = Operand::Register(inputs + code.len());
            known.insert(tile.program.initial.len() + i, (result, fact));
            code.push(Instruction {
                op: inst.op,
                inputs: operands,
            });
        }
        let mut outputs = Vec::new();
        for x in values {
            let Operand::Register(id) = x.at(0, 0) else {
                return None;
            };
            let &(Operand::Register(r), fact) = known.get(&id)? else {
                return None;
            };
            // At most 2^20 additions. A factor of two leaves ample room
            // for rounding in all prefixes of either ordered sum.
            let limit = f64::MAX / (2 * n) as f64;
            if fact.swap != Odd || fact.lo < -limit || fact.hi > limit {
                return None;
            }
            outputs.push(r);
        }
        Some(Self { code, outputs })
    }

    pub(crate) fn emit(
        &self,
        f: &mut FunctionBuilder<'_>,
        mut src: Vec<Value>,
        dst: &[Value],
        weight: Value,
    ) -> Vec<Value> {
        src.extend_from_slice(dst);
        src.push(weight);
        for inst in &self.code {
            let args: Vec<_> = inst
                .inputs
                .iter()
                .map(|arg| match *arg {
                    Operand::Register(i) => src[i],
                    Operand::Constant(x) => {
                        let v = f.ins().f64const(x);
                        f.ins().splat(F64X2, v)
                    }
                })
                .collect();
            src.push(native::arithmetic(inst.op, &args, f, None));
        }
        self.outputs.iter().map(|&r| src[r]).collect()
    }
}
