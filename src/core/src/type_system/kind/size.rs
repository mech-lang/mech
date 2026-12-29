//! Size terms and the restricted witness procedure in §3.4.1.

use super::parse;
use crate::type_system::quantity::{BigInt, Bounds, Repr};
use std::collections::BTreeMap;

#[cfg_attr(
    feature = "serde",
    derive(serde_derive::Serialize, serde_derive::Deserialize)
)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Size {
    Any,
    Fixed(u64),
    Bind(String),
    Name(String),
    Add(Box<Size>, Box<Size>),
    Mul(Box<Size>, Box<Size>),
    Min(Box<Size>, Box<Size>),
    Max(Box<Size>, Box<Size>),
    /// Negative and wide literals are legal in interval bounds only.
    Integer(BigInt),
}

impl Size {
    pub fn parse(text: &str) -> Result<Self, String> {
        Self::expression(text.trim(), false, 0)
    }

    pub(super) fn bound(text: &str) -> Result<Self, String> {
        Self::expression(text.trim(), true, 0)
    }

    fn expression(text: &str, bound: bool, depth: usize) -> Result<Self, String> {
        if depth >= parse::MAX_DEPTH {
            return Err("size expression is too deeply nested".into());
        }
        let nested = |arg: &str| Self::expression(arg.trim(), bound, depth + 1);
        for op in ['+', '*'] {
            if let Some((a, _, b)) = parse::operator(text, &[op])? {
                return Self::binary(op, nested(a)?, nested(b)?, bound);
            }
        }
        if let Some(inner) = parse::wrapped(text, '(', ')')? {
            return nested(inner);
        }
        if text.contains('(') {
            let (name, args) = parse::application(text)?;
            if let [a, b] = args.as_slice()
                && matches!(name, "min" | "max")
            {
                return Self::binary(
                    if name == "min" { '<' } else { '>' },
                    nested(a)?,
                    nested(b)?,
                    bound,
                );
            }
            return Err(format!("unsupported size expression '{text}'"));
        }
        if !bound && depth == 0 && text == "*" {
            return Ok(Self::Any);
        }
        if !bound && let Some(name) = text.strip_prefix('*') {
            super::kind_identifier(name)?;
            return Ok(Self::Bind(name.into()));
        }
        if text.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            let value = parse::integer(text, bound)?;
            return Self::number(value, bound);
        }
        super::kind_identifier(text)?;
        Ok(Self::Name(text.into()))
    }

    fn number(value: BigInt, bound: bool) -> Result<Self, String> {
        if let Ok(value) = u64::try_from(&value) {
            Ok(Self::Fixed(value))
        } else if bound {
            Ok(Self::Integer(value))
        } else {
            Err(format!("extent {value} does not fit u64"))
        }
    }

    pub(super) fn value(&self) -> Option<BigInt> {
        match self {
            Self::Integer(n) => Some(n.clone()),
            Self::Fixed(n) => Some((*n).into()),
            _ => None,
        }
    }

    fn binary(op: char, a: Self, b: Self, bound: bool) -> Result<Self, String> {
        if let (Some(x), Some(y)) = (a.value(), b.value()) {
            return Self::number(
                match op {
                    '+' => x + y,
                    '*' => x * y,
                    '<' => x.min(y),
                    '>' => x.max(y),
                    _ => unreachable!(),
                },
                bound,
            );
        }
        let (l, r) = (Box::new(a), Box::new(b));
        Ok(match op {
            '+' => Self::Add(l, r),
            '*' => Self::Mul(l, r),
            '<' => Self::Min(l, r),
            '>' => Self::Max(l, r),
            _ => unreachable!(),
        })
    }

    pub(super) fn substitute(
        &self,
        values: &BTreeMap<String, Size>,
        bound: bool,
    ) -> Result<Self, String> {
        self.map_witnesses(&|name| values.get(name).cloned(), bound)
    }

    /// Only immutable size bindings can close an annotated receiver.
    /// Fold each closed subexpression with the same checked arithmetic as
    /// function specialization, retaining live names for their runtime use.
    pub fn fold_known(&self, lookup: impl Fn(&str) -> Option<u64>) -> Result<Self, String> {
        self.map_witnesses(&|name| lookup(name).map(Self::Fixed), false)
    }

    fn map_witnesses(
        &self,
        lookup: &impl Fn(&str) -> Option<Self>,
        bound: bool,
    ) -> Result<Self, String> {
        let fold = |op, x: &Self, y: &Self| {
            Self::binary(
                op,
                x.map_witnesses(lookup, bound)?,
                y.map_witnesses(lookup, bound)?,
                bound,
            )
        };
        match self {
            Self::Bind(name) | Self::Name(name) => Ok(lookup(name).unwrap_or_else(|| self.clone())),
            Self::Add(x, y) => fold('+', x, y),
            Self::Mul(x, y) => fold('*', x, y),
            Self::Min(x, y) => fold('<', x, y),
            Self::Max(x, y) => fold('>', x, y),
            _ => Ok(self.clone()),
        }
    }

    pub(super) fn visit(&self, f: &mut impl FnMut(&str, bool)) {
        match self {
            Self::Bind(name) => f(name, true),
            Self::Name(name) => f(name, false),
            Self::Add(a, b) | Self::Mul(a, b) | Self::Min(a, b) | Self::Max(a, b) => {
                a.visit(f);
                b.visit(f);
            }
            _ => {}
        }
    }

    /// Reject an impossible equality before emitting a live test. This
    /// propagates bounds forward only. An overlap supplies neither a size
    /// witness nor permission to omit the original equality or its checks.
    pub fn require_possible_width(
        &self,
        width: u64,
        lookup: impl Fn(&str) -> Option<Bounds>,
    ) -> Result<(), String> {
        fn range(term: &Size, lookup: &impl Fn(&str) -> Option<Bounds>) -> Result<Bounds, String> {
            let full = || Bounds::new(0, u64::MAX);
            match term {
                Size::Name(n) | Size::Bind(n) => Ok(lookup(n).unwrap_or_else(full)),
                Size::Fixed(n) => Ok(Bounds::new(*n, *n)),
                Size::Any => Ok(full()),
                Size::Integer(_) => Err("invalid extent".into()),
                Size::Add(x, y) | Size::Mul(x, y) | Size::Min(x, y) | Size::Max(x, y) => {
                    let (a, b) = (range(x, lookup)?, range(y, lookup)?);
                    match term {
                        Size::Min(..) => Ok(Bounds::new(a.lo.min(b.lo), a.hi.min(b.hi))),
                        Size::Max(..) => Ok(Bounds::new(a.lo.max(b.lo), a.hi.max(b.hi))),
                        _ => a.binary(
                            if matches!(term, Size::Add(..)) {
                                "+"
                            } else {
                                "*"
                            },
                            &b,
                            Repr::U64,
                        ),
                    }
                }
            }
        }
        let bounds = range(self, &lookup)?;
        if !bounds.contains(&width.into()) {
            return Err(format!(
                "shape mismatch: width {width} outside {}..={}",
                bounds.lo, bounds.hi
            ));
        }
        Ok(())
    }

    /// Collect a*n + b with exactly one unknown and non-negative constants.
    /// Reject multiple unknowns, even when the system could be solved jointly.
    fn linear(&self, values: &BTreeMap<String, Size>) -> Option<(String, BigInt, BigInt)> {
        let zero = BigInt::from(0);
        match self {
            Self::Bind(n) | Self::Name(n) if !values.contains_key(n) => {
                Some((n.clone(), 1.into(), zero))
            }
            Self::Fixed(n) => Some((String::new(), zero, (*n).into())),
            Self::Add(x, y) | Self::Mul(x, y) => {
                let (n, a, b) = x.linear(values)?;
                let (m, c, d) = y.linear(values)?;
                if !n.is_empty() && !m.is_empty() && n != m {
                    return None;
                }
                let name = if n.is_empty() { m } else { n };
                if matches!(self, Self::Add(..)) {
                    Some((name, a + c, b + d))
                } else if a == zero || c == zero {
                    Some((name, a * &d + c * &b, b * d))
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

/// A live axis is a valid direct witness, but cannot be inverted or assumed to
/// equal an independently sampled axis. The execution path rechecks actual axes.
pub(super) fn solve(
    equations: &[(Size, Size)],
    values: &mut BTreeMap<String, Size>,
) -> Result<(), String> {
    for (pattern, actual) in equations {
        if let Size::Bind(n) | Size::Name(n) = pattern
            && !matches!(actual, Size::Any)
            && (!values.contains_key(n)
                || matches!(actual, Size::Fixed(_)) && !matches!(values[n], Size::Fixed(_)))
        {
            values.insert(n.clone(), actual.clone());
        }
    }
    loop {
        let before = values.len();
        // A live witness may coincidentally have the same spelling as
        // another binder. It must never become an invertible variable.
        let fixed = values
            .iter()
            .filter(|(_, v)| matches!(v, Size::Fixed(_)))
            .map(|(n, v)| (n.clone(), v.clone()))
            .collect();
        for (pattern, witness) in equations {
            let normalized = pattern.substitute(&fixed, false)?;
            let Size::Fixed(w) = witness else {
                continue;
            };
            if let Size::Fixed(expected) = normalized {
                if expected != *w {
                    return Err(format!("shape mismatch: expected {expected}, found {w}"));
                }
            } else if let Some((name, a, b)) = normalized.linear(values)
                && a > BigInt::from(0)
            {
                let delta = BigInt::from(*w) - b;
                if delta < BigInt::from(0) || &delta % &a != BigInt::from(0) {
                    return Err(format!("no integral size witness for '{name}'"));
                }
                values.insert(name, Size::number(delta / a, false)?);
            }
        }
        if values.len() == before {
            break;
        }
    }
    for (pattern, _) in equations {
        let mut result = Ok(());
        pattern.visit(&mut |n, _| {
            if !values.contains_key(n) {
                result = Err(format!("missing a direct size witness for '{n}'"));
            }
        });
        result?;
        // Do this even for a live witness. Folding after the last substitution
        // may expose overflow in an intermediate extent.
        pattern.substitute(values, false)?;
    }
    Ok(())
}
