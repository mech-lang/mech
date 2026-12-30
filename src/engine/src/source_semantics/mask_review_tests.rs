use super::*;

use mech_syntax::document::{ParseConfig, TextSnapshot};

fn parse<T: AstNode>(source: &str) -> T {
    fn find<T: AstNode>(node: SyntaxNode) -> Option<T> {
        T::cast(node.clone()).or_else(|| node.children().find_map(find::<T>))
    }
    let parsed = mech_syntax::document::parse_canonical_document(
        TextSnapshot::new(DocumentId(0x54b), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{source}");
    assert_eq!(
        parsed.syntax().range().end.0 as usize,
        source.len(),
        "{source}"
    );
    let syntax = find::<T>(parsed.syntax()).unwrap();
    assert_eq!(syntax.syntax().range(), parsed.source.full_range());
    syntax
}

use super::review_tests::selected;

#[cfg(feature = "resident-artifact")]
#[test]
fn literal_masks_execute_true_cardinality_in_linear_and_rectangle_selection() {
    use crate::resident::{ActivationFacts, activate};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ValueData};
    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for (definition, expression, expected) in [
        ("a := [1u8 2u8]", "a[[true false]]", vec![1.0]),
        ("a := [1 2]", "a[[true false]]", vec![1.0]),
        ("a := [1 2]", "a[[false false]]", vec![]),
        ("a := [1 2; 3 4]", "a[[false true],:]", vec![3.0, 4.0]),
        ("a := [1 2; 3 4]", "a[[false false],:]", vec![]),
        ("a := [1 2; 3 4]", "a[:,[false false]]", vec![]),
        ("a := [1 2; 3 4]", "a[[false false],[true false]]", vec![]),
        ("a := [1 2; 3 4]", "a[:,[true false]]", vec![1.0, 3.0]),
        ("a := [1 2; 3 4]", "a[[false true],[true false]]", vec![3.0]),
        (
            "a := [1u8 2u8; 3u8 4u8]",
            "a[[false true],[true false]]",
            vec![3.0],
        ),
    ] {
        let compiled = selected(definition, expression);
        let artifact = compiled.compile_artifact().unwrap();
        let mut instance = activate(
            ReactiveInstanceId::new(0x54b, 0),
            &artifact,
            &catalog,
            &ActivationFacts::default(),
        )
        .unwrap_or_else(|error| panic!("{definition}; {expression}: {error:?}"));
        instance
            .turn(&[])
            .unwrap_or_else(|error| panic!("{expression}: {error:?}"));
        let value = instance.copied_output(0).unwrap();
        let ValueData::Matrix(matrix) = value.data() else {
            panic!("{expression}: {:?}", value.data())
        };
        let actual = match matrix.elements() {
            mech_core::snapshot::SequenceView::F64(values) => values
                .iter()
                .map(|value| value.to_f64())
                .collect::<Vec<_>>(),
            mech_core::snapshot::SequenceView::U8(values) => values
                .iter()
                .map(|value| f64::from(*value))
                .collect::<Vec<_>>(),
            other => panic!("unexpected matrix representation {other:?}"),
        };
        assert_eq!(actual, expected, "{expression}");
    }
}

#[test]
fn a_constant_mask_proves_the_population_in_the_graph_schema() {
    let expression: ExpressionSyntax = parse("a");
    let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(expression.syntax()));
    let schema = SchemaBody::Matrix {
        element: Box::new(SchemaBody::Bool),
        dimensions: Box::new([DimensionExpr::Constant(1), DimensionExpr::Constant(2)]),
    };
    for (flag, width) in [(false, 0), (true, 1)] {
        let mask = builder.constant_exact(
            schema.clone(),
            ValueDataDraft::Matrix(Box::new([
                ValueDataDraft::Bool(false),
                ValueDataDraft::Bool(flag),
            ])),
        );
        let edge = builder
            .select_values(mask, vec![None, Some(mask)], expression.syntax())
            .unwrap();
        let output = builder.schema_draft_of(edge).unwrap();
        assert!(output.dimension_parameters.is_empty());
        assert!(matches!(&output.body, SchemaBody::Matrix { dimensions, .. }
            if dimensions.as_ref() == [DimensionExpr::Constant(1), DimensionExpr::Constant(width)]));
    }
}

