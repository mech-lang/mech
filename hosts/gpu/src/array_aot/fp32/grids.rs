//! Specialize a bounded recurrence with integer-only control. Matrices
//! stay symbolic. Each iteration contributes a sequence of periodic maps;
//! concatenated stacks are views of whole grids, never copies of their data.
use super::*;
use std::collections::BTreeSet;
#[path = "coordinates.rs"]
mod coordinates;
#[path = "fields.rs"]
mod fields;
use fields::{Arena, Field};

#[derive(Clone)]
enum Val {
    Uint(u64),
    Float(f32),
    Bool(bool),
    Array(usize),
    Stack(Vec<usize>),
    Tuple(Vec<Val>),
    Variant(usize, Vec<Val>),
}

struct Frame<'g, 'a> {
    g: &'g Graph<'g>,
    arena: &'a mut Arena,
    memo: BTreeMap<Id, Val>,
}

impl Frame<'_, '_> {
    fn number(&mut self, id: Id) -> Result<u64> {
        match self.eval(id)? {
            Val::Uint(n) => Ok(n),
            _ => Err("expected static unsigned control".into()),
        }
    }
    fn array(&mut self, id: Id) -> Result<usize> {
        match self.eval(id)? {
            Val::Array(x) => Ok(x),
            _ => Err("expected an array".into()),
        }
    }
    fn eval(&mut self, id: Id) -> Result<Val> {
        use Val::*;
        if let Some(v) = self.memo.get(&id) {
            return Ok(v.clone());
        }
        let g = self.g;
        let value = match g.get(id) {
            Expr::Integer(n) => Uint(*n),
            Expr::Logical(b) => Bool(*b),
            Expr::Float(f) if matches!(g.ty(id), SchemaBody::FloatingPoint(FloatWidth::W32)) => {
                Float(*f as f32)
            }
            Expr::Match(c, arms) => {
                let Bool(test) = self.eval(*c)? else {
                    return Err("dynamic branch in grid".into());
                };
                let arm = arms
                    .iter()
                    .find(|a| a.pattern == Pattern::Bool(test))
                    .ok_or("missing branch")?;
                require(
                    arm.guard.is_none() && arm.vars.is_empty(),
                    "unsupported scalar arm",
                )?;
                self.eval(arm.result)?
            }
            Expr::Generate {
                range,
                index,
                filter,
                value,
            } => self.generator(*range, *index, *filter, *value)?,
            Expr::RequireFinite(input) => {
                let value = self.eval(*input)?;
                match &value {
                    Float(x) => require(x.is_finite(), "nonfinite coefficient")?,
                    Array(x) => self.arena.require_finite(*x)?,
                    Stack(xs) => {
                        for &x in xs {
                            self.arena.require_finite(x)?;
                        }
                    }
                    _ => return Err("unsupported grid finite check".into()),
                }
                value
            }
            Expr::Call(op, args) => match (op.as_str(), args.as_slice()) {
                ("core/composite-pack", xs) => {
                    Tuple(xs.iter().map(|&x| self.eval(x)).collect::<Result<_>>()?)
                }
                ("core/enum-pack", [t, x]) => {
                    let Expr::Tag(t) = g.get(*t) else {
                        return Err("expected a static variant".into());
                    };
                    let fields = match self.eval(*x)? {
                        Tuple(xs) => xs,
                        other => vec![other],
                    };
                    Variant(t.checked_sub(1).ok_or("invalid ordinal")?, fields)
                }
                ("access/column", [x, k]) => {
                    let (SchemaBody::Record(fields), Expr::Field(key), Tuple(xs)) =
                        (g.ty(*x), g.get(*k), self.eval(*x)?)
                    else {
                        return Err("expected a record field".into());
                    };
                    let mut ids = fields
                        .iter()
                        .enumerate()
                        .filter(|(_, f)| mech_core::hash_str(&f.name) == *key);
                    let (i, _) = ids.next().ok_or("missing field")?;
                    require(
                        ids.next().is_none() && xs.len() == fields.len(),
                        "ambiguous field",
                    )?;
                    xs[i].clone()
                }
                ("matrix/horzcat", xs) => {
                    let mut stack = vec![];
                    for &x in xs {
                        match self.eval(x)? {
                            Array(a) => stack.push(a),
                            Stack(v) => stack.extend(v),
                            Float(f) => stack.push(self.arena.value(Field::Constant(f), 1, 0)?),
                            _ => return Err("expected a grid stack".into()),
                        }
                    }
                    Stack(stack)
                }
                ("sequence/length", [x]) => {
                    let Stack(xs) = self.eval(*x)? else {
                        return Err("expected a stack".into());
                    };
                    Uint(xs.iter().map(|i| self.arena.len(*i) as u64).sum())
                }
                ("convert/kind", [x])
                    if matches!(g.ty(id), SchemaBody::FloatingPoint(FloatWidth::W32)) =>
                {
                    Float(self.number(*x)? as f32)
                }
                (op, [a, b]) => {
                    let a = self.eval(*a)?;
                    let b = self.eval(*b)?;
                    match (a, b) {
                        (Uint(x), Uint(y)) => match op {
                            "compare/eq" => Bool(x == y),
                            "compare/lt" => Bool(x < y),
                            "compare/gt" => Bool(x > y),
                            _ => Uint(coordinates::integer(op, x, y)?),
                        },
                        (Float(x), Float(y)) => {
                            let r = match op {
                                "math/add" => x + y,
                                "math/sub" => x - y,
                                "math/mul" => x * y,
                                "math/div" => x / y,
                                _ => return Err("unsupported constant operation".into()),
                            };
                            require(r.is_finite(), "nonfinite coefficient")?;
                            Float(r)
                        }
                        (a, b) => {
                            let mut field = |x| match x {
                                Array(i) => Ok(i),
                                Float(f) => self.arena.value(Field::Constant(f), 0, 0),
                                _ => Err("unsupported field operand".into()),
                            };
                            let a = field(a)?;
                            let b = field(b)?;
                            Array(self.arena.binary(op, a, b)?)
                        }
                    }
                }
                _ => return Err(format!("unsupported FP32 operation {op}")),
            },
            _ => return Err(format!("unsupported grid expression {id}")),
        };
        self.memo.insert(id, value.clone());
        Ok(value)
    }
}

