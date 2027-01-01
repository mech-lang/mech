//! A per-invocation thin buffer is reset when its owning iteration re-enters.
//! Copies and tuple lanes can borrow it during that invocation. A tail
//! carrier that retains local storage keeps its own copy on the incoming edge.
use super::{Action, Id, Loop, P, Plan, Result, S, Scalar, Scope, backend, flat_buffer, width};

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
            S::Table { columns, .. } => columns.iter().any(|column|
                (column.schema == S::String) == (self == Self::Text)),
            other if self == Self::Words => flat_buffer(other),
            S::String => true,
            S::Matrix { element, .. } => self.carries_buffer(element),
            _ => false,
        }
    }
}

/// A returned word buffer needs its own storage in the caller. Untagged
/// tuple fields have fixed lane offsets and can be sealed independently.
/// Tagged or other aggregate buffer kinds still require their own rules.
pub(super) fn result_word_lanes(body: &S) -> Option<Vec<usize>> {
    fn collect(body: &S, offset: usize, lanes: &mut Vec<usize>) -> Option<()> {
        if flat_buffer(body) {
            lanes.push(offset);
        } else if let S::Tuple(fields) = body {
            let mut offset = offset;
            for field in fields {
                collect(field, offset, lanes)?;
                offset = offset.checked_add(width(field).ok()?)?;
            }
        } else if BufferKind::Words.carries_buffer(body) {
            return None;
        }
        Some(())
    }

    let mut lanes = Vec::new();
    collect(body, 0, &mut lanes)?;
    (!lanes.is_empty()).then_some(lanes)
}

pub(super) struct StoragePlan {
    pub(super) carriers: Vec<bool>,
    pub(super) results: Vec<Id>,
}

pub(super) fn buffer_storage(
    plan: &Plan,
    local_buffers: impl Iterator<Item = usize>,
    kind: BufferKind,
    words: &super::split_words::Views,
) -> Result<StoragePlan> {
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
            Action::LibraryCall { template, operands, output }
                if template.primitive() == P::SetExtentConversion
                    || (template.primitive() == P::SetUnion
                        && operands.get(1).is_some_and(|right| super::library::open_union_with_empty(plan, *output, *right))) =>
            {
                edge(operands[0], *output);
            }
            Action::LibraryCall { template, operands, output }
                if template.primitive() == P::RecordFieldAccess
                    && matches!(template.inputs()[0].body(), S::Table { .. }) =>
            {
                edge(operands[0], *output);
            }
            Action::LibraryCall { template, operands, output }
                if template.primitive() == P::MatrixTranspose
                    && match kind {
                        BufferKind::Words => super::matrix::borrows_transposed_vector(
                            template.inputs()[0].body(), template.output().body(),
                        ),
                        BufferKind::Text => super::matrix::is_text_vector(template.inputs()[0].body()),
                    } =>
            {
                edge(operands[0], *output);
            }
            Action::LibraryCall { template, output, .. }
                if kind == BufferKind::Text
                    && template.primitive() == P::TextSplit
                    && let Some(view) = words.view(*output) =>
            {
                edge(view.input, *output);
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
                    && matches!(template.primitive(), P::MatrixHorizontal(_) | P::MatrixVertical(_))
                    && !super::matrix::is_text_vector(template.output().body()) =>
            {
                for &operand in operands {
                    edge(operand, *output);
                }
            }
            Action::CollectionPush { collection, value }
                if kind == BufferKind::Text
                    && !super::lines(plan.values()[plan.collections()[*collection as usize].output().get() as usize]
                        .definition().body()) =>
            {
                // A tuple row stores borrowed spans. A later push or
                // publication needs an element owner before retaining them.
                cell_escapes[value.get() as usize] = true;
            }
            _ => {}
        }
    }
    let mut return_sites = vec![None; count];
    for (index, iteration) in plan.iterations().iter().enumerate() {
        match iteration {
            Loop::Tail(tail) => {
                // This result has a dedicated exit copy validated by the
                // control plan. An escaping word buffer can be sealed there.
                let result = tail.result().get() as usize;
                if kind == BufferKind::Words
                    && result_word_lanes(plan.values()[result].definition().body()).is_some()
                {
                    return_sites[result] = Some((index as u32, tail.parent(), tail.result()));
                }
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
    let mut owned_results = vec![false; count];
    let mut results = Vec::new();
    let mut visited = vec![false; count];
    let mut pending = Vec::new();

    // Discover the copies first. An owned carrier also produces a fresh
    // buffer whose backing storage lives until its enclosing loop advances.
    let mut origin = 0;
    while let Some(&(source, owner)) = origins.get(origin) {
        origin += 1;
        walk(&aliases, source, &mut visited, &mut pending, |value| {
            let scope = plan.value_scopes()[value];
            if value != source && let Some((iteration, parent, result)) = return_sites[value] {
                if owned_results[value] {
                    return Ok(false);
                }
                if !survives(scope, owner) && owner.is_some_and(|owner| belongs_to(owner, iteration)) {
                    owned_results[value] = true;
                    results.push(result);
                    origins.push((value, parent));
                    return Ok(false);
                }
            }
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
    // boundaries. Only incoming edges that copy the value cut aliases.
    for (source, owner) in origins {
        walk(&aliases, source, &mut visited, &mut pending, |value| {
            if value != source && owned_results[value] {
                return Ok(false);
            }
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
    Ok(StoragePlan { carriers: owned, results })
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