#[test]
fn logical_selection_schema_tracks_population_instead_of_mask_length() {
    let compiled = selected("a := [1 2]", "a[[true false]]");
    let schema = compiled
        .schemas()
        .get(compiled.program().outputs[0].schema)
        .unwrap();
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = schema.body()
    else {
        panic!()
    };
    assert_eq!(
        element.as_ref(),
        &SchemaBody::FloatingPoint(FloatWidth::W64)
    );
    assert!(matches!(dimensions[0], DimensionExpr::Parameter(_)));
    assert_eq!(dimensions[1], DimensionExpr::Constant(1));
    assert_eq!(schema.dimension_parameters().len(), 1);
    for count in 0..=2 {
        schema.instantiate_shape(Box::new([count])).unwrap();
    }
    assert!(schema.instantiate_shape(Box::new([3])).is_err());
}

#[cfg(feature = "resident-artifact")]
#[test]
fn live_masks_revalidate_population_and_preserve_outputs_after_rejection() {
    use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef, ValueData};
    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    for definition in ["a := [1 2]", "a := [1u8 2u8]"] {
        let compiled = selected(definition, "a[mask<[bool]:1,2>]");
        let artifact = compiled.compile_artifact().unwrap();
        assert!(
            activate(
                ReactiveInstanceId::new(0x54c, 0),
                &artifact,
                &catalog,
                &ActivationFacts::default()
            )
            .is_err()
        );
        let mut facts = ActivationFacts::default();
        for slot in artifact.slots() {
            let schema = artifact.schemas().get(slot.schema).unwrap();
            if !schema.dimension_parameters().is_empty() {
                assert_eq!(schema.dimension_parameters().len(), 1);
                facts
                    .slot_shapes
                    .insert(slot.slot, schema.instantiate_shape(Box::new([1])).unwrap());
            }
        }
        let mut instance = activate(
            ReactiveInstanceId::new(0x54c, 0),
            &artifact,
            &catalog,
            &facts,
        )
        .unwrap();
        for (mask, expected) in [([1u8, 0], 1.0), ([0, 1], 2.0)] {
            let inputs = [CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Bool(&mask),
            }];
            instance.turn(&inputs).unwrap();
            let value = instance.copied_output(0).unwrap();
            let ValueData::Matrix(matrix) = value.data() else {
                panic!()
            };
            match matrix.elements() {
                mech_core::snapshot::SequenceView::F64(values) => {
                    assert_eq!(values[0].to_f64(), expected)
                }
                mech_core::snapshot::SequenceView::U8(values) => {
                    assert_eq!(f64::from(values[0]), expected)
                }
                _ => panic!(),
            }
        }
        let previous = instance.copied_output(0).unwrap();
        for mask in [[1u8, 1], [0, 0], [2, 0]] {
            let inputs = [CapturedSignalInput {
                slot: instance.plan.inputs[0].slot,
                value: ResidentValueRef::Bool(&mask),
            }];
            assert!(instance.turn(&inputs).is_err(), "{definition}: {mask:?}");
            assert!(
                previous
                    .language_eq(
                        artifact.schemas(),
                        &instance.copied_output(0).unwrap(),
                        artifact.schemas()
                    )
                    .unwrap()
            );
        }
        let mask = [1u8, 0];
        let inputs = [CapturedSignalInput {
            slot: instance.plan.inputs[0].slot,
            value: ResidentValueRef::Bool(&mask),
        }];
        instance.turn(&inputs).unwrap();
    }
}