pub(super) fn lower(
    g: &Graph,
    root: Id,
    ports: &[(usize, Port)],
    ints: &BTreeMap<usize, u64>,
    code: &mut Code,
) -> Result<Output> {
    let [(index, port)] = ports else {
        return Err("expected one flat FP32 input".into());
    };
    let &[1, len] = port.shape.as_slice() else {
        return Err("expected a row matrix".into());
    };
    // The host checks the RMS. A nonfinite square or partial sum cannot
    // become finite through addition, division by the proved positive
    // finite element count, or sqrt. Bind all four checks to that chain.
    let [mean] = g.args(g.finite_input(root)?, "math/sqrt")?;
    let [total, count] = g.args(g.finite_input(mean)?, "math/div")?;
    let [sum, first] = g.args(total, "access/scalar")?;
    g.integer(first, 1)?;
    let [square] = g.args(g.finite_input(sum)?, "stats/sum/column")?;
    let [x, y] = g.args(g.finite_input(square)?, "math/mul")?;
    require(
        x == y && matches!(g.ty(root), SchemaBody::FloatingPoint(FloatWidth::W32)),
        "expected FP32 RMS",
    )?;
    let (init, arms) = g.cases(x)?;
    let mut arena = Arena::default();
    let input = arena.value(Field::Buffer(0), len, 0)?;
    let mut bindings = BTreeMap::from([(*index, Val::Array(input))]);
    for (&key, &n) in ints {
        bindings.insert(key, Val::Uint(n));
    }
    for &i in bindings.keys() {
        require(
            matches!(g.get(i),Expr::Input(j) if *j==i),
            "invalid grid input order",
        )?;
    }
    let mut frame = Frame {
        g,
        arena: &mut arena,
        memo: bindings.clone(),
    };
    let Val::Float(divisor) = frame.eval(count)? else {
        return Err("invalid RMS denominator".into());
    };
    let mut state = frame.eval(init)?;
    arena.freeze(&state, code)?;
    for _ in 0..4096 {
        let Val::Variant(tag, ref values) = state else {
            return Err("invalid recurrence state".into());
        };
        let mut selected = None;
        for arm in arms {
            if arm.pattern != Pattern::Tag(tag as u32) {
                continue;
            }
            require(arm.vars.len() == values.len(), "invalid payload")?;
            let mut memo = bindings.clone();
            memo.extend(arm.vars.iter().copied().zip(values.iter().cloned()));
            let mut frame = Frame {
                g,
                arena: &mut arena,
                memo,
            };
            if let Some(test) = arm.guard {
                match frame.eval(test)? {
                    Val::Bool(false) => continue,
                    Val::Bool(true) => (),
                    _ => return Err("non-static guard".into()),
                }
            }
            match g.get(arm.result) {
                Expr::Recur(next) => selected = Some(frame.eval(*next)?),
                _ => {
                    let result = frame.array(arm.result)?;
                    require(
                        arena.len(result) as f32 == divisor && divisor > 0.,
                        "RMS length mismatch",
                    )?;
                    let buffer = arena.materialize(result, code)?;
                    let buffer = arena.finish(buffer, code)?;
                    return Ok((vec![1, 1], "periodic-grid", buffer, true));
                }
            }
            break;
        }
        state = selected.ok_or("no matching grid arm")?;
        arena.freeze(&state, code)?;
    }
    Err("grid specialization step budget exceeded".into())
}
