//! Select a relational count from the complete, bound lexical declarations.
//! A custom comparison, extra operation/filter or different yield stays on
//! the ordinary lexical path. No source names are used as factory evidence.
use super::*;
use crate::resident::collection_reductions::{CountKeyKind, unrestricted_row};
use crate::resident::native_collection_semantics::{self, NativeCollectionPrimitive as P};
use crate::{
    CollectionPattern as Pattern, ComprehensionDeclaration as Control, ComprehensionKind,
    ComprehensionStep as Step, ComprehensionValue as V, ControlOperationBody as Body,
};
use mech_core::{SchemaTable, ValueData};

#[derive(Clone, Copy, Debug)]
pub(crate) enum Reduction {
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
    AdjacentChanges {
        keys: u16,
    },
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
            .or_else(|| adjacent(control, catalog, artifact)),
    }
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