#[cfg(feature = "resident-artifact")]
#[test]
fn rectangle_masks_validate_each_axis_even_when_total_cardinality_is_unchanged() {
    use crate::resident::{ActivationFacts, CapturedSignalInput, activate};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId, ResidentValueRef};
    let compiled = selected("a := [1 2; 3 4]", "a[rows<[bool]:1,2>,columns<[bool]:1,2>]");
    let artifact = compiled.compile_artifact().unwrap();
    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let mut facts = ActivationFacts::default();
    for slot in artifact.slots() {
        let schema = artifact.schemas().get(slot.schema).unwrap();
        if !schema.dimension_parameters().is_empty() {
            assert_eq!(schema.dimension_parameters().len(), 2);
            facts.slot_shapes.insert(
                slot.slot,
                schema.instantiate_shape(Box::new([1, 2])).unwrap(),
            );
        }
    }
    let mut instance = activate(
        ReactiveInstanceId::new(0x54d, 0),
        &artifact,
        &catalog,
        &facts,
    )
    .unwrap();
    let captured = |instance: &crate::resident::ReactiveInstance,
                    rows: &'static [u8],
                    columns: &'static [u8]| {
        instance
            .plan
            .inputs
            .iter()
            .map(|input| CapturedSignalInput {
                slot: input.slot,
                value: ResidentValueRef::Bool(
                    if artifact
                        .inputs()
                        .iter()
                        .find(|declaration| declaration.slot == input.artifact_slot)
                        .unwrap()
                        .name
                        == crate::encode_source_input_name("rows")
                    {
                        rows
                    } else {
                        columns
                    },
                ),
            })
            .collect::<Vec<_>>()
    };
    instance
        .turn(&captured(&instance, &[1, 0], &[1, 1]))
        .unwrap();
    let previous = instance.copied_output(0).unwrap();
    assert!(
        instance
            .turn(&captured(&instance, &[1, 1], &[1, 0]))
            .is_err()
    );
    assert!(
        previous
            .language_eq(
                artifact.schemas(),
                &instance.copied_output(0).unwrap(),
                artifact.schemas()
            )
            .unwrap()
    );
}

#[cfg(feature = "resident-artifact")]
#[test]
fn masks_must_cover_the_selected_source_axis() {
    use crate::resident::{ActivationFacts, activate};
    use mech_core::{FunctionCatalogBuilder, ReactiveInstanceId};
    let mut catalog = FunctionCatalogBuilder::new();
    crate::install_intrinsic_resident(&mut catalog).unwrap();
    let catalog = catalog.build().unwrap();
    let one = &[true][..];
    let all = &[][..];
    for (expression, selectors) in [
        ("a[[true]]", &[one][..]),
        ("a[[true true]]", &[&[true, true][..]][..]),
        ("a[[true false true]]", &[&[true, false, true][..]][..]),
        ("a[[true],:]", &[one, all][..]),
        ("a[:,[true]]", &[all, one][..]),
        ("a[[true],[true false]]", &[one, &[true, false]][..]),
    ] {
        let source = format!("a := [1 2; 3 4]\n{expression}");
        let error = CanonicalSourceFrontend
            .compile(&parse::<DocumentSyntax>(&source))
            .err()
            .expect("the checker knows both extents");
        assert!(
            error.message.contains("mask length differs"),
            "{source}: {error}"
        );

        // Exercise activation independently with a malformed artifact even
        // though the source compiler now rejects the mismatched axes.
        let expression_node: ExpressionSyntax = parse(expression);
        let syntax = expression_node.syntax();
        let mut builder = SemanticBuilder::new(SourceSemanticAnchor::for_node(syntax));
        let matrix = |width, height| SchemaBody::Matrix {
            element: Box::new(SchemaBody::Bool),
            dimensions: Box::new([
                DimensionExpr::Constant(height),
                DimensionExpr::Constant(width),
            ]),
        };
        let base = builder.constant_exact(
            matrix(2, 2),
            ValueDataDraft::Matrix(vec![ValueDataDraft::Bool(false); 4].into_boxed_slice()),
        );
        let masks = selectors
            .iter()
            .map(|flags| {
                (!flags.is_empty()).then(|| {
                    builder.constant_exact(
                        matrix(flags.len() as u64, 1),
                        ValueDataDraft::Matrix(
                            flags.iter().copied().map(ValueDataDraft::Bool).collect(),
                        ),
                    )
                })
            })
            .collect();
        let edge = builder.select_values(base, masks, syntax).unwrap();
        builder.publish("result", None, edge, syntax);
        let artifact = builder.finish().unwrap().compile_artifact().unwrap();
        assert!(
            activate(
                ReactiveInstanceId::new(0x54e, 0),
                &artifact,
                &catalog,
                &ActivationFacts::default()
            )
            .is_err(),
            "{expression}"
        );
    }
}
