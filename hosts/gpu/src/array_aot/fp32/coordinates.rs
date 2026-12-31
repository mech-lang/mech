//! Verify the actual address arithmetic before substituting a periodic
//! stencil, odd-cell selection or zero insertion for a scalar map.
use super::*;

pub(super) fn integer(op: &str, x: u64, y: u64) -> Result<u64> {
    match op {
        "math/add" => x.checked_add(y),
        "math/sub" => x.checked_sub(y),
        "math/mul" => x.checked_mul(y),
        "math/div" => x.checked_div(y),
        "math/mod" => x.checked_rem(y),
        _ => None,
    }
    .ok_or_else(|| format!("invalid static index arithmetic {op}"))
}

#[derive(Clone, PartialEq)]
enum Ix {
    I,
    N(u64),
    Op(&'static str, Box<Ix>, Box<Ix>),
}
use Ix::{I, N, Op};
macro_rules! arithmetic {
    ($trait:ident,$name:ident,$op:literal) => {
        impl std::ops::$trait for Ix {
            type Output = Ix;
            fn $name(self, b: Self) -> Ix {
                Op($op, Box::new(self), Box::new(b))
            }
        }
    };
}
arithmetic!(Add, add, "math/add");
arithmetic!(Sub, sub, "math/sub");
arithmetic!(Mul, mul, "math/mul");
arithmetic!(Div, div, "math/div");
arithmetic!(Rem, rem, "math/mod");

fn odd(n: u64) -> Ix {
    let odd = |x: Ix| Op("compare/eq", Box::new(x % N(2)), Box::new(N(1)));
    let and = |a, b| Op("logic/and", Box::new(a), Box::new(b));
    and(and(odd(I), odd(I / N(n))), odd(I / N(n * n)))
}

impl Frame<'_, '_> {
    fn ix(&mut self, id: Id, index: Id, limit: &mut usize) -> Result<Ix> {
        *limit = limit.checked_sub(1).ok_or("index expression too large")?;
        if id == index {
            return Ok(I);
        }
        if let Expr::Call(name, args) = self.g.get(id)
            && let [x, y] = args.as_slice()
            && let Some(op) = [
                "math/add",
                "math/sub",
                "math/mul",
                "math/div",
                "math/mod",
                "logic/and",
                "compare/eq",
            ]
            .into_iter()
            .find(|s| *s == name)
        {
            let a = self.ix(*x, index, limit)?;
            let b = self.ix(*y, index, limit)?;
            if let (N(x), N(y)) = (&a, &b) {
                return Ok(N(integer(op, *x, *y)?));
            }
            return Ok(Op(op, Box::new(a), Box::new(b)));
        }
        Ok(N(self.number(id)?))
    }

    pub(super) fn generator(
        &mut self,
        range: Id,
        index: Id,
        filter: Option<Id>,
        value: Id,
    ) -> Result<Val> {
        let g = self.g;
        // A stack read or expansion copies finite storage. A neighbor
        // sum instead creates a new obligation on every mapped lane.
        let checked = matches!(g.get(value), Expr::RequireFinite(_));
        let value = if checked {
            g.finite_input(value)?
        } else {
            value
        };
        if let Ok([lo, hi]) = g.args(range, "range/inclusive") {
            let [a, j] = g.args(value, "access/scalar")?;
            require(
                filter.is_none() && j == index,
                "expected contiguous stack view",
            )?;
            let Val::Stack(stack) = self.eval(a)? else {
                return Err("expected stack view".into());
            };
            let (&head, tail) = stack.split_first().ok_or("empty stack")?;
            let len = self.arena.len(head) as u64;
            let (l, h) = (self.number(lo)?, self.number(hi)?);
            if l == 1 && h == len {
                return Ok(Val::Array(head));
            }
            require(
                l == len + 1
                    && h == stack.iter().map(|&i| self.arena.len(i) as u64).sum::<u64>()
                    && !tail.is_empty(),
                "partial stack read",
            )?;
            return Ok(Val::Stack(tail.to_vec()));
        }
        let [lo, hi] = g.args(range, "range/exclusive")?;
        require(self.number(lo)? == 0, "expected zero-based map")?;
        let len = self.number(hi)?;
        let n = (1..=9)
            .map(|p| 1u64 << p)
            .find(|n| n.pow(3) == len)
            .ok_or("expected power-of-two cube")?;
        let len = len as usize;
        if let Some(f) = filter {
            let [a, j] = g.args(value, "access/scalar")?;
            let a = self.array(a)?;
            require(
                self.arena.len(a) == len
                    && self.ix(f, index, &mut 128)? == odd(n)
                    && self.ix(j, index, &mut 128)? == I + N(1),
                "unsupported selection",
            )?;
            return Ok(Val::Array(self.arena.value(
                Field::Select(a),
                len / 8,
                0,
            )?));
        }
        if let Expr::Match(c, arms) = g.get(value) {
            require(
                arms.len() == 2
                    && arms.iter().all(|a| a.vars.is_empty() && a.guard.is_none())
                    && arms[0].pattern == Pattern::Bool(true)
                    && arms[1].pattern == Pattern::Bool(false)
                    && matches!(self.eval(arms[1].result)?,Val::Float(v) if v.to_bits()==0)
                    && self.ix(*c, index, &mut 128)? == odd(n),
                "unsupported expansion",
            )?;
            let [a, j] = g.args(arms[0].result, "access/scalar")?;
            let a = self.array(a)?;
            let coarse = (I % N(n)) / N(2)
                + N(n / 2) * (((I / N(n)) % N(n)) / N(2) + N(n / 2) * (I / N(n * n * 2)));
            require(
                self.arena.len(a) == len / 8 && self.ix(j, index, &mut 128)? == coarse + N(1),
                "invalid expansion read",
            )?;
            return Ok(Val::Array(self.arena.value(Field::Expand(a), len, 0)?));
        }
        require(checked, "missing checked neighbor sum")?;
        let [left, right] = g.args(value, "math/add")?;
        let [a, l] = g.args(left, "access/scalar")?;
        let [b, r] = g.args(right, "access/scalar")?;
        let a = self.array(a)?;
        require(
            self.array(b)? == a && self.arena.len(a) == len,
            "inconsistent neighbor shapes",
        )?;
        let (l, r) = (self.ix(l, index, &mut 128)?, self.ix(r, index, &mut 128)?);
        for (axis, s) in [1, n, n * n].into_iter().enumerate() {
            let lane = (I / N(s)) % N(n);
            let base = N(1) + I - lane.clone() * N(s);
            if l == base.clone() + ((lane.clone() + N(n) - N(1)) % N(n)) * N(s)
                && r == base + ((lane + N(1)) % N(n)) * N(s)
            {
                let sum = self.arena.pair(a, axis)?;
                self.arena.require_finite(sum)?;
                return Ok(Val::Array(sum));
            }
        }
        Err("unverified periodic address".into())
    }
}
