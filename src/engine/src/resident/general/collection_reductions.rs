//! Select a relational count from the complete, bound lexical declarations.
//! A custom comparison, extra operation/filter or different yield stays on
//! the ordinary lexical path. No source names are used as factory evidence.
use super::*;
use crate::native_scalar::NativeScalarOp as ScalarOp;
use crate::resident::collection_reductions::{
    AsciiMembershipPositions, CountKeyKind, WordComparison, unrestricted_row,
};
use crate::resident::native_collection_semantics::{self, NativeCollectionPrimitive as P};
use crate::{
    CollectionPattern as Pattern, ComprehensionDeclaration as Control, ComprehensionKind,
    ComprehensionStep as Step, ComprehensionValue as V, ControlOperationBody as Body,
};
use mech_core::{SchemaTable, ValueData};

#[path = "packed_word_pairs.rs"]
mod packed_word_pairs;
use packed_word_pairs::PackedWordPairs;

#[derive(Clone, Copy, Debug)]
pub(crate) enum Reduction {
    #[cfg(feature = "native-artifact")]
    AlignedGrid {
        rows: u16,
        needle: u8,
        by_top_edge: bool,
    },
    #[cfg(feature = "native-artifact")]
    GridCoordinates {
        rows: u16,
        needle: u8,
    },
    #[cfg(feature = "native-artifact")]
    RotatedGrid {
        rows: u16,
        keys: u16,
        needle: u8,
    },
    Count {
        keys: u16,
        probes: u16,
        kind: CountKeyKind,
    },
    Repeat {
        keys: u16,
        value: u64,
    },
    PresentU64 {
        keys: u16,
    },
    Gather {
        keys: u16,
        indices: u16,
    },
    AsciiWordMap {
        map: u16,
    },
    AsciiMembership {
        keys: u16,
        end: u16,
        start: u64,
        probe_read: u32,
        include_last: bool,
    },
    AdjacentChanges {
        keys: u16,
    },
    WordPairs { keys: u16 },
    RemainderWords {
        keys: u16,
        divisor: WordOperand,
        comparison: WordComparison,
        against: WordOperand,
    },
    IndexedWords {
        keys: u16,
        start: WordOperand,
        end: WordOperand,
        inclusive: bool,
        comparison: WordComparison,
        against: WordOperand,
        yield_index: bool,
    },
    AdjacentWords {
        keys: u16,
        end: u16,
        inclusive: bool,
        comparison: WordComparison,
    },
}
#[derive(Clone, Debug)]
pub(crate) struct SelectedReduction {
    pub(super) kind: Reduction,
    pub(super) word_pairs: Option<std::sync::Arc<PackedWordPairs>>,
}

