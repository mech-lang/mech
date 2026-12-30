//! Source-derived native operation recipes, with no source-name eligibility.
use super::layout::{Layout, LayoutKind, Type};
use crate::native_artifact::NativeCompileError;
use crate::native_artifact::compiler::backend;
use mech_core::ValueData;
use mech_engine::native_artifact::{
    NativeAggregateWord as Word, NativeCollectionPrimitive as Primitive, NativeF64Math,
    NativeIterationAction as Action, NativeMatchAction as Scalar, NativeMatchValue as Value,
    NativeProgramArtifactPlan as Plan, NativeScalarAggregateAction as Aggregate,
    NativeStructuralObservation as Observation, NativeStructuralStep as Step,
};

pub(in crate::native_artifact) enum Recipe {
    StringEqual {
        source: Value,
        offset: usize,
        peer: Value,
        guards: Box<[(usize, u32)]>,
        negate: bool,
        output: Value,
    },
    Aggregate(Aggregate),
    Length {
        source: Value,
        output: Value,
    },
    Read {
        source: Value,
        index: Value,
        column: Option<Value>,
        output: Value,
    },
    Buffer {
        operation: Primitive,
        operands: Box<[Value]>,
        output: Value,
    },
    Numeric {
        operation: super::numeric_matrices::Operation,
        operands: Box<[Value]>,
        output: Value,
    },
    F64Math {
        operation: NativeF64Math,
        operands: Box<[Value]>,
        output: Value,
    },
    RequireFiniteMatrix {
        source: Value,
        output: Value,
    },
    Pending(Primitive),
    None,
}
pub(super) fn selected_field<'a>(
    plan: &Plan,
    key: Value,
    table: &'a Type,
) -> Result<&'a super::layout::Field, NativeCompileError> {
    let selected = plan
        .constants()
        .iter()
        .find(|c| c.value() == key)
        .ok_or_else(|| backend("compact record selector must be a source constant"))?;
    let ValueData::Id(id) = selected.constant().data() else {
        return Err(backend("compact record selector is not an Id"));
    };
    let fields = table.fields()?;
    let mut matching = fields.iter().filter(|f| {
        f.name
            .as_ref()
            .is_some_and(|n| mech_core::hash_str(n) == *id)
    });
    let field = matching
        .next()
        .ok_or_else(|| backend("compact selected record field is absent"))?;
    if matching.next().is_some() {
        return Err(backend("compact record field selector is ambiguous"));
    }
    Ok(field)
}
fn words(layout: &Layout, value: Value) -> Vec<Word> {
    if matches!(layout.ty(value.get()).kind, LayoutKind::Scalar { .. }) {
        vec![Word::Scalar(value)]
    } else {
        (0..layout.ty(value.get()).words)
            .map(|i| Word::Field(value, i))
            .collect()
    }
}
fn check_width(layout: &Layout, output: Value, count: usize) -> Result<(), NativeCompileError> {
    if layout.ty(output.get()).words != count {
        return Err(backend(
            "compact semantic result width differs from its source recipe",
        ));
    }
    Ok(())
}
pub(in crate::native_artifact) fn derive(
    plan: &Plan,
    layout: &Layout,
    site: usize,
) -> Result<Recipe, NativeCompileError> {
    let recipe = match plan.blocks()[site].action() {
        Action::Scalar(Scalar::Copy { source, output }) => {
            check_width(layout, *output, layout.ty(source.get()).words)?;
            Recipe::Aggregate(Aggregate::Copy {
                source: *source,
                output: *output,
            })
        }
        Action::LibraryCall {
            template,
            operands,
            output,
        } => match template.primitive() {
            Primitive::MatrixRequireFinite => {
                let [source] = operands.as_ref() else {
                    return Err(backend("compact finite check requires one matrix"));
                };
                // The native template certifies the same F64 schema on both
                // edges. Compact projections may have an inline layout instead.
                let ty = layout.ty(source.get());
                if ty != layout.ty(output.get()) || !ty.element().is_ok_and(|element| {
                    matches!(element.kind, LayoutKind::Scalar { bytes: 8, float: true, .. })
                }) {
                    return Ok(Recipe::Pending(Primitive::MatrixRequireFinite));
                }
                Recipe::RequireFiniteMatrix { source: *source, output: *output }
            }
            operation @ (Primitive::StringEqual | Primitive::StringNotEqual) => {
                if operands.len() != 2
                    || operands
                        .iter()
                        .any(|v| !matches!(layout.ty(v.get()).kind, LayoutKind::Utf8))
                {
                    return Err(backend("native String comparison requires two UTF8 spans"));
                }
                check_width(layout, *output, 1)?;
                Recipe::StringEqual {
                    source: operands[0],
                    offset: 0,
                    peer: operands[1],
                    guards: Box::new([]),
                    negate: operation == Primitive::StringNotEqual,
                    output: *output,
                }
            }
            Primitive::CompositePack(arity) => {
                let fields = layout.ty(output.get()).fields()?;
                // Fixed tables pack scalar arguments one column at a time.
                // Only their column products add a level of nesting.
                if matches!(
                    template.output().body(),
                    mech_core::SchemaBody::Table { .. }
                ) {
                    let mut values = operands.iter();
                    let mut result = Vec::with_capacity(arity);
                    for column in fields {
                        for cell in column.ty.fields()? {
                            let value =
                                *values.next().ok_or_else(|| backend("missing table cell"))?;
                            if cell.ty != *layout.ty(value.get()) {
                                return Err(backend("compact table cell type mismatch"));
                            }
                            result.extend(words(layout, value));
                        }
                    }
                    if values.next().is_some() || arity != operands.len() {
                        return Err(backend("compact table arity mismatch"));
                    }
                    check_width(layout, *output, result.len())?;
                    return Ok(Recipe::Aggregate(Aggregate::Pack {
                        output: *output,
                        words: result.into(),
                    }));
                }
                if arity != fields.len() || arity != operands.len() {
                    return Err(backend("compact product source arity mismatch"));
                }
                let mut result = vec![];
                for (field, value) in fields.iter().zip(operands) {
                    if field.ty.words != layout.ty(value.get()).words {
                        return Err(backend("compact product field width mismatch"));
                    }
                    result.extend(words(layout, *value));
                }
                check_width(layout, *output, result.len())?;
                Recipe::Aggregate(Aggregate::Pack {
                    output: *output,
                    words: result.into(),
                })
            }
            Primitive::RecordFieldAccess => {
                if operands.len() != 2 {
                    return Err(backend("compact record selector arity differs"));
                }
                let field = selected_field(plan, operands[1], layout.ty(operands[0].get()))?;
                check_width(layout, *output, field.ty.words)?;
                Recipe::Aggregate(Aggregate::Project {
                    source: operands[0],
                    offset: field.offset,
                    guards: Box::new([]),
                    output: *output,
                })
            }
            Primitive::EnumPack => {
                if operands.len() != 2 {
                    return Err(backend("compact enum source arity differs"));
                }
                let ordinal = plan
                    .constants()
                    .iter()
                    .find_map(|c| {
                        if c.value() == operands[0] {
                            if let ValueData::Index(n) = c.constant().data() {
                                n.checked_sub(1).and_then(|n| usize::try_from(n).ok())
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .ok_or_else(|| backend("compact enum requires an exact source ordinal"))?;
                let ty = layout.ty(output.get());
                let LayoutKind::Tagged(variants) = &ty.kind else {
                    return Err(backend("compact enum source lacks a tagged result"));
                };
                let variant = variants
                    .get(ordinal)
                    .ok_or_else(|| backend("compact enum ordinal outside variants"))?;
                let payload = variant
                    .ty
                    .as_ref()
                    .ok_or_else(|| backend("compact enum pack requires its actual payload"))?;
                let inputs = words(layout, operands[1]);
                if inputs.len() != payload.words {
                    return Err(backend("compact enum payload width mismatch"));
                }
                let mut result = vec![Word::Constant(0); ty.words];
                result[0] = Word::Constant(ordinal as u64);
                result[variant.offset..variant.offset + payload.words].copy_from_slice(&inputs);
                Recipe::Aggregate(Aggregate::Pack {
                    output: *output,
                    words: result.into(),
                })
            }
            Primitive::SequenceLength => {
                if operands.len() != 1 {
                    return Err(backend("compact length source arity differs"));
                }
                // String length counts Unicode graphemes, rather than bytes.
                // Keep that separate lowering gap explicit until its complete
                // Unicode state machine is compiled natively.
                if matches!(layout.ty(operands[0].get()).kind, LayoutKind::Utf8) {
                    return Ok(Recipe::Pending(Primitive::SequenceLength));
                }
                layout.ty(operands[0].get()).element()?;
                Recipe::Length {
                    source: operands[0],
                    output: *output,
                }
            }
            primitive @ (Primitive::MatrixScalarAccess | Primitive::MatrixCellAccess) => {
                let cell = primitive == Primitive::MatrixCellAccess;
                if operands.len() != 2 + usize::from(cell) {
                    return Err(backend("compact scalar access source arity differs"));
                }
                if let LayoutKind::Product(fields) = &layout.ty(operands[0].get()).kind {
                    let index = |value: Value| {
                        plan.constants()
                            .iter()
                            .find(|c| c.value() == value)
                            .and_then(|c| {
                                mech_core::canonical_positional_ordinal(c.constant().data()).ok()
                            })
                            .and_then(|n| usize::try_from(n).ok())
                            .and_then(|n| n.checked_sub(1))
                            .ok_or_else(|| {
                                backend("compact inline column requires a constant selector")
                            })
                    };
                    if cell && index(operands[2])? != 0 {
                        return Err(backend("compact column selector outside matrix"));
                    }
                    let field = fields
                        .get(index(operands[1])?)
                        .ok_or_else(|| backend("compact selector outside column"))?;
                    check_width(layout, *output, field.ty.words)?;
                    return Ok(Recipe::Aggregate(Aggregate::Project {
                        source: operands[0],
                        offset: field.offset,
                        guards: Box::new([]),
                        output: *output,
                    }));
                }
                let element = layout.ty(operands[0].get()).element()?;
                check_width(layout, *output, element.words)?;
                if cell && operands[1..].iter().any(|selector| {
                    !matches!(layout.ty(selector.get()).kind, LayoutKind::Scalar { float: false, .. })
                }) {
                    return Ok(Recipe::Pending(primitive));
                }
                Recipe::Read {
                    source: operands[0],
                    index: operands[1],
                    column: operands.get(2).copied(),
                    output: *output,
                }
            }
            operation @ (Primitive::MapNew
            | Primitive::MapInsert
            | Primitive::MapContainsKey
            | Primitive::MapKeyAccess
            | Primitive::StringHistogram
            | Primitive::StringMapKeys
            | Primitive::StringMapValues) => Recipe::Buffer {
                operation,
                operands: operands.clone(),
                output: *output,
            },
            operation @ (Primitive::SequenceWithCapacity
            | Primitive::SequenceReserve
            | Primitive::SequenceAppend
            | Primitive::SequenceAppendLeBytes
            | Primitive::SequenceAppendSublist
            | Primitive::SequenceClear
            | Primitive::MatrixIndexedReplace
            | Primitive::MatrixCellReplace
            | Primitive::MatrixHorizontal(1..=2)
            | Primitive::MatrixConversion) => Recipe::Buffer {
                operation,
                operands: operands.clone(),
                output: *output,
            },
            operation @ Primitive::MatrixHorizontal(3..)
                if layout.ty(output.get()).element().is_ok_and(|element| {
                    operands
                        .iter()
                        .all(|value| layout.ty(value.get()).as_ref() == element.as_ref())
                }) =>
            {
                Recipe::Buffer {
                    operation,
                    operands: operands.clone(),
                    output: *output,
                }
            }
            primitive @ (Primitive::F64Power | Primitive::F64Math(_))
                if operands.iter().chain(core::iter::once(output)).all(|value| {
                    matches!(
                        layout.ty(value.get()).kind,
                        LayoutKind::Scalar { bytes: 8, float: true, .. }
                    )
                }) =>
            {
                let operation = match primitive {
                    Primitive::F64Power => NativeF64Math::Power,
                    Primitive::F64Math(operation) => operation,
                    _ => unreachable!(),
                };
                if operands.len() != operation.arity() {
                    return Err(backend("compact scalar math source arity differs"));
                }
                Recipe::F64Math {
                    operation,
                    operands: operands.clone(),
                    output: *output,
                }
            }
            primitive => match super::numeric_matrices::Operation::derive(template) {
                Some(operation) => Recipe::Numeric {
                    operation,
                    operands: operands.clone(),
                    output: *output,
                },
                None => Recipe::Pending(primitive),
            },
        },
        Action::Structural {
            source,
            path,
            observation,
            output,
        } => {
            let mut ty: &Type = layout.ty(source.get());
            let mut offset = 0;
            let mut guards = vec![];
            for step in path {
                match *step {
                    Step::OptionPayload {} => return Err(backend("optional payload requires a managed value")),
                    Step::TupleItem { ordinal } => {
                        let field = ty
                            .fields()?
                            .get(ordinal as usize)
                            .ok_or_else(|| backend("compact tuple projection is outside fields"))?;
                        offset += field.offset;
                        ty = &field.ty;
                    }
                    Step::EnumPayload { ordinal } => {
                        let LayoutKind::Tagged(variants) = &ty.kind else {
                            return Err(backend("compact enum projection lacks tagged input"));
                        };
                        let variant = variants.get(ordinal as usize).ok_or_else(|| {
                            backend("compact payload projection is outside variants")
                        })?;
                        guards.push((offset, ordinal));
                        offset += variant.offset;
                        ty = variant
                            .ty
                            .as_deref()
                            .ok_or_else(|| backend("compact selected enum payload is absent"))?;
                    }
                }
            }
            match observation {
                Observation::OptionPresent => return Err(backend("optional presence requires a managed value")),
                Observation::SequenceLength { .. } | Observation::SequenceElement { .. } => {
                    return Err(backend("array patterns require a managed value"));
                }
                Observation::EnumOrdinal { ordinal } => {
                    if !matches!(ty.kind, LayoutKind::Tagged(_)) {
                        return Err(backend("compact enum observation requires tag"));
                    }
                    Recipe::Aggregate(Aggregate::Observe {
                        source: *source,
                        offset,
                        ordinal: Some(*ordinal),
                        guards: guards.into(),
                        output: *output,
                    })
                }
                Observation::U64 | Observation::CanonicalValue => {
                    check_width(layout, *output, ty.words)?;
                    Recipe::Aggregate(Aggregate::Project {
                        source: *source,
                        offset,
                        guards: guards.into(),
                        output: *output,
                    })
                }
                Observation::StringEqual { peer } => {
                    if !matches!(ty.kind, LayoutKind::Utf8)
                        || !matches!(layout.ty(peer.get()).kind, LayoutKind::Utf8)
                    {
                        return Err(backend("native String observation requires UTF8 spans"));
                    }
                    check_width(layout, *output, 1)?;
                    Recipe::StringEqual {
                        source: *source,
                        offset,
                        peer: *peer,
                        guards: guards.into(),
                        negate: false,
                        output: *output,
                    }
                }
            }
        }
        _ => Recipe::None,
    };
    Ok(recipe)
}
