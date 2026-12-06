//! A per-invocation thin buffer is reset when its owning iteration re-enters.
//! Copies and tuple lanes can borrow it during that invocation. A tail
//! carrier that retains local storage keeps its own copy on the incoming edge.
use super::{Action, Id, Loop, P, Plan, Result, S, Scalar, Scope, backend, flat_buffer};

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum BufferKind {
    Words,
    Text,
}

impl BufferKind {
    pub(super) fn carries_buffer(self, body: &S) -> bool {
        match body {
            S::Tuple(fields) => fields.iter().any(|field| self.carries_buffer(field)),
            S::Enum { variants, .. } => variants
                .iter()
                .filter_map(|variant| variant.payload.as_ref())
                .any(|field| self.carries_buffer(field)),
            S::Option(payload) => self.carries_buffer(payload),
            other if self == Self::Words => flat_buffer(other),
            S::String => true,
            S::Matrix { element, .. } => self.carries_buffer(element),
            _ => false,
        }
    }
}

pub(super) fn carrier_storage(
    plan: &Plan,
    local_buffers: impl Iterator<Item = usize>,
    kind: BufferKind,
) -> Result<Vec<bool>> {
    let count = plan.values().len();
    let mut aliases = vec![Vec::new(); count];
    let mut cell_escapes = vec![false; count];
    let mut edge = |from: Id, to: Id| {
        let target = to.get() as usize;
        if kind.carries_buffer(plan.values()[target].definition().body()) {
            aliases[from.get() as usize].push(target);
        }
    };
    for block in plan.blocks() {
        match block.action() {
            Action::Scalar(Scalar::Copy { source, output })
            | Action::Structural { source, output, .. } => edge(*source, *output),
            Action::LibraryCall {
                template,
                operands,
                output,
            } if matches!(template.primitive(), P::CompositePack(_) | P::EnumPack) => {
                for &operand in operands {
                    edge(operand, *output);
                }
            }
            Action::LibraryCall {
                template,
                operands,
                output,
            } if kind == BufferKind::Text
                && matches!(
                    template.primitive(),
                    P::StringAllAccess | P::StringRangeAccess | P::StringScalarAccess
                        | P::MatrixScalarAccess | P::TextLines | P::TextSplitOnce
                ) =>
            {
                edge(operands[0], *output);
            }
            Action::LibraryCall { template, operands, output }
                if kind == BufferKind::Text
                    && matches!(template.primitive(), P::MatrixHorizontal(_) | P::MatrixVertical(_)) =>
            {
                for &operand in operands {
                    edge(operand, *output);
                }
            }
            Action::CollectionPush { value, .. } if kind == BufferKind::Text => {
                // A tuple row stores borrowed spans. A later push or
                // publication needs an element owner before retaining them.
                cell_escapes[value.get() as usize] = true;
            }
            _ => {}
        }
    }
    for iteration in plan.iterations() {
        match iteration {
            Loop::Tail(tail) => {
                edge(tail.seed(), tail.carrier());
                edge(tail.next(), tail.carrier());
            }
            Loop::Collection(generator) if kind == BufferKind::Text => {
                use mech_engine::native_artifact::NativeCollectionSource;
                if let (NativeCollectionSource::Value(source), Some(element)) =
                    (generator.source(), generator.element())
                {
                    edge(*source, element);
                }
            }
            _ => {}
        }
    }

    let belongs_to = |mut target: u32, owner: u32| {
        loop {
            if target == owner {
                return true;
            }
            let Some(parent) = plan.iterations()[target as usize].as_ref().parent() else {
                return false;
            };
            target = parent;
        }
    };

    let survives = |scope, owner| {
        let Some(owner) = owner else { return true };
        match scope {
            Scope::Immutable { iteration: None } => false,
            Scope::Immutable { iteration: Some(target) } => belongs_to(target, owner),
            Scope::Carrier { iteration: target } => target != owner && belongs_to(target, owner),
        }
    };
    let mut origins = local_buffers
        .filter_map(|source| match plan.value_scopes()[source] {
            Scope::Immutable { iteration: Some(owner) } => Some((source, Some(owner))),
            _ => None,
        })
        .collect::<Vec<_>>();
    let mut owned = vec![false; plan.iterations().len()];
    let mut visited = vec![false; count];
    let mut pending = Vec::new();

    // Discover the copies first. An owned carrier also produces a fresh
    // buffer whose backing storage lives until its enclosing loop advances.
    let mut origin = 0;
    while let Some(&(source, owner)) = origins.get(origin) {
        origin += 1;
        walk(&aliases, source, &mut visited, &mut pending, |value| {
            let scope = plan.value_scopes()[value];
            if let Scope::Carrier { iteration: target } = scope
                && value != source
            {
                if owned[target as usize] {
                    return Ok(false);
                }
                if !survives(scope, owner)
                    && owner.is_some_and(|owner| belongs_to(owner, target))
                    && let Loop::Tail(tail) = &plan.iterations()[target as usize]
                {
                    owned[target as usize] = true;
                    origins.push((value, tail.parent()));
                    return Ok(false);
                }
            }
            Ok(survives(scope, owner))
        })?;
    }

    // Verify every remaining borrow against the final set of ownership
    // boundaries. Only incoming edges of the copying carriers cut aliases.
    for (source, owner) in origins {
        walk(&aliases, source, &mut visited, &mut pending, |value| {
            let scope = plan.value_scopes()[value];
            if let Scope::Carrier { iteration: target } = scope
                && value != source
                && owned[target as usize]
            {
                return Ok(false);
            }
            if !survives(scope, owner) {
                return Err(backend(format!(
                    "thin {kind:?} buffer {source} would outlive iteration {owner:?} through value {value}"
                )));
            }
            if cell_escapes[value] {
                return Err(backend("thin mutable text cannot escape into a collection cell"));
            }
            Ok(true)
        })?;
    }
    Ok(owned)
}

fn walk(
    aliases: &[Vec<usize>],
    source: usize,
    visited: &mut [bool],
    pending: &mut Vec<usize>,
    mut visit: impl FnMut(usize) -> Result<bool>,
) -> Result<()> {
    visited.fill(false);
    pending.push(source);
    while let Some(value) = pending.pop() {
        if !std::mem::replace(&mut visited[value], true) && visit(value)? {
            pending.extend_from_slice(&aliases[value]);
        }
    }
    Ok(())
}
