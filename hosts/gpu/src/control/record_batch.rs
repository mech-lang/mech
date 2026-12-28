//! Discover small, closed constructions of same-layout arena records. Each
//! allocation still has its own handle and storage. Only the capacity guard,
//! address calculation and cursor update are shared across the group.
use mech_engine::native_sequence::control::{ControlKind, Expr, Op, Program};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy)]
pub(super) enum Word {
    Bits(u64),
    Handle(usize),
}

pub(super) struct Batch {
    pub layout: ControlKind,
    pub rows: Vec<Vec<Word>>,
}

impl Batch {
    pub fn plan(program: &Program, name: &str) -> Option<Self> {
        let (layout, _) = constructor(program, name)?;
        let mut batch = Batch {
            layout: layout.clone(),
            rows: Vec::new(),
        };
        batch.append(program, name, &mut BTreeSet::new())?;
        (batch.rows.len() >= 2).then_some(batch)
    }

    fn append<'p>(
        &mut self,
        program: &'p Program,
        name: &'p str,
        active: &mut BTreeSet<&'p str>,
    ) -> Option<usize> {
        if active.len() >= 16 || self.rows.len() >= 64 || !active.insert(name) {
            return None;
        }
        let (layout, fields) = constructor(program, name)?;
        if layout != &self.layout {
            return None;
        }
        // The normal emitter memoizes one occurrence per invocation, even
        // when a binding is referenced by several fields. Distinct calls
        // keep distinct expression IDs. Never share across caller frames.
        let mut seen = BTreeMap::new();
        let mut row = Vec::with_capacity(fields.len());
        for field in fields {
            let word = match (&field.kind, &field.op) {
                (
                    ControlKind::Reference,
                    Op::Heap {
                        action: 0,
                        arguments,
                        arity: 0,
                        layout: None,
                        ..
                    },
                ) if arguments.is_empty() => Word::Bits(0),
                (ControlKind::Integer, Op::Integer(n)) | (ControlKind::Float, Op::Float(n)) => {
                    Word::Bits(*n)
                }
                (ControlKind::SignedInteger, Op::SignedInteger(n)) => Word::Bits(*n as u64),
                (ControlKind::Boolean, Op::Boolean(n)) => Word::Bits(u64::from(*n)),
                (
                    ControlKind::Reference,
                    Op::Invoke {
                        name: child,
                        arguments,
                        ..
                    },
                ) if arguments.is_empty() => {
                    let handle = match seen.get(field) {
                        Some(&handle) => handle,
                        None => {
                            let handle = self.append(program, child, active)?;
                            seen.insert(field, handle);
                            handle
                        }
                    };
                    Word::Handle(handle)
                }
                _ => return None,
            };
            row.push(word);
        }
        active.remove(name);
        if self.rows.len() >= 64 {
            return None;
        }
        self.rows.push(row);
        Some(self.rows.len())
    }
}

/// Reject reads, arbitrary effects, mixed layouts, computed fields and any
/// code which could fail before the checked allocation. The source IR can
/// list its sole allocation as both an effect and the returned expression.
fn constructor<'p>(program: &'p Program, name: &str) -> Option<(&'p ControlKind, &'p [Expr])> {
    let f = program.functions.get(name)?;
    if !f.inputs.is_empty() || f.output.kind != ControlKind::Reference {
        return None;
    }
    let out = match &f.output.op {
        Op::Sequence { effects, output }
            if effects.as_slice() == std::slice::from_ref(output.as_ref()) =>
        {
            output.as_ref()
        }
        _ => &f.output,
    };
    let Op::Heap {
        action: 1,
        arguments,
        arity,
        layout: Some(layout @ ControlKind::Record(declared)),
        ..
    } = &out.op
    else {
        return None;
    };
    let [
        Expr {
            op: Op::Tuple(fields),
            kind,
        },
    ] = arguments.as_slice()
    else {
        return None;
    };
    (out.kind == ControlKind::Reference
        && *arity == fields.len()
        && *arity != 0
        && *arity <= 32
        && kind == layout
        && declared.len() == fields.len()
        && declared
            .iter()
            .zip(fields)
            .all(|((_, kind), expr)| kind == &expr.kind))
    .then_some((layout, fields))
}
