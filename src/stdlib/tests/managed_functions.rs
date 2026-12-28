#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
use mech_core::{ExecutionTarget, ImplementationMemoryClass, OperationId, RuntimeBindingSelector};

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
#[test]
fn maintained_catalog_has_no_open_or_unclassified_memory_implementation() {
    let catalog = mech_stdlib::source_catalog();
    assert_ne!(catalog.runtime_entries().len(), 0);
    for entry in catalog.runtime_entries() {
        match entry.implementation_memory_class() {
            ImplementationMemoryClass::NoAdditionalScratch
            | ImplementationMemoryClass::CloneInput { .. }
            | ImplementationMemoryClass::CanonicalCloneInput { .. }
            | ImplementationMemoryClass::AbiContiguousBridge { .. }
            | ImplementationMemoryClass::ExternalMarshalling
            | ImplementationMemoryClass::MatrixSolve
            | ImplementationMemoryClass::CanonicalFinalize
            | ImplementationMemoryClass::PackedMatrixFinalize
            | ImplementationMemoryClass::PackedStringMatrixOrCanonicalFinalize
            | ImplementationMemoryClass::PackedUnsignedMatrixUpdateOrCanonicalFinalize
            | ImplementationMemoryClass::CanonicalSortUnique => {}
        }
    }
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
fn is_managed_text_operation(name: &str) -> bool {
    matches!(
        name,
        "number/parse-u64"
            | "number/format"
            | "number/format-radix"
            | "sequence/length"
            | "text/lines"
            | "text/join"
            | "text/split"
            | "text/split-once"
            | "text/replace"
            | "text/byte-length"
    )
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
fn is_word_operation(name: &str) -> bool {
    matches!(
        name,
        "bits/and"
            | "bits/or"
            | "bits/xor"
            | "bits/not"
            | "bits/shift-left-wrap"
            | "bits/shift-right-wrap"
            | "bits/leading-zeros"
            | "bits/trailing-zeros"
            | "bits/count-ones"
            | "bits/wrapping-add"
            | "bits/wrapping-sub"
            | "bits/wrapping-mul"
    )
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
fn managed_runtime_family(entry: &mech_core::RuntimeFunctionEntry) -> Option<&'static str> {
    use mech_core::{
        FunctionMatrixElement, FunctionMatrixStoragePattern, FunctionValueRepresentation,
    };

    let name = entry.name.as_str();
    if is_word_operation(name) || name == "stats/sum" {
        return Some("F01");
    }
    if name.starts_with("Access")
        || name.starts_with("RecordAccess")
        || name.starts_with("TableAccess")
        || name.starts_with("TupleAccess")
        || name == "access/index"
    {
        return Some("F04");
    }
    if name.starts_with("Assign")
        || name.starts_with("Set") && name.as_bytes().get(3).is_some_and(u8::is_ascii_digit)
    {
        return Some("F05");
    }
    if name.starts_with("AddAssign")
        || name.starts_with("SubAssign")
        || name.starts_with("MulAssign")
        || name.starts_with("DivAssign")
        || name.starts_with("Dot")
        || name.starts_with("MatMul")
        || name.starts_with("MatrixSolve")
    {
        return Some("F02");
    }
    if name.starts_with("Transpose") {
        return match entry.signature().output {
            FunctionValueRepresentation::Matrix {
                element: FunctionMatrixElement::String,
                storage: FunctionMatrixStoragePattern::Exact(_),
            } => Some("F03"),
            _ => Some("F02"),
        };
    }
    if name.starts_with("Concat")
        || name.starts_with("NumberFormat")
        || is_managed_text_operation(name)
    {
        return Some("F03");
    }
    if name.starts_with("HorizontalConcatenate")
        || name.starts_with("VerticalConcatenate")
        || name.starts_with("Set")
        || name.starts_with("Table")
        || matches!(
            name,
            "set/define"
                | "set/comprehension"
                | "map/new"
                | "map/insert"
                | "map/contains-key"
                | "map/histogram"
                | "map/keys"
                | "map/values"
                | "sequence/sort-indices"
                | "SequenceValueSortIndices"
                | "table/sort-indices"
                | "matrix/comprehension"
                | "matrix/horzcat"
                | "matrix/vertcat"
        )
    {
        return Some("F06");
    }
    if name.starts_with("Convert") || name.starts_with("convert/") {
        return Some("F07");
    }
    if name.starts_with("VariableDefine") || name == "integrity/constraint" {
        return Some("F09");
    }
    if [
        "Add",
        "And",
        "Atan",
        "Atom",
        "Copysign",
        "Div",
        "Fdim",
        "Fmod",
        "EQ",
        "GT",
        "Jn",
        "LT",
        "Math",
        "Max",
        "Min",
        "Mod",
        "Mul",
        "NChooseK",
        "NEQ",
        "Negate",
        "Nextafter",
        "Not",
        "Or",
        "Pow",
        "Range",
        "Remainder",
        "Stats",
        "Sub",
        "Xor",
        "Yn",
        "compare/",
    ]
    .iter()
    .any(|prefix| name.starts_with(prefix))
    {
        return Some("F01");
    }
    None
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
fn managed_source_family(name: &str, intrinsic: bool) -> Option<&'static str> {
    if is_word_operation(name) {
        return Some("F01");
    }
    if intrinsic {
        return if name.starts_with("access/") {
            Some("F04")
        } else if name.starts_with("assign") || name.ends_with("-assign") {
            Some("F05")
        } else if name.starts_with("convert/") {
            Some("F07")
        } else if name == "var/define" {
            Some("F09")
        } else {
            None
        };
    }
    if name.starts_with("string/") || is_managed_text_operation(name) {
        Some("F03")
    } else if name.starts_with("table/")
        || name.starts_with("set/")
        || matches!(
            name,
            "matrix/comprehension"
                | "matrix/horzcat"
                | "matrix/vertcat"
                | "map/new"
                | "map/insert"
                | "map/contains-key"
                | "map/histogram"
                | "map/keys"
                | "map/values"
                | "sequence/sort-indices"
        )
    {
        Some("F06")
    } else if matches!(
        name,
        "matrix/transpose" | "matrix/matmul" | "matrix/dot" | "matrix/solve"
    ) || name.starts_with("math/add-assign")
        || name.starts_with("math/sub-assign")
        || name.starts_with("math/mul-assign")
        || name.starts_with("math/div-assign")
    {
        Some("F02")
    } else if name.starts_with("math/")
        || name.starts_with("logic/")
        || name.starts_with("compare/")
        || name.starts_with("range/")
        || name.starts_with("stats/")
        || name.starts_with("combinatorics/")
    {
        Some("F01")
    } else {
        None
    }
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
#[test]
fn catalog_inventory_is_classified_into_managed_implementation_families() {
    let catalog = mech_stdlib::source_catalog();
    let mut family_counts = std::collections::BTreeMap::<&str, usize>::new();
    let mut unclassified = Vec::new();
    for entry in catalog.runtime_entries() {
        if let Some(family) = managed_runtime_family(entry) {
            *family_counts.entry(family).or_default() += 1;
        } else {
            unclassified.push(format!("runtime {} {:?}", entry.name, entry.signature()));
        }
    }
    for entry in catalog.specializer_entries() {
        if let Some(family) = managed_source_family(&entry.operation.canonical_name, false) {
            *family_counts.entry(family).or_default() += 1;
        } else {
            unclassified.push(format!("source {}", entry.operation.canonical_name));
        }
    }
    for entry in catalog.intrinsic_specializer_entries() {
        if let Some(family) = managed_source_family(&entry.operation.canonical_name, true) {
            *family_counts.entry(family).or_default() += 1;
        } else {
            unclassified.push(format!("intrinsic {}", entry.operation.canonical_name));
        }
    }
    assert_eq!(
        catalog.runtime_entries().len(),
        catalog.runtime_execution_capabilities().len(),
        "every concrete runtime registration must expose one target capability record",
    );
    assert!(
        unclassified.is_empty(),
        "unclassified maintained managed registrations:\n{}",
        unclassified.join("\n"),
    );
    for family in ["F01", "F02", "F03", "F04", "F05", "F06", "F07", "F09"] {
        assert!(
            family_counts.get(family).copied().unwrap_or_default() > 0,
            "catalog profile has no classified {family} registration",
        );
    }
    eprintln!(
        "Managed catalog coverage: runtime={} capabilities={} specializers={} intrinsics={} families={family_counts:?}",
        catalog.runtime_entries().len(),
        catalog.runtime_execution_capabilities().len(),
        catalog.specializer_entries().len(),
        catalog.intrinsic_specializer_entries().len(),
    );
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
#[test]
fn scratch_owning_families_never_fall_back_to_an_open_memory_class() {
    let catalog = mech_stdlib::source_catalog();
    for (operation, expected) in [
        ("matrix/solve", ImplementationMemoryClass::MatrixSolve),
        ("set/union", ImplementationMemoryClass::CanonicalSortUnique),
        (
            "map/histogram",
            ImplementationMemoryClass::CanonicalSortUnique,
        ),
        (
            "set/intersection",
            ImplementationMemoryClass::CanonicalSortUnique,
        ),
        (
            "set/difference",
            ImplementationMemoryClass::CanonicalSortUnique,
        ),
    ] {
        let entries = catalog
            .runtime_entries_for_binding(
                RuntimeBindingSelector::Operation(OperationId::from_name(operation)),
                ExecutionTarget::DirectRuntime,
            )
            .collect::<Vec<_>>();
        assert!(!entries.is_empty(), "missing {operation}");
        assert!(
            entries
                .iter()
                .all(|entry| entry.implementation_memory_class() == expected),
            "{operation} has a non-managed scratch declaration"
        );
    }
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
#[test]
fn ordinary_map_additions_have_exact_aggregate_families_and_memory_classes() {
    let catalog = mech_stdlib::source_catalog();
    let expected = [
        (
            "map/histogram",
            0x0089_e5df_42d1_3de4,
            ImplementationMemoryClass::CanonicalSortUnique,
        ),
        (
            "map/keys",
            0x0054_5bda_103a_f406,
            ImplementationMemoryClass::CanonicalFinalize,
        ),
        (
            "map/values",
            0x009a_fda2_41ea_5663,
            ImplementationMemoryClass::CanonicalFinalize,
        ),
    ];
    for (name, id, memory) in expected {
        let operation = OperationId::from_name(name);
        assert_eq!(operation.raw(), id);
        let entries = catalog
            .runtime_entries_for_binding(
                RuntimeBindingSelector::Operation(operation),
                ExecutionTarget::DirectRuntime,
            )
            .collect::<Vec<_>>();
        let [entry] = entries.as_slice() else {
            panic!("expected exactly one map factory for {name}")
        };
        assert_eq!(entry.name, name);
        assert_eq!(entry.id.raw(), id);
        assert_eq!(managed_runtime_family(entry), Some("F06"));
        assert_eq!(managed_source_family(name, false), Some("F06"));
        assert_eq!(entry.implementation_memory_class(), memory);
        let export = catalog
            .module_export("map", name.split_once('/').unwrap().1)
            .unwrap();
        assert_eq!(export.exposure, mech_core::FunctionExposure::ModuleOnly);
        assert_eq!(catalog.exports_for_operation(operation).len(), 1);
    }
    assert_eq!(catalog.module_exports("map").len(), 6);
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
#[test]
fn text_and_radix_signatures_agree_with_both_classifiers() {
    use mech_core::{
        FunctionValueRepresentation::{AnyValue as V, String as Text},
        RuntimeFunctionSignature as S,
    };
    let catalog = mech_stdlib::source_catalog();
    for (name, signature) in [
        ("text/split", S::unary(V, V)),
        ("text/split-once", S::binary(V, V, V)),
        ("text/replace", S::ternary(V, V, V, V)),
        ("text/byte-length", S::unary(V, Text)),
        ("number/format-radix", S::binary(V, V, V)),
    ] {
        let entry = catalog.runtime_entries().find(|e| e.name == name).unwrap();
        assert_eq!(entry.signature(), signature, "{name}");
        assert_eq!(managed_source_family(name, false), Some("F03"));
        assert_eq!(managed_runtime_family(entry), Some("F03"));
    }
    assert_eq!(managed_source_family("text/future-operation", false), None);
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
#[test]
fn ordinary_sort_sum_text_and_word_additions_have_exact_families_and_memory_classes() {
    assert_eq!(managed_source_family("bits/future-operation", false), None);
    let catalog = mech_stdlib::source_catalog();
    for (name, factory, family, arity) in [
        ("sequence/sort-indices", "sequence/sort-indices", "F06", 4),
        (
            "sequence/sort-indices",
            "SequenceValueSortIndices",
            "F06",
            2,
        ),
        ("table/sort-indices", "table/sort-indices", "F06", 2),
        ("stats/sum", "stats/sum", "F01", 1),
        ("text/lines", "text/lines", "F03", 1),
        ("text/join", "text/join", "F03", 2),
        ("bits/and", "bits/and", "F01", 2),
        ("bits/or", "bits/or", "F01", 2),
        ("bits/xor", "bits/xor", "F01", 2),
        ("bits/not", "bits/not", "F01", 1),
        ("bits/shift-left-wrap", "bits/shift-left-wrap", "F01", 2),
        ("bits/shift-right-wrap", "bits/shift-right-wrap", "F01", 2),
        ("bits/leading-zeros", "bits/leading-zeros", "F01", 1),
        ("bits/trailing-zeros", "bits/trailing-zeros", "F01", 1),
        ("bits/count-ones", "bits/count-ones", "F01", 1),
        ("bits/wrapping-add", "bits/wrapping-add", "F01", 2),
        ("bits/wrapping-sub", "bits/wrapping-sub", "F01", 2),
        ("bits/wrapping-mul", "bits/wrapping-mul", "F01", 2),
    ] {
        let operation = OperationId::from_name(name);
        let entries = catalog
            .runtime_entries_for_binding(
                RuntimeBindingSelector::Operation(operation),
                ExecutionTarget::DirectRuntime,
            )
            .collect::<Vec<_>>();
        let expected_bindings = if name == "sequence/sort-indices" {
            2
        } else {
            1
        };
        assert_eq!(entries.len(), expected_bindings, "{name}");
        let entry = entries
            .into_iter()
            .find(|entry| entry.name == factory)
            .unwrap_or_else(|| panic!("missing ordinary factory {factory} for {name}"));
        use mech_core::{
            FunctionValueRepresentation as Value, RuntimeFunctionId, RuntimeFunctionSignature,
        };
        assert_eq!(entry.id, RuntimeFunctionId::from_name(factory));
        let signature = match arity {
            1 => RuntimeFunctionSignature::unary(Value::AnyValue, Value::AnyValue),
            2 => {
                RuntimeFunctionSignature::binary(Value::AnyValue, Value::AnyValue, Value::AnyValue)
            }
            4 => RuntimeFunctionSignature::quaternary(
                Value::AnyValue,
                Value::AnyValue,
                Value::String,
                Value::AnyValue,
                Value::String,
            ),
            _ => unreachable!(),
        };
        assert_eq!(entry.signature(), signature);
        assert_eq!(managed_runtime_family(entry), Some(family));
        assert_eq!(managed_source_family(name, false), Some(family));
        assert_eq!(
            entry.implementation_memory_class(),
            ImplementationMemoryClass::CanonicalFinalize
        );
        let (module, item) = name.split_once('/').unwrap();
        let export = catalog.module_export(module, item).unwrap();
        assert_eq!(export.exposure, mech_core::FunctionExposure::ModuleOnly);
        let exports = catalog.exports_for_operation(operation);
        let also_in_prelude = matches!(name, "sequence/sort-indices" | "table/sort-indices");
        assert_eq!(exports.len(), 1 + usize::from(also_in_prelude), "{name}");
        assert_eq!(
            exports
                .iter()
                .any(|export| export.exposure == mech_core::FunctionExposure::Prelude),
            also_in_prelude,
            "{name}"
        );
    }
}

#[cfg(any(feature = "standard_compiler", feature = "full_compiler"))]
mod ordinary_managed_execution {
    use mech_core::*;
    #[cfg(any(
        feature = "matrix1",
        feature = "matrix2",
        feature = "matrix3",
        feature = "matrix4",
        feature = "matrix2x3",
        feature = "matrix3x2",
        feature = "row_vector2",
        feature = "row_vector3",
        feature = "row_vector4",
        feature = "vector2",
        feature = "vector3",
        feature = "vector4",
    ))]
    use nalgebra::SMatrix;
    use nalgebra::{DMatrix, DVector, RowDVector};

    struct OversizedCanonicalTemporary {
        output: ValueCell,
    }

    impl MechFunctionImpl for OversizedCanonicalTemporary {
        fn planned_output_footprints(&self) -> MResult<Option<Box<[CurrentMemoryFootprint]>>> {
            Ok(Some(
                vec![self.output.current_memory_footprint()?].into_boxed_slice(),
            ))
        }

        fn solve_managed(
            &self,
            frame: &mut KernelMemoryFrame<'_>,
            _services: &mut dyn MechExecutionServices,
        ) -> MResult<ReactiveSolveStatus> {
            let footprint = self.output.current_memory_footprint()?;
            frame.with_admitted_canonical_output(
                &self.output,
                footprint,
                |_frame, construction| {
                    let oversized = construction
                        .remaining_temporary_bytes()
                        .checked_add(1)
                        .and_then(|bytes| usize::try_from(bytes).ok())
                        .ok_or_else(|| {
                            MechError::new(
                                MemoryPlanError::ArithmeticOverflow {
                                    field: "test canonical temporary bytes",
                                },
                                None,
                            )
                            .with_compiler_loc()
                        })?;
                    let _temporary = construction.try_vec_with_capacity::<u8>(oversized)?;
                    Ok((
                        (),
                        self.output
                            .rebuild_data_draft(ValueDataDraft::String("tiny".to_owned()))?,
                    ))
                },
            )?;
            Ok(ReactiveSolveStatus::Changed)
        }

        fn to_string(&self) -> String {
            "OversizedCanonicalTemporary".to_owned()
        }
    }

    impl MechFunctionCompiler for OversizedCanonicalTemporary {
        fn compile(&self, context: &mut dyn BytecodeCompilerContext) -> MResult<Register> {
            compile_value_cell_register(&self.output, context)
        }
    }

    fn specialize(name: &str, inputs: Vec<ValueCell>) -> SpecializedFunction {
        let catalog = mech_stdlib::source_catalog();
        let entry = catalog.specializer(OperationId::from_name(name)).unwrap();
        let original = inputs
            .iter()
            .map(|input| input.resolved_type().unwrap())
            .collect::<Vec<_>>();
        let SourceTypeAuthority::Schemes(declaration) = &entry.type_authority else {
            panic!("{name} must be selected by its semantic scheme")
        };
        let instantiated = declaration.template.map(|template| {
            FunctionTypeDeclaration::from_schemes(
                instantiate_source_scheme_template(template, &original).unwrap(),
            )
        });
        let declaration = instantiated.as_ref().unwrap_or(declaration);
        let candidates = declaration
            .overloads
            .iter()
            .map(|overload| TypeOverloadCandidate {
                id: u64::from(overload.id),
                scheme: &overload.scheme,
            })
            .collect::<Vec<_>>();
        let resolved = resolve_type_overloads(
            TypeConstraintOrigin::new(name, None),
            &candidates,
            &original,
            None,
        )
        .unwrap();
        let overload_id = u32::try_from(resolved.candidate_ids[0]).unwrap();
        let overload = declaration
            .overloads
            .iter()
            .find(|overload| overload.id == overload_id)
            .unwrap();
        assert!(
            resolved
                .conversions
                .iter()
                .all(|plan| matches!(plan.step, ConversionStep::Identity))
        );
        let operation = entry
            .resolved_operation(inputs.len(), &resolved.outputs)
            .unwrap();
        let resolved = ResolvedCall {
            operation,
            overload_id,
            original_inputs: original.clone().into_boxed_slice(),
            converted_inputs: original.into_boxed_slice(),
            input_conversions: resolved.conversions,
            outputs: resolved.outputs,
            output_schema_rules: overload.output_schema_rules.clone(),
        };
        let invocation = SpecializationInvocation::from_cells(inputs.into_boxed_slice());
        let mut context = SpecializationContext::for_resolved_invocation(
            &invocation,
            Some(&catalog),
            entry.operation.id,
            name,
            resolved,
        )
        .unwrap();
        entry
            .specializer
            .specialize_invocation(&invocation, &mut context)
            .unwrap()
    }

    fn transpose(input: ValueCell) -> SpecializedFunction {
        specialize("matrix/transpose", vec![input])
    }

    fn add(left: ValueCell, right: ValueCell) -> SpecializedFunction {
        specialize("math/add", vec![left, right])
    }

    fn concat(left: ValueCell, right: ValueCell) -> SpecializedFunction {
        specialize("string/concat", vec![left, right])
    }

    fn bind_runtime(name: &str, invocation: FunctionInvocation) -> SpecializedFunction {
        let catalog = mech_stdlib::source_catalog();
        let operation = OperationId::from_name(name);
        let mut candidates = catalog
            .runtime_entries_for_binding(
                RuntimeBindingSelector::Operation(operation),
                ExecutionTarget::DirectRuntime,
            )
            .filter_map(|entry| {
                let parts = entry
                    .bind_resolved_invocation(
                        operation,
                        ExecutionTarget::DirectRuntime,
                        invocation.clone(),
                    )
                    .ok()?;
                Some((
                    parts,
                    entry.id,
                    entry.implementation_memory_class(),
                    entry.operation_contract(operation)?.clone(),
                ))
            })
            .collect::<Vec<_>>();
        assert_eq!(
            candidates.len(),
            1,
            "expected one runtime binding for {name}"
        );
        let (parts, runtime, memory, contract) = candidates.pop().unwrap();
        SpecializedFunction::syntax_directed(
            parts,
            ResolvedOperationDescriptor::from_name(name, contract).unwrap(),
            runtime,
            ExecutionTarget::DirectRuntime,
            memory,
        )
        .unwrap()
    }

    fn matrix_values(cell: &ValueCell) -> (Vec<u64>, Vec<f64>) {
        let value = cell.snapshot().unwrap();
        let ValueData::Matrix(matrix) = value.data() else {
            panic!("expected matrix")
        };
        let snapshot::SequenceView::F64(values) = matrix.elements() else {
            panic!("expected F64")
        };
        (
            value.shape().parameter_values().to_vec(),
            values.iter().map(|value| value.to_f64()).collect(),
        )
    }

    fn scalar_value(cell: &ValueCell) -> f64 {
        let value = cell.snapshot().unwrap();
        let ValueData::F64(value) = value.data() else {
            panic!("expected F64 scalar")
        };
        value.to_f64()
    }

    fn string_value(cell: &ValueCell) -> String {
        let value = cell.snapshot().unwrap();
        let ValueData::String(value) = value.data() else {
            panic!("expected String scalar")
        };
        value.to_string()
    }

    fn string_matrix_values(cell: &ValueCell) -> (Vec<u64>, Vec<String>) {
        let value = cell.snapshot().unwrap();
        let ValueData::Matrix(matrix) = value.data() else {
            panic!("expected String matrix")
        };
        let snapshot::SequenceView::String(values) = matrix.elements() else {
            panic!("expected String matrix elements")
        };
        (
            value.shape().parameter_values().to_vec(),
            values.iter().map(ToString::to_string).collect(),
        )
    }

    fn bool_matrix_values(cell: &ValueCell) -> Vec<bool> {
        let value = cell.snapshot().unwrap();
        let ValueData::Matrix(matrix) = value.data() else {
            panic!("expected Bool matrix")
        };
        let snapshot::SequenceView::Bool(values) = matrix.elements() else {
            panic!("expected Bool matrix elements")
        };
        values.to_vec()
    }

    #[test]
    fn bound_string_matrix_comparisons_preserve_rectangular_coordinates() {
        fn matrix(rows: usize, columns: usize, values: &[&str]) -> ValueCell {
            ValueCell::from_exact(DMatrix::from_row_slice(
                rows,
                columns,
                &values
                    .iter()
                    .map(|value| (*value).to_owned())
                    .collect::<Vec<_>>(),
            ))
            .unwrap()
        }
        fn compare(
            operation: &str,
            rows: usize,
            columns: usize,
            left: ValueCell,
            right: ValueCell,
            expected: &[bool],
        ) {
            let output =
                ValueCell::from_exact(DMatrix::from_element(rows, columns, false)).unwrap();
            bind_runtime(
                operation,
                FunctionInvocation::binary(output.clone(), left, right),
            )
            .instance()
            .solve_result()
            .unwrap();
            assert_eq!(bool_matrix_values(&output), expected);
        }

        compare(
            "compare/eq",
            2,
            3,
            matrix(2, 3, &["a", "b", "c", "d", "e", "f"]),
            matrix(2, 3, &["a", "x", "x", "d", "e", "x"]),
            &[true, false, false, true, true, false],
        );
        compare(
            "compare/lt",
            3,
            2,
            matrix(3, 2, &["a", "z", "c", "m", "y", "f"]),
            matrix(3, 2, &["b", "y", "c", "n", "x", "g"]),
            &[true, false, false, true, false, true],
        );
        compare(
            "compare/eq",
            2,
            3,
            ValueCell::from_exact("a".to_owned()).unwrap(),
            matrix(2, 3, &["a", "b", "a", "c", "a", "d"]),
            &[true, false, true, false, true, false],
        );
        compare(
            "compare/eq",
            2,
            3,
            matrix(2, 3, &["a", "b", "c", "a", "x", "c"]),
            ValueCell::from_exact(RowDVector::from_row_slice(&[
                "a".to_owned(),
                "b".to_owned(),
                "c".to_owned(),
            ]))
            .unwrap(),
            &[true, true, true, true, false, true],
        );
        compare(
            "compare/eq",
            2,
            3,
            matrix(2, 3, &["a", "x", "a", "b", "b", "y"]),
            ValueCell::from_exact(DVector::from_column_slice(&[
                "a".to_owned(),
                "b".to_owned(),
            ]))
            .unwrap(),
            &[true, false, true, true, true, false],
        );
    }

    #[cfg(any(
        feature = "matrix1",
        feature = "matrix2",
        feature = "matrix3",
        feature = "matrix4",
        feature = "matrix2x3",
        feature = "matrix3x2",
        feature = "row_vector2",
        feature = "row_vector3",
        feature = "row_vector4",
        feature = "vector2",
        feature = "vector3",
        feature = "vector4",
    ))]
    fn execute_fixed_add<const ROWS: usize, const COLUMNS: usize>(
        storage: FunctionMatrixRepresentation,
        values: &[f64],
    ) where
        SMatrix<f64, ROWS, COLUMNS>: CanonicalCellBacking,
    {
        let catalog = mech_stdlib::source_catalog();
        let expected = FunctionValueRepresentation::Matrix {
            element: FunctionMatrixElement::F64,
            storage: FunctionMatrixStoragePattern::Exact(storage),
        };
        assert!(
            catalog
                .runtime_entries()
                .any(|entry| entry.signature().output == expected),
            "selected fixed-shape profile did not install an F64 {} runtime entry",
            storage.runtime_name(),
        );

        let session = MemoryDomain::new().unwrap();
        let input = ValueCell::from_exact_in(
            &session,
            SMatrix::<f64, ROWS, COLUMNS>::from_row_slice(values),
        )
        .unwrap();
        let function = add(input.clone(), input);
        function.instance().solve_result().unwrap();
        let (shape, result) = matrix_values(function.output());
        assert_eq!(shape, Vec::<u64>::new());
        assert_eq!(
            result,
            values.iter().map(|value| value * 2.0).collect::<Vec<_>>()
        );
    }

    #[cfg(any(
        feature = "matrix1",
        feature = "matrix2",
        feature = "matrix3",
        feature = "matrix4",
        feature = "matrix2x3",
        feature = "matrix3x2",
        feature = "row_vector2",
        feature = "row_vector3",
        feature = "row_vector4",
        feature = "vector2",
        feature = "vector3",
        feature = "vector4",
    ))]
    #[test]
    fn selected_fixed_shape_profile_installs_and_executes_its_managed_runtime_entry() {
        let mut executed = 0_u32;
        macro_rules! run {
            ($feature:literal, $storage:ident, $rows:literal, $columns:literal) => {
                #[cfg(feature = $feature)]
                {
                    let values = (1..=($rows * $columns))
                        .map(|value| value as f64)
                        .collect::<Vec<_>>();
                    execute_fixed_add::<$rows, $columns>(
                        FunctionMatrixRepresentation::$storage,
                        &values,
                    );
                    executed += 1;
                }
            };
        }
        run!("matrix1", Matrix1, 1, 1);
        run!("matrix2", Matrix2, 2, 2);
        run!("matrix3", Matrix3, 3, 3);
        run!("matrix4", Matrix4, 4, 4);
        run!("matrix2x3", Matrix2x3, 2, 3);
        run!("matrix3x2", Matrix3x2, 3, 2);
        run!("row_vector2", RowVector2, 1, 2);
        run!("row_vector3", RowVector3, 1, 3);
        run!("row_vector4", RowVector4, 1, 4);
        run!("vector2", Vector2, 2, 1);
        run!("vector3", Vector3, 3, 1);
        run!("vector4", Vector4, 4, 1);
        assert_ne!(executed, 0, "the fixed-shape test was compiled out");
    }

    #[test]
    fn maintained_scalar_add_uses_the_ordinary_managed_function_entry() {
        let session = MemoryDomain::new().unwrap();
        let left = ValueCell::from_exact_in(&session, 20.0_f64).unwrap();
        let right = ValueCell::from_exact_in(&session, 22.0_f64).unwrap();
        let function = add(left.clone(), right.clone());
        let output = function.output().clone();
        assert_eq!(output.memory_domain().unwrap().id(), session.id());

        function.instance().solve_result().unwrap();
        assert_eq!(scalar_value(&output), 42.0);

        left.replace(&ValueCell::from_exact(1.5_f64).unwrap().snapshot().unwrap())
            .unwrap();
        function.instance().solve_result().unwrap();
        assert_eq!(scalar_value(&output), 23.5);
    }

    #[test]
    fn maintained_string_concat_replans_payload_growth_and_recovers_after_rejection() {
        let session = MemoryDomain::new().unwrap();
        let left = ValueCell::from_exact_in(&session, "a".to_owned()).unwrap();
        let right = ValueCell::from_exact_in(&session, "!".to_owned()).unwrap();
        let function = concat(left.clone(), right);
        let output = function.output().clone();

        function.instance().solve_result().unwrap();
        assert_eq!(string_value(&output), "a!");

        let grown = "same-shape-payload-growth".repeat(1_024);
        left.replace(
            &ValueCell::from_exact(grown.clone())
                .unwrap()
                .snapshot()
                .unwrap(),
        )
        .unwrap();
        function.instance().solve_result().unwrap();
        assert_eq!(string_value(&output), format!("{grown}!"));

        let before = string_value(&output);
        let version = output.published_version();
        left.replace(
            &ValueCell::from_exact("captured-rejected-candidate".repeat(512))
                .unwrap()
                .snapshot()
                .unwrap(),
        )
        .unwrap();
        session
            .inject_failure_after(MemoryFailurePoint::Admission, 0)
            .unwrap();
        assert!(function.instance().solve_result().is_err());
        assert_eq!(string_value(&output), before);
        assert_eq!(output.published_version(), version);

        left.replace(
            &ValueCell::from_exact("valid".to_owned())
                .unwrap()
                .snapshot()
                .unwrap(),
        )
        .unwrap();
        function.instance().solve_result().unwrap();
        assert_eq!(string_value(&output), "valid!");

        let before = string_value(&output);
        let version = output.published_version();
        session
            .inject_failure_after(MemoryFailurePoint::HostAllocation, 0)
            .unwrap();
        assert!(function.instance().solve_result().is_err());
        assert_eq!(string_value(&output), before);
        assert_eq!(output.published_version(), version);

        function.instance().solve_result().unwrap();
        assert_eq!(string_value(&output), "valid!");

        // The first checked allocation constructs the String draft. Allow it,
        // then fail the next checked allocation inside the common canonical
        // finalizer itself. Publication and ownership remain unchanged.
        let before = string_value(&output);
        let version = output.published_version();
        let ledger = session.ledger();
        session
            .inject_failure_after(MemoryFailurePoint::HostAllocation, 1)
            .unwrap();
        assert!(function.instance().solve_result().is_err());
        assert_eq!(string_value(&output), before);
        assert_eq!(output.published_version(), version);
        assert_eq!(session.ledger(), ledger);

        function.instance().solve_result().unwrap();
        assert_eq!(string_value(&output), "valid!");
    }

    #[test]
    fn string_matrix_concat_and_transpose_share_admitted_canonical_construction() {
        let session = MemoryDomain::new().unwrap();
        let left = ValueCell::from_exact_in(
            &session,
            DMatrix::from_row_slice(
                2,
                2,
                &[
                    "a".to_owned(),
                    "b".to_owned(),
                    "c".to_owned(),
                    "d".to_owned(),
                ],
            ),
        )
        .unwrap();
        let right = ValueCell::from_exact_in(
            &session,
            DMatrix::from_row_slice(
                2,
                2,
                &[
                    "1".to_owned(),
                    "2".to_owned(),
                    "3".to_owned(),
                    "4".to_owned(),
                ],
            ),
        )
        .unwrap();
        let concat_output =
            ValueCell::from_exact_in(&session, DMatrix::from_element(2, 2, String::new())).unwrap();
        let concatenated = bind_runtime(
            "string/concat",
            FunctionInvocation::binary(concat_output, left.clone(), right.clone()),
        );
        let transpose_output =
            ValueCell::from_exact_in(&session, DMatrix::from_element(2, 2, String::new())).unwrap();
        let transposed = bind_runtime(
            "matrix/transpose",
            FunctionInvocation::unary(transpose_output, concatenated.output().clone()),
        );

        concatenated.instance().solve_result().unwrap();
        transposed.instance().solve_result().unwrap();
        assert_eq!(
            string_matrix_values(transposed.output()),
            (
                vec![2, 2],
                vec![
                    "a1".to_owned(),
                    "c3".to_owned(),
                    "b2".to_owned(),
                    "d4".to_owned(),
                ],
            )
        );

        left.replace(
            &ValueCell::from_exact(DMatrix::from_row_slice(
                2,
                2,
                &[
                    "left-a-".repeat(256),
                    "left-b-".repeat(256),
                    "left-c-".repeat(256),
                    "left-d-".repeat(256),
                ],
            ))
            .unwrap()
            .snapshot()
            .unwrap(),
        )
        .unwrap();
        concatenated.instance().solve_result().unwrap();
        transposed.instance().solve_result().unwrap();
        let before = string_matrix_values(transposed.output());
        let version = transposed.output().published_version();

        session
            .inject_failure_after(MemoryFailurePoint::HostAllocation, 0)
            .unwrap();
        assert!(transposed.instance().solve_result().is_err());
        assert_eq!(string_matrix_values(transposed.output()), before);
        assert_eq!(transposed.output().published_version(), version);

        transposed.instance().solve_result().unwrap();
        assert_eq!(
            string_matrix_values(transposed.output()).1,
            vec![
                format!("{}1", "left-a-".repeat(256)),
                format!("{}3", "left-c-".repeat(256)),
                format!("{}2", "left-b-".repeat(256)),
                format!("{}4", "left-d-".repeat(256)),
            ]
        );
    }

    #[test]
    fn canonical_construction_rejects_temporary_peak_before_allocation() {
        let session = MemoryDomain::new().unwrap();
        let output = ValueCell::from_exact_in(&session, "tiny".to_owned()).unwrap();
        let contract = OperationContractDeclaration {
            inputs: InputPortLayout::Fixed(Box::new([])),
            outputs: vec![OutputPortPolicy {
                access: AccessMode::Write,
                delivery: DeliveryMode::Signal,
                construction: OutputConstruction::FullWrite {
                    shape: ShapeRule::Declared,
                },
                alias: AliasPolicy::NoAlias,
                change_detection: ChangeDetectionPolicy::AlwaysChanged,
            }]
            .into_boxed_slice(),
            interaction: ExternalInteraction::Pure,
        };
        let function = SpecializedFunction::syntax_directed(
            (
                Box::new(OversizedCanonicalTemporary {
                    output: output.clone(),
                }),
                FunctionInvocation::nullary(output.clone()),
            ),
            ResolvedOperationDescriptor::from_name("test/canonical-temporary", contract).unwrap(),
            RuntimeFunctionId::from_name("test/canonical-temporary"),
            ExecutionTarget::DirectRuntime,
            ImplementationMemoryClass::CanonicalFinalize,
        )
        .unwrap();
        let version = output.published_version();

        assert!(function.instance().solve_result().is_err());
        assert_eq!(string_value(&output), "tiny");
        assert_eq!(output.published_version(), version);
    }

    #[test]
    fn maintained_set_definition_preserves_its_specialized_frozen_output_without_write_access() {
        let session = MemoryDomain::new().unwrap();
        let function = specialize(
            "set/define",
            vec![
                ValueCell::from_exact_in(&session, "left".to_owned()).unwrap(),
                ValueCell::from_exact_in(&session, "right".to_owned()).unwrap(),
            ],
        );
        let output = function.output().clone();
        let before = output.snapshot().unwrap();
        let version = output.published_version();

        assert_eq!(
            function.instance().solve_reactive().unwrap(),
            ReactiveSolveStatus::Unchanged,
        );
        assert_eq!(output.published_version(), version);
        let after = output.snapshot().unwrap();
        assert!(
            before
                .language_eq(
                    &before.schemas().unwrap(),
                    &after,
                    &after.schemas().unwrap()
                )
                .unwrap()
        );
    }

    #[cfg(feature = "u8")]
    #[test]
    fn maintained_interval_set_definition_materializes_the_resolved_element_kind() {
        let element = SchemaBody::IntegerInterval(IntegerInterval::Unsigned {
            width: IntegerWidth::W8,
            lower: 1,
            upper: 10,
            upper_inclusive: false,
        });
        let function = specialize(
            "set/define",
            [2, 9]
                .into_iter()
                .map(|value| {
                    ValueCell::from_schema_data(element.clone(), ValueDataDraft::U8(value)).unwrap()
                })
                .collect(),
        );
        assert_eq!(
            function.instance().solve_reactive().unwrap(),
            ReactiveSolveStatus::Unchanged,
        );
        let value = function.output().snapshot().unwrap();
        let schema = value.schemas().unwrap();
        assert_eq!(
            schema.get(value.schema()).unwrap().body(),
            &SchemaBody::Set {
                element: Box::new(element),
                cardinality: CardinalitySpec::Exact(DimensionExpr::Constant(2)),
            },
        );
        assert!(value.shape().parameter_values().is_empty());
        assert_eq!(
            value.canonical_data_draft().unwrap(),
            ValueDataDraft::Set(
                vec![ValueDataDraft::U8(2), ValueDataDraft::U8(9)].into_boxed_slice(),
            ),
        );
        assert_eq!(
            function.bound_call().outputs()[0],
            function.output().resolved_descriptor().unwrap(),
        );
    }

    #[cfg(all(feature = "u8", feature = "full_compiler"))]
    #[test]
    fn maintained_interval_set_algebra_binds_and_executes_with_input_schema_authority() {
        let element = SchemaBody::IntegerInterval(IntegerInterval::Unsigned {
            width: IntegerWidth::W8,
            lower: 1,
            upper: 10,
            upper_inclusive: false,
        });
        let body = SchemaBody::Set {
            element: Box::new(element.clone()),
            cardinality: CardinalitySpec::Exact(DimensionExpr::Constant(2)),
        };
        let input = |values: &[u8]| {
            ValueCell::from_schema_data(
                body.clone(),
                ValueDataDraft::Set(
                    values
                        .iter()
                        .copied()
                        .map(ValueDataDraft::U8)
                        .collect::<Vec<_>>()
                        .into_boxed_slice(),
                ),
            )
            .unwrap()
        };
        for (operation, expected, bound) in [
            ("set/union", &[2, 5, 9][..], 4),
            ("set/intersection", &[5][..], 2),
            ("set/difference", &[2][..], 2),
            ("set/symmetric-difference", &[2, 9][..], 4),
        ] {
            let function = specialize(operation, vec![input(&[2, 5]), input(&[5, 9])]);
            let output_body = SchemaBody::Set {
                element: Box::new(element.clone()),
                cardinality: CardinalitySpec::Dynamic {
                    upper_bound: Some(DimensionExpr::Constant(bound)),
                },
            };
            for _ in 0..2 {
                function.instance().solve_result().unwrap();
                let value = function.output().snapshot().unwrap();
                let schema = value.schemas().unwrap();
                assert_eq!(
                    schema.get(value.schema()).unwrap().body(),
                    &output_body,
                    "{operation}"
                );
                assert!(value.shape().parameter_values().is_empty(), "{operation}");
                assert_eq!(
                    value.canonical_data_draft().unwrap(),
                    ValueDataDraft::Set(
                        expected
                            .iter()
                            .copied()
                            .map(ValueDataDraft::U8)
                            .collect::<Vec<_>>()
                            .into_boxed_slice(),
                    ),
                    "{operation}",
                );
                assert!(
                    function.bound_call().outputs()[0]
                        .has_same_type_contract(&function.output().resolved_descriptor().unwrap()),
                    "{operation}",
                );
            }
        }
    }

    #[cfg(feature = "u8")]
    fn interval_u8_schema() -> SchemaBody {
        SchemaBody::IntegerInterval(IntegerInterval::Unsigned {
            width: IntegerWidth::W8,
            lower: 1,
            upper: 10,
            upper_inclusive: false,
        })
    }

    #[cfg(feature = "u8")]
    fn assert_interval_cell(cell: &ValueCell, body: &SchemaBody, data: ValueDataDraft) {
        let expected = ValueCell::from_schema_data(body.clone(), data)
            .unwrap()
            .snapshot()
            .unwrap();
        let actual = cell.snapshot().unwrap();
        assert_eq!(actual.schema_key(), expected.schema_key());
        assert_eq!(actual.shape(), expected.shape());
        assert_eq!(
            actual.canonical_data_draft().unwrap(),
            expected.canonical_data_draft().unwrap()
        );
        assert_eq!(
            actual
                .schemas()
                .unwrap()
                .get(actual.schema())
                .unwrap()
                .body(),
            body
        );
        assert_eq!(cell.resolved_descriptor().unwrap().shape(), actual.shape());
    }

    #[cfg(feature = "u8")]
    #[test]
    fn interval_scalar_addition_preserves_bounds_and_recovers_after_rejected_sum() {
        let body = interval_u8_schema();
        let left = ValueCell::from_schema_data(body.clone(), ValueDataDraft::U8(2)).unwrap();
        let right = ValueCell::from_schema_data(body.clone(), ValueDataDraft::U8(3)).unwrap();
        let function = add(left.clone(), right);
        let output = function.output().clone();
        let alias = output.clone();
        let identity = output.reactive_cell_id();
        let descriptor = output.resolved_descriptor().unwrap();

        function.instance().solve_result().unwrap();
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(5));
        assert_eq!(function.bound_call().outputs()[0], descriptor);
        let revision = output.published_version();

        // Both inputs remain valid, but their sum reaches the excluded upper bound.
        let next = left.rebuild_data_draft(ValueDataDraft::U8(7)).unwrap();
        left.replace(&next).unwrap();
        assert!(function.instance().solve_result().is_err());
        assert_eq!(output.published_version(), revision);
        assert_eq!(output.reactive_cell_id(), identity);
        assert_eq!(output.resolved_descriptor().unwrap(), descriptor);
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(5));

        let next = left.rebuild_data_draft(ValueDataDraft::U8(6)).unwrap();
        left.replace(&next).unwrap();
        function.instance().solve_result().unwrap();
        assert!(output.published_version() > revision);
        assert_eq!(output.reactive_cell_id(), identity);
        assert_eq!(output.resolved_descriptor().unwrap(), descriptor);
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(9));
    }

    #[cfg(feature = "u8")]
    #[test]
    fn interval_scalar_addition_rejects_physical_overflow_without_publication() {
        let body = SchemaBody::IntegerInterval(IntegerInterval::Unsigned {
            width: IntegerWidth::W8,
            lower: 0,
            upper: u128::from(u8::MAX),
            upper_inclusive: true,
        });
        let left = ValueCell::from_schema_data(body.clone(), ValueDataDraft::U8(254)).unwrap();
        let right = ValueCell::from_schema_data(body.clone(), ValueDataDraft::U8(1)).unwrap();
        let function = add(left, right.clone());
        let output = function.output().clone();

        function.instance().solve_result().unwrap();
        assert_interval_cell(&output, &body, ValueDataDraft::U8(255));
        let revision = output.published_version();
        let identity = output.reactive_cell_id();

        let next = right.rebuild_data_draft(ValueDataDraft::U8(2)).unwrap();
        right.replace(&next).unwrap();
        assert!(function.instance().solve_result().is_err());
        assert_eq!(output.published_version(), revision);
        assert_eq!(output.reactive_cell_id(), identity);
        assert_interval_cell(&output, &body, ValueDataDraft::U8(255));

        let next = right.rebuild_data_draft(ValueDataDraft::U8(0)).unwrap();
        right.replace(&next).unwrap();
        function.instance().solve_result().unwrap();
        assert!(output.published_version() > revision);
        assert_eq!(output.reactive_cell_id(), identity);
        assert_interval_cell(&output, &body, ValueDataDraft::U8(254));
    }

    #[cfg(feature = "u8")]
    #[test]
    fn interval_scalar_checked_mutable_replacement_retains_identity_revision_and_recovers() {
        let body = interval_u8_schema();
        let cell = ValueCell::from_schema_data(body.clone(), ValueDataDraft::U8(2)).unwrap();
        let alias = cell.clone();
        let identity = cell.reactive_cell_id();
        let descriptor = cell.resolved_descriptor().unwrap();
        let revision = cell.published_version();
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(2));
        let external = |value| ValueCell::from_exact(value).unwrap().snapshot().unwrap();
        let invalid = external(10u8);
        let error = cell.rebind_snapshot_candidate(&invalid).unwrap_err();
        let error = &error.kind_as::<ValueCellSnapshotFailure>().unwrap().error;
        assert!(
            matches!(error, snapshot::SnapshotValueError::IntegerIntervalViolationV1 { path } if path.segments().is_empty())
        );
        assert_eq!(cell.published_version(), revision);
        assert_eq!(cell.reactive_cell_id(), identity);
        assert_eq!(cell.resolved_descriptor().unwrap(), descriptor);
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(2));
        // The actual replacement authority also refuses an unconverted base
        // snapshot; checked host entry must not become implicit live narrowing.
        assert!(cell.replace(&invalid).is_err());
        assert_eq!(cell.published_version(), revision);
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(2));
        let next = cell.rebind_snapshot_candidate(&external(3u8)).unwrap();
        cell.replace(&next).unwrap();
        assert!(cell.published_version() > revision);
        assert_eq!(cell.reactive_cell_id(), identity);
        assert_eq!(cell.resolved_descriptor().unwrap(), descriptor);
        assert_interval_cell(&alias, &body, ValueDataDraft::U8(3));
    }

    #[cfg(feature = "u8")]
    #[test]
    fn interval_matrix_transpose_rejects_late_mutable_member_without_partial_publication() {
        let body = |rows, columns| SchemaBody::Matrix {
            element: Box::new(interval_u8_schema()),
            dimensions: vec![
                DimensionExpr::Constant(rows),
                DimensionExpr::Constant(columns),
            ]
            .into_boxed_slice(),
        };
        let matrix = |values: &[u8]| {
            ValueDataDraft::Matrix(values.iter().copied().map(ValueDataDraft::U8).collect())
        };
        let input = ValueCell::from_schema_data(body(2, 3), matrix(&[2, 4, 5, 6, 7, 8])).unwrap();
        let alias = input.clone();
        let descriptor = input.resolved_descriptor().unwrap();
        let function = transpose(input.clone());
        let output = function.output().clone();
        function.instance().solve_result().unwrap();
        assert_interval_cell(&alias, &body(2, 3), matrix(&[2, 4, 5, 6, 7, 8]));
        assert_interval_cell(&output, &body(3, 2), matrix(&[2, 6, 4, 7, 5, 8]));
        assert_eq!(
            function.bound_call().outputs()[0],
            output.resolved_descriptor().unwrap()
        );
        let input_revision = input.published_version();
        let output_revision = output.published_version();
        let input_identity = input.reactive_cell_id();
        let output_identity = output.reactive_cell_id();

        // This is the mutable cell's supported raw candidate adapter, not an
        // unsafe invalid Value. Five valid members precede the invalid sixth.
        let error = input
            .rebuild_matrix_drafts(
                vec![2, 3].into_boxed_slice(),
                [3, 4, 5, 6, 7, 10]
                    .into_iter()
                    .map(ValueDataDraft::U8)
                    .collect(),
            )
            .unwrap_err();
        let error = &error.kind_as::<ValueCellSnapshotFailure>().unwrap().error;
        assert!(
            matches!(error, snapshot::SnapshotValueError::IntegerIntervalViolationV1 { path } if path.segments() == [snapshot::SnapshotPathSegment::MatrixElement(5)])
        );
        assert_eq!(input.published_version(), input_revision);
        assert_eq!(output.published_version(), output_revision);
        assert_eq!(input.resolved_descriptor().unwrap(), descriptor);
        assert_eq!(input.reactive_cell_id(), input_identity);
        assert_eq!(output.reactive_cell_id(), output_identity);
        assert_interval_cell(&alias, &body(2, 3), matrix(&[2, 4, 5, 6, 7, 8]));
        assert_interval_cell(&output, &body(3, 2), matrix(&[2, 6, 4, 7, 5, 8]));

        let next = input
            .rebuild_matrix_drafts(
                vec![2, 3].into_boxed_slice(),
                [3, 4, 5, 6, 7, 9]
                    .into_iter()
                    .map(ValueDataDraft::U8)
                    .collect(),
            )
            .unwrap();
        input.replace(&next).unwrap();
        assert!(input.published_version() > input_revision);
        function.instance().solve_result().unwrap();
        assert!(output.published_version() > output_revision);
        assert_eq!(input.reactive_cell_id(), input_identity);
        assert_eq!(output.reactive_cell_id(), output_identity);
        assert_eq!(input.resolved_descriptor().unwrap(), descriptor);
        assert_interval_cell(&alias, &body(2, 3), matrix(&[3, 4, 5, 6, 7, 9]));
        assert_interval_cell(&output, &body(3, 2), matrix(&[3, 6, 4, 7, 5, 9]));
        assert_eq!(
            function.bound_call().outputs()[0],
            output.resolved_descriptor().unwrap()
        );
    }

    #[test]
    fn nested_convenience_call_rejects_before_cold_replanning_or_kernel_execution() {
        let session = MemoryDomain::new().unwrap();
        let input = ValueCell::from_exact_in(
            &session,
            DMatrix::from_row_slice(2, 3, &[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0]),
        )
        .unwrap();
        let function = transpose(input.clone());
        function.instance().solve_result().unwrap();
        let output = function.output().clone();
        let version = output.published_version();
        input
            .replace(
                &ValueCell::from_exact(DMatrix::from_row_slice(
                    3,
                    2,
                    &[7.0_f64, 8.0, 9.0, 10.0, 11.0, 12.0],
                ))
                .unwrap()
                .snapshot()
                .unwrap(),
            )
            .unwrap();
        session
            .inject_failure_after(MemoryFailurePoint::HostAllocation, 0)
            .unwrap();
        {
            let _outer_scope = session.enter_plan_point(MemoryPlanPoint::new(0)).unwrap();
            let before = session.ledger();
            let error = function.instance().solve_result().unwrap_err();
            assert_eq!(error.kind_name(), "ManagedExecutionScopeRequired");
            assert_eq!(session.ledger(), before);
            assert_eq!(output.published_version(), version);
        }
        // The nested call did not even consume the allocation-failure probe.
        assert!(function.instance().solve_result().is_err());
        assert_eq!(output.published_version(), version);
        assert_eq!(matrix_values(&output).1, vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
        function.instance().solve_result().unwrap();
        assert_eq!(
            matrix_values(&output).1,
            vec![7.0, 9.0, 11.0, 8.0, 10.0, 12.0]
        );
    }

    #[test]
    fn reactive_plan_executes_retained_managed_instance_and_shares_its_plan() {
        let session = MemoryDomain::new().unwrap();
        let input = ValueCell::from_exact_in(
            &session,
            DMatrix::from_row_slice(2, 3, &[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0]),
        )
        .unwrap();
        let function = transpose(input.clone());
        let output = function.output().clone();
        let plan = Plan::new();
        let node = plan.register_specialized(function).unwrap();
        {
            let graph = plan.borrow();
            let function = &graph.node(node).unwrap().function;
            let retained = function.instance().unwrap();
            assert!(std::ptr::eq(
                function.memory_plan().unwrap(),
                retained.memory_plan()
            ));
            assert!(std::ptr::eq(
                function.bound_call().unwrap(),
                &retained.memory_plan().bound_call
            ));
        }
        let result = plan
            .borrow_mut()
            .solve_dirty_cells(&[input.reactive_cell_id()])
            .unwrap();
        assert_eq!(result.executed_nodes, vec![node]);
        assert_eq!(matrix_values(&output).1, vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]);
        input
            .replace(
                &ValueCell::from_exact(DMatrix::from_row_slice(
                    3,
                    2,
                    &[7.0_f64, 8.0, 9.0, 10.0, 11.0, 12.0],
                ))
                .unwrap()
                .snapshot()
                .unwrap(),
            )
            .unwrap();
        let result = plan
            .borrow_mut()
            .solve_dirty_cells(&[input.reactive_cell_id()])
            .unwrap();
        assert_eq!(result.executed_nodes, vec![node]);
        assert_eq!(
            matrix_values(&output).1,
            vec![7.0, 9.0, 11.0, 8.0, 10.0, 12.0]
        );
    }

    #[test]
    fn bound_ordinary_transpose_follows_actual_cell_growth_and_rejected_update() {
        let session = MemoryDomain::new().unwrap();
        let input = ValueCell::from_exact_in(
            &session,
            DMatrix::from_row_slice(2, 3, &[1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0]),
        )
        .unwrap();
        let input_alias = input.clone();
        let old_snapshot = input.snapshot().unwrap();
        let function = transpose(input.clone());
        let output_alias = function.output().clone();
        assert_eq!(
            function.output().memory_domain().unwrap().id(),
            session.id()
        );
        function.instance().solve_result().unwrap();
        assert_eq!(
            matrix_values(&output_alias).1,
            vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]
        );

        let next = ValueCell::from_exact(DMatrix::from_row_slice(
            3,
            2,
            &[7.0_f64, 8.0, 9.0, 10.0, 11.0, 12.0],
        ))
        .unwrap()
        .snapshot()
        .unwrap();
        for failure in [
            MemoryFailurePoint::Admission,
            MemoryFailurePoint::HostAllocation,
        ] {
            let ledger = session.ledger();
            let version = input.published_version();
            session.inject_failure_after(failure, 0).unwrap();
            assert!(
                input.replace(&next).is_err(),
                "expected {failure:?} rejection"
            );
            assert_eq!(
                session.ledger(),
                ledger,
                "failed growth leaked ownership at {failure:?}"
            );
            assert_eq!(input.published_version(), version);
            assert_eq!(
                matrix_values(&input_alias).1,
                vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
            );
            function.instance().solve_result().unwrap();
            assert_eq!(
                matrix_values(&output_alias).1,
                vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]
            );
        }
        input.replace(&next).unwrap();
        assert_eq!(
            matrix_values(&input_alias).1,
            vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]
        );
        // The already-bound maintained implementation receives fresh logical
        // views. This test supplies no object mapping or side buffer.
        let output_version = output_alias.published_version();
        let ledger = session.ledger();
        session
            .inject_failure_after(MemoryFailurePoint::HostAllocation, 0)
            .unwrap();
        assert!(function.instance().solve_result().is_err());
        assert_eq!(session.ledger(), ledger);
        assert_eq!(output_alias.published_version(), output_version);
        assert_eq!(
            matrix_values(&output_alias).1,
            vec![1.0, 4.0, 2.0, 5.0, 3.0, 6.0]
        );
        function.instance().solve_result().unwrap();
        assert_eq!(
            matrix_values(&output_alias).1,
            vec![7.0, 9.0, 11.0, 8.0, 10.0, 12.0]
        );
        assert!(function.output().same_logical_cell(&output_alias));
        assert!(input.same_logical_cell(&input_alias));
        let version = input.published_version();
        let bad = ValueCell::from_exact(99.0_f64).unwrap().snapshot().unwrap();
        assert!(input.replace(&bad).is_err());
        assert_eq!(input.published_version(), version);
        session.issue_plan_revision().unwrap();
        function.instance().solve_result().unwrap();
        assert_eq!(
            matrix_values(&output_alias).1,
            vec![7.0, 9.0, 11.0, 8.0, 10.0, 12.0]
        );

        session.close().unwrap();
        assert_eq!(old_snapshot.shape().parameter_values(), &[2, 3]);
        let ValueData::Matrix(matrix) = old_snapshot.data() else {
            panic!("expected matrix")
        };
        let snapshot::SequenceView::F64(values) = matrix.elements() else {
            panic!("expected F64")
        };
        assert_eq!(
            values
                .iter()
                .map(|value| value.to_f64())
                .collect::<Vec<_>>(),
            vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0]
        );
        assert!(input_alias.snapshot().is_err());
        drop(function);
        drop(output_alias);
        drop(input_alias);
        drop(input);
        session.collect_retired().unwrap();
        assert_eq!(session.ledger().committed_bytes, 0);
        assert_eq!(session.ledger().live_allocations, 0);
        assert_eq!(session.ledger().retired_allocations, 0);
    }
}