impl SelectedReduction {
    pub(super) fn existing(kind: Reduction) -> Self {
        Self { kind, word_pairs: None }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum WordOperand {
    Capture(u16),
    Constant(u64),
}

impl WordOperand {
    fn from_value(value: V, artifact: &ProgramArtifact) -> Option<Self> {
        match value {
            V::Input(index) => Some(Self::Capture(index)),
            V::Constant(index) => match artifact.constants().get(index)?.data() {
                ValueData::U64(value) => Some(Self::Constant(*value)),
                _ => None,
            },
            V::Local(_) => None,
        }
    }
}

fn primitive(body: &Body, catalog: &FunctionCatalog) -> Option<P> {
    let Body::Operation { operation, .. } = body else {
        return None;
    };
    native_collection_semantics::primitive(
        catalog.resident_factory(&operation.module_path, &operation.operation_name)?,
    )
}
pub(super) fn select(
    control: &Control,
    catalog: &FunctionCatalog,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<SelectedReduction> {
    if let Some(reduction) = select_existing(control, catalog, artifact, instructions, steps) {
        return Some(SelectedReduction::existing(reduction));
    }
    if control.kind != ComprehensionKind::Matrix {
        return None;
    }
    let pair = PackedWordPairs::select(control, catalog, artifact, instructions, steps)?;
    Some(SelectedReduction {
        kind: Reduction::WordPairs { keys: pair.first_input() },
        word_pairs: Some(std::sync::Arc::new(pair)),
    })
}

fn select_existing(
    control: &Control,
    catalog: &FunctionCatalog,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<Reduction> {
    if control.kind != ComprehensionKind::Matrix {
        return None;
    }
    match (control.steps.as_ref(), control.yield_value) {
        (
            [
                Step::Generator {
                    source: V::Input(keys),
                    pattern: Pattern::Bind { schema, .. },
                },
            ],
            V::Constant(constant),
        ) if artifact.schemas().get(*schema)?.body() == &SchemaBody::String => {
            let ValueData::U64(value) = artifact.constants().get(constant)?.data() else {
                return None;
            };
            Some(Reduction::Repeat {
                keys: *keys,
                value: *value,
            })
        }
        (
            [
                Step::Generator {
                    source: V::Input(_),
                    pattern: Pattern::Bind { local, schema },
                },
                Step::Operation(op),
            ],
            V::Local(output),
        ) if output == op.local
            && artifact.schemas().get(*schema)?.body() == &SchemaBody::String
            && CountKeyKind::U64.matches(artifact.schemas().get(op.schema)?.body())
            && primitive(&op.body, catalog)? == P::StringScalarAccess =>
        {
            // The maintained scalar access binder selects map lookup for
            // these canonical map inputs, whose shape is checked at runtime.
            let &[V::Input(map), V::Local(key)] = op.inputs.as_ref() else {
                return None;
            };
            (key == *local).then_some(Reduction::AsciiWordMap { map })
        }
        (
            [
                Step::Generator {
                    source: V::Input(indices),
                    pattern: Pattern::Bind { local, schema },
                },
                Step::Operation(op),
            ],
            V::Local(output),
        ) if output == op.local
            && matches!(
                artifact.schemas().get(*schema)?.body(),
                SchemaBody::Index | SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
            )
            && artifact.schemas().get(op.schema)?.body() == &SchemaBody::String
            && primitive(&op.body, catalog)? == P::StringScalarAccess =>
        {
            let &[V::Input(keys), V::Local(i)] = op.inputs.as_ref() else {
                return None;
            };
            (i == *local).then_some(Reduction::Gather {
                keys,
                indices: *indices,
            })
        }
        (
            [
                Step::Generator {
                    source: V::Input(keys),
                    pattern: Pattern::Bind { local, schema },
                },
            ],
            V::Local(output),
        ) if *local == output
            && CountKeyKind::U64.matches(artifact.schemas().get(*schema)?.body()) =>
        {
            Some(Reduction::PresentU64 { keys: *keys })
        }
        _ => inputs(control, catalog, artifact.schemas())
            .map(|(keys, probes, kind)| Reduction::Count { keys, probes, kind })
            .or_else(|| adjacent(control, catalog, artifact))
            .or_else(|| indexed_words(control, catalog, artifact, instructions, steps))
            .or_else(|| remainder_words(control, artifact, instructions, steps))
            .or_else(|| adjacent_words(control, catalog, artifact, instructions, steps))
            .or_else(|| ascii_membership(control, catalog, artifact, instructions, steps)),
    }
}

/// Match the maintained String selector and set lookup over an inclusive
/// U64 range. Only a literal probe table can prove single-byte graphemes at
/// activation. A different filter or a visible extra operation stays generic.
fn ascii_membership(
    control: &Control,
    catalog: &FunctionCatalog,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<Reduction> {
    let [
        Step::Operation(range),
        Step::Generator {
            source: V::Local(source),
            pattern: Pattern::Bind { local: index, schema },
        },
        body @ ..,
    ] = control.steps.as_ref() else {
        return None;
    };
    let (read, member, accept, read_site, endpoint) = match body {
        [Step::Operation(read), Step::Operation(member), Step::Filter(accept)] => {
            (read, member, accept, 2, None)
        }
        [
            Step::Operation(at_end),
            Step::Operation(read),
            Step::Operation(member),
            Step::Operation(either),
            Step::Filter(accept),
        ] => (read, member, accept, 3, Some((at_end, either))),
        _ => return None,
    };
    let &[V::Constant(start), V::Input(end)] = range.inputs.as_ref() else {
        return None;
    };
    let &[V::Constant(probes), V::Local(position)] = read.inputs.as_ref() else {
        return None;
    };
    let &[V::Local(candidate), V::Input(keys)] = member.inputs.as_ref() else {
        return None;
    };
    let ValueData::U64(start) = artifact.constants().get(start)?.data() else {
        return None;
    };
    let ValueData::String(probes) = artifact.constants().get(probes)?.data() else {
        return None;
    };
    let schemas = artifact.schemas();
    if !AsciiMembershipPositions::supports_probes(probes)
        || *start == 0
        || *start > probes.len() as u64
        || !unrestricted_row(schemas.get(range.schema)?, CountKeyKind::U64)
        || !CountKeyKind::U64.matches(schemas.get(*schema)?.body())
        || schemas.get(read.schema)?.body() != &SchemaBody::String
        || schemas.get(member.schema)?.body() != &SchemaBody::Bool
        || primitive(&range.body, catalog)? != P::RangeInclusive
        || primitive(&read.body, catalog)? != P::StringScalarAccess
        || primitive(&member.body, catalog)? != P::SetContains
        || *source != range.local
        || position != *index
        || candidate != read.local
        || control.yield_value != V::Local(*index)
    {
        return None;
    }
    let kernel = |at| {
        let ActivatedCollectionStep::Operation { node, .. } = instructions.get(at)? else {
            return None;
        };
        let ActivatedTurnStep::Kernel(kernel) = steps.get(node.get() as usize)? else {
            return None;
        };
        Some(kernel)
    };
    let expected_filter = if let Some((at_end, either)) = endpoint {
        let scalar = |at| Some(crate::resident::native_semantics::validated_scalar(
            &kernel(at)?.kernel,
        )?.op());
        if scalar(2)? != ScalarOp::U64Eq
            || scalar(5)? != ScalarOp::BoolOr
            || !same_binary_operands(&at_end.inputs, V::Local(*index), V::Input(end))
            || !same_binary_operands(&either.inputs, V::Local(at_end.local), V::Local(member.local))
        {
            return None;
        }
        either.local
    } else {
        member.local
    };
    if *accept != V::Local(expected_filter) {
        return None;
    }
    Some(Reduction::AsciiMembership {
        keys,
        end,
        start: *start,
        probe_read: kernel(read_site)?.reads.start,
        include_last: endpoint.is_some(),
    })
}

fn same_binary_operands(inputs: &[V], left: V, right: V) -> bool {
    inputs == [left, right] || inputs == [right, left]
}

/// A unit range with one scalar access and one comparison can run as a
/// packed scan once the actual source proves every subscript in bounds.
fn indexed_words(
    control: &Control,
    catalog: &FunctionCatalog,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<Reduction> {
    let [
        Step::Operation(range),
        Step::Generator {
            source: V::Local(source),
            pattern: Pattern::Bind { local: index, schema },
        },
        Step::Operation(read),
        Step::Operation(compare),
        Step::Filter(V::Local(filter)),
    ] = control.steps.as_ref()
    else {
        return None;
    };
    let inclusive = match primitive(&range.body, catalog)? {
        P::RangeInclusive => true,
        P::RangeExclusive => false,
        _ => return None,
    };
    let &[start, end] = range.inputs.as_ref() else {
        return None;
    };
    let &[V::Input(keys), V::Local(position)] = read.inputs.as_ref() else {
        return None;
    };
    let &[left, right] = compare.inputs.as_ref() else {
        return None;
    };
    let (against, reversed) = match (left, right) {
        (V::Local(local), other) if local == read.local => (other, false),
        (other, V::Local(local)) if local == read.local => (other, true),
        _ => return None,
    };
    let word = |schema| {
        artifact
            .schemas()
            .get(schema)
            .is_some_and(|schema| CountKeyKind::U64.matches(schema.body()))
    };
    if *source != range.local
        || position != *index
        || compare.local != *filter
        || !word(*schema)
        || !word(read.schema)
        || !unrestricted_row(artifact.schemas().get(range.schema)?, CountKeyKind::U64)
        || artifact.schemas().get(compare.schema)?.body() != &SchemaBody::Bool
        || primitive(&read.body, catalog)? != P::StringScalarAccess
    {
        return None;
    }
    let yield_index = match control.yield_value {
        V::Local(value) if value == *index => true,
        V::Local(value) if value == read.local => false,
        _ => return None,
    };
    let ActivatedCollectionStep::Operation { node, .. } = instructions.get(3)? else {
        return None;
    };
    let ActivatedTurnStep::Kernel(kernel) = steps.get(node.get() as usize)? else {
        return None;
    };
    let scalar = crate::resident::native_semantics::validated_scalar(&kernel.kernel)?.op();
    Some(Reduction::IndexedWords {
        keys,
        start: WordOperand::from_value(start, artifact)?,
        end: WordOperand::from_value(end, artifact)?,
        inclusive,
        comparison: WordComparison::from_scalar(scalar, reversed)?,
        against: WordOperand::from_value(against, artifact)?,
        yield_index,
    })
}

/// Select an unsigned remainder and comparison over a complete packed input.
fn remainder_words(
    control: &Control,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<Reduction> {
    let [
        Step::Generator {
            source: V::Input(keys),
            pattern: Pattern::Bind { local: word, schema },
        },
        Step::Operation(remainder),
        Step::Operation(compare),
        Step::Filter(V::Local(filter)),
    ] = control.steps.as_ref()
    else {
        return None;
    };
    let &[V::Local(dividend), divisor] = remainder.inputs.as_ref() else {
        return None;
    };
    let &[left, right] = compare.inputs.as_ref() else {
        return None;
    };
    if dividend != *word
        || control.yield_value != V::Local(*word)
        || compare.local != *filter
        || !CountKeyKind::U64.matches(artifact.schemas().get(*schema)?.body())
    {
        return None;
    }
    let (against, reversed) = match (left, right) {
        (V::Local(local), other) if local == remainder.local => (other, false),
        (other, V::Local(local)) if local == remainder.local => (other, true),
        _ => return None,
    };
    let scalar = |ordinal| {
        let ActivatedCollectionStep::Operation { node, .. } = instructions.get(ordinal)? else {
            return None;
        };
        let ActivatedTurnStep::Kernel(kernel) = steps.get(node.get() as usize)? else {
            return None;
        };
        Some(crate::resident::native_semantics::validated_scalar(&kernel.kernel)?.op())
    };
    if scalar(1)? != ScalarOp::U64Rem {
        return None;
    }
    Some(Reduction::RemainderWords {
        keys: *keys,
        divisor: WordOperand::from_value(divisor, artifact)?,
        comparison: WordComparison::from_scalar(scalar(2)?, reversed)?,
        against: WordOperand::from_value(against, artifact)?,
    })
}

fn adjacent_words(
    control: &Control,
    catalog: &FunctionCatalog,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<Reduction> {
    let [
        Step::Operation(range),
        Step::Generator {
            source: V::Local(source),
            pattern:
                Pattern::Bind {
                    local: index,
                    schema,
                },
        },
        Step::Operation(guard),
        Step::Filter(V::Local(accept)),
        Step::Operation(current),
        Step::Operation(sub),
        Step::Operation(previous),
        Step::Operation(compare),
        Step::Filter(V::Local(matched)),
    ] = control.steps.as_ref()
    else {
        return None;
    };
    let scalar = |ordinal| {
        let ActivatedCollectionStep::Operation { node, .. } = instructions.get(ordinal)? else {
            return None;
        };
        let ActivatedTurnStep::Kernel(kernel) = steps.get(node.get() as usize)? else {
            return None;
        };
        Some(crate::resident::native_semantics::validated_scalar(&kernel.kernel)?.op())
    };
    let inclusive = match primitive(&range.body, catalog)? {
        P::RangeInclusive => true,
        P::RangeExclusive => false,
        _ => return None,
    };
    let &[V::Constant(start), V::Input(end)] = range.inputs.as_ref() else {
        return None;
    };
    let &[V::Input(keys), V::Local(position)] = current.inputs.as_ref() else {
        return None;
    };
    let &[V::Local(guarded), V::Constant(minimum)] = guard.inputs.as_ref() else {
        return None;
    };
    let &[V::Local(subtracted), V::Constant(delta)] = sub.inputs.as_ref() else {
        return None;
    };
    let is_one = |value| {
        matches!(
            artifact.constants().get(value).map(|value| value.data()),
            Some(ValueData::U64(1))
        )
    };
    let word = |schema| {
        artifact
            .schemas()
            .get(schema)
            .is_some_and(|schema| CountKeyKind::U64.matches(schema.body()))
    };
    if !unrestricted_row(artifact.schemas().get(range.schema)?, CountKeyKind::U64)
        || ![*schema, current.schema, previous.schema]
            .into_iter()
            .all(word)
        || ![start, minimum, delta].into_iter().all(is_one)
        || *source != range.local
        || *accept != guard.local
        || *matched != compare.local
        || [position, guarded, subtracted]
            .iter()
            .any(|position| position != index)
        || control.yield_value != V::Local(*index)
        || primitive(&current.body, catalog)? != P::StringScalarAccess
        || primitive(&previous.body, catalog)? != P::StringScalarAccess
        || previous.inputs.as_ref() != [V::Input(keys), V::Local(sub.local)]
        || scalar(2)? != ScalarOp::U64Gt
        || scalar(5)? != ScalarOp::U64Sub
    {
        return None;
    }
    let reversed = match compare.inputs.as_ref() {
        [V::Local(left), V::Local(right)] if *left == current.local && *right == previous.local => {
            false
        }
        [V::Local(left), V::Local(right)] if *left == previous.local && *right == current.local => {
            true
        }
        _ => return None,
    };
    Some(Reduction::AdjacentWords {
        keys,
        end,
        inclusive,
        comparison: WordComparison::from_scalar(scalar(7)?, reversed)?,
    })
}

fn adjacent(
    control: &Control,
    catalog: &FunctionCatalog,
    artifact: &ProgramArtifact,
) -> Option<Reduction> {
    let [
        Step::Operation(length),
        Step::Operation(range),
        Step::Generator {
            source: V::Local(range_local),
            pattern:
                Pattern::Bind {
                    local: index,
                    schema,
                },
        },
        Step::Operation(current),
        Step::Operation(sub),
        Step::Operation(previous),
        Step::Operation(neq),
        Step::Filter(V::Local(filter)),
        Step::Operation(selected),
    ] = control.steps.as_ref()
    else {
        return None;
    };
    let &[V::Input(keys)] = length.inputs.as_ref() else {
        return None;
    };
    let &[V::Constant(start), V::Local(end)] = range.inputs.as_ref() else {
        return None;
    };
    let &[V::Local(sub_left), V::Constant(delta)] = sub.inputs.as_ref() else {
        return None;
    };
    let u64_type = SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64);
    let get = |s| artifact.schemas().get(s).map(|s| s.body());
    if primitive(&length.body, catalog)? != P::SequenceLength
        || primitive(&range.body, catalog)? != P::RangeInclusive
        || primitive(&sub.body, catalog)? != P::MatrixSubtract
        || ![current, previous, selected].iter().all(|op| {
            primitive(&op.body, catalog) == Some(P::StringScalarAccess)
                && get(op.schema) == Some(&SchemaBody::String)
        })
        || primitive(&neq.body, catalog)? != P::StringNotEqual
        || get(*schema)? != &u64_type
        || get(length.schema)? != &u64_type
        || get(sub.schema)? != &u64_type
        || get(neq.schema)? != &SchemaBody::Bool
        || !matches!(artifact.constants().get(start)?.data(), ValueData::U64(2))
        || !matches!(artifact.constants().get(delta)?.data(), ValueData::U64(1))
        || end != length.local
        || *range_local != range.local
        || sub_left != *index
        || current.inputs.as_ref() != [V::Input(keys), V::Local(*index)]
        || selected.inputs != current.inputs
        || previous.inputs.as_ref() != [V::Input(keys), V::Local(sub.local)]
        || !(neq.inputs.as_ref() == [V::Local(current.local), V::Local(previous.local)]
            || neq.inputs.as_ref() == [V::Local(previous.local), V::Local(current.local)])
        || *filter != neq.local
        || control.yield_value != V::Local(selected.local)
    {
        return None;
    }
    use mech_core::DimensionExpr as D;
    let range_schema = artifact.schemas().get(range.schema)?;
    if !matches!((range_schema.body(),range_schema.dimension_parameters()), (SchemaBody::Matrix {element,dimensions},[len])
        if element.as_ref() == &u64_type && matches!(dimensions.as_ref(),[D::Constant(1),D::Parameter(id)] if id.get()==0)
        && len.lower_bound() == &D::Constant(0) && len.upper_bound().is_none())
    {
        return None;
    }
    // The certified subtraction factory with these exact U64 operands yields
    // the predecessor. The range starts at two, so subtraction cannot wrap.
    Some(Reduction::AdjacentChanges { keys })
}
fn inputs(
    control: &Control,
    catalog: &FunctionCatalog,
    schemas: &SchemaTable,
) -> Option<(u16, u16, CountKeyKind)> {
    let [
        Step::Generator {
            source: V::Input(probes),
            pattern:
                Pattern::Bind {
                    local: probe,
                    schema: probe_type,
                },
        },
        Step::Operation(filter),
        Step::Operation(length),
    ] = control.steps.as_ref()
    else {
        return None;
    };
    let Body::Comprehension(inner) = &filter.body else {
        return None;
    };
    let [
        Step::Generator {
            source: V::Input(source),
            pattern:
                Pattern::Bind {
                    local: key,
                    schema: key_type,
                },
        },
        Step::Operation(eq),
        Step::Filter(V::Local(predicate)),
    ] = inner.steps.as_ref()
    else {
        return None;
    };
    let [left, right] = eq.inputs.as_ref() else {
        return None;
    };
    let peer = match (*left, *right) {
        (V::Local(i), V::Input(p)) | (V::Input(p), V::Local(i)) if i == *key => p,
        _ => return None,
    };
    let kind = CountKeyKind::from_element(schemas.get(*key_type)?.body())?;
    if control.kind != ComprehensionKind::Matrix
        || inner.kind != ComprehensionKind::Matrix
        || !unrestricted_row(schemas.get(filter.schema)?, kind)
        || control.yield_value != V::Local(length.local)
        || inner.yield_value != V::Local(*key)
        || eq.local != *predicate
        || length.inputs.as_ref() != [V::Local(filter.local)]
        || filter.inputs.get(usize::from(peer)) != Some(&V::Local(*probe))
        // The maintained equality binder also handles unsigned scalars.
        // The private factory witness and both element schemas identify it.
        || primitive(&eq.body, catalog)? != P::StringEqual
        || primitive(&length.body, catalog)? != P::SequenceLength
        || !kind.matches(schemas.get(*probe_type)?.body())
        || schemas.get(eq.schema)?.body() != &SchemaBody::Bool
        || schemas.get(length.schema)?.body()
            != &SchemaBody::UnsignedInteger(mech_core::IntegerWidth::W64)
    {
        return None;
    }
    let V::Input(source) = *filter.inputs.get(usize::from(*source))? else {
        return None;
    };
    Some((source, *probes, kind))
}
