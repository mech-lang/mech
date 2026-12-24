//! Prove the state at each block boundary of a pure, fixed-block scan.
//! The compiled step still computes every output and the final state.
//! Only scheduling uses a power of the modular affine update.
use mech_engine::native_sequence::control::{ControlKind, Expr, Op, Program};
use std::collections::BTreeSet;

fn coefficients(e: &Expr, largest: u64) -> Option<(u64, u64)> {
    if e.kind != ControlKind::Integer {
        return None;
    }
    let (a, b) = match &e.op {
        Op::Integer(n) => (0, *n),
        Op::Parameter(0) => (1, 0),
        Op::Primitive(op, args) if args.len() == 2 => {
            let (a, b) = coefficients(&args[0], largest)?;
            let (c, d) = coefficients(&args[1], largest)?;
            match op.as_str() {
                "+" => (a.checked_add(c)?, b.checked_add(d)?),
                "*" if a == 0 || c == 0 => (
                    a.checked_mul(d)?.checked_add(b.checked_mul(c)?)?,
                    b.checked_mul(d)?,
                ),
                _ => return None,
            }
        }
        _ => return None,
    };
    // Reject overflow in any intermediate, even if a parent multiplies by zero.
    a.checked_mul(largest)?.checked_add(b)?;
    Some((a, b))
}

/// This subset has no calls, effects or unbounded iteration. Checked
/// operations are permitted only when their order is preserved.
pub(super) fn straight_line(e: &Expr) -> bool {
    match &e.op {
        Op::Integer(_)
        | Op::SignedInteger(_)
        | Op::Float(_)
        | Op::Boolean(_)
        | Op::Local(_)
        | Op::Parameter(_)
        | Op::Floats(_)
        | Op::ReadBytes(_) => true,
        Op::Primitive(op, args) => !op.starts_with("io/") && args.iter().all(straight_line),
        _ => false,
    }
}

/// Speculative blocks may finish before a failure in an earlier block. In
/// addition to the worker purity check, exclude unbounded loops and recursion.
fn finite(e: &Expr, p: &Program, active: &mut BTreeSet<String>) -> bool {
    match &e.op {
        Op::Integer(_)
        | Op::Local(_)
        | Op::SignedInteger(_)
        | Op::Boolean(_)
        | Op::Float(_)
        | Op::Parameter(_)
        | Op::ReadBytes(_)
        | Op::Floats(_)
        | Op::Type
        | Op::Text(_) => true,
        Op::Field(e, _) | Op::Convert(e) => finite(e, p, active),
        Op::Tuple(items) | Op::Primitive(_, items) => {
            items.iter().all(|item| finite(item, p, active))
        }
        Op::Sequence { effects, output } => {
            effects.iter().all(|v| finite(v, p, active)) && finite(output, p, active)
        }
        Op::Fold { body, .. } | Op::Accumulate { value: body, .. } => finite(body, p, active),
        // The range reduction checks its positive increment and exits before
        // wrapping. Nested calls and all computed bounds must also terminate.
        Op::Reduce {
            start,
            step,
            end,
            body,
            ..
        } => [start, step, end, body]
            .iter()
            .all(|v| finite(v, p, active)),
        Op::Call(name, items)
        | Op::Invoke {
            name,
            arguments: items,
            ..
        } => {
            if !items.iter().all(|item| finite(item, p, active)) || !active.insert(name.clone()) {
                return false;
            }
            let ok = p
                .functions
                .get(name)
                .is_some_and(|f| finite(&f.output, p, active));
            active.remove(name);
            ok
        }
        _ => false,
    }
}

// All residues are smaller than 2^32, so the composed multiply-add fits u64.
fn power((a, b): (u64, u64), m: u64, mut n: u64) -> (u64, u64) {
    let (mut mul, mut add) = (a % m, b % m);
    let (mut x, mut y) = (1, 0);
    while n != 0 {
        if n & 1 != 0 {
            (x, y) = (mul * x % m, (mul * y + add) % m);
        }
        (mul, add) = (mul * mul % m, (mul * add + add) % m);
        n >>= 1;
    }
    (x, y)
}

pub(super) fn plan(p: &Program, function: &str, buffer: &Expr) -> Option<[u64; 3]> {
    let Op::Integer(block @ 1024..=1048576) = buffer.op else {
        return None;
    };
    let step = p.functions.get(function)?;
    if step.inputs != [ControlKind::Integer] {
        return None;
    }
    // Workers execute the complete callback, including its local statements.
    // Only the state projection is used to compute block boundaries.
    let output = match &step.output.op {
        Op::Sequence { output, .. } => output.as_ref(),
        _ => &step.output,
    };
    let Op::Tuple(outputs) = &output.op else {
        return None;
    };
    let [state, byte] = outputs.as_slice() else {
        return None;
    };
    if state.kind != ControlKind::Integer || byte.kind != ControlKind::Integer {
        return None;
    }
    let Op::Primitive(op, args) = &state.op else {
        return None;
    };
    if !matches!(op.as_str(), "number/mod" | "%") || args.len() != 2 {
        return None;
    }
    let Op::Integer(m) = args[1].op else {
        return None;
    };
    if !(2..=u32::MAX as u64).contains(&m) {
        return None;
    }
    let update = coefficients(&args[0], m - 1)?;
    if !finite(&step.output, p, &mut BTreeSet::new()) {
        return None;
    }
    let (mul, add) = power(update, m, block);
    Some([mul, add, m])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn composed_stride_matches_source_steps() {
        for (a, b, m) in [
            (7, 0, 16),
            (0, 879, 11),
            (1, 1, 256),
            (9187, 73, 4999),
            (4294967294, 4294967293, 4294967295),
        ] {
            for n in [1, 2, 3, 17, 1024, 4097] {
                let (mul, add) = power((a, b), m, n);
                for start in [0, 1, m - 1] {
                    let end = (0..n).fold(start, |s, _| (s * a + b) % m);
                    assert_eq!((mul * start + add) % m, end);
                }
            }
        }
    }
    #[test]
    fn reject_nonlinearity_and_even_hidden_overflow() {
        let int = |op| Expr {
            op,
            kind: ControlKind::Integer,
        };
        let product = |x, y| int(Op::Primitive("*".into(), vec![x, y]));
        let s = int(Op::Parameter(0));
        assert_eq!(coefficients(&product(s.clone(), s.clone()), 7), None);
        let big = product(s, int(Op::Integer(u64::MAX)));
        assert_eq!(coefficients(&product(big, int(Op::Integer(0))), 2), None);
    }
}
