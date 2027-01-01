#[cfg(feature = "full_runtime")]
use std::collections::BTreeMap;
use std::sync::Mutex;

use mech_core::{FunctionCatalog, FunctionExposure};
#[cfg(feature = "full_runtime")]
use serde::Deserialize;
use sha2::{Digest, Sha256};

#[cfg(feature = "full_runtime")]
const EXPECTED_RUNTIME_FACTORIES: usize = 9_729;
#[cfg(feature = "full_source")]
const EXPECTED_SOURCE_ENABLED_RUNTIME_FACTORIES: usize = 9_731;
#[cfg(feature = "full_source")]
const EXPECTED_SOURCE_ENABLED_RUNTIME_SURFACE_DIGEST: &str =
    "ab6547f38932ef29a675a3aef0e6c11a6db59e7fc712adc2f4a51bb85b961793";
#[cfg(all(feature = "standard_compiler", not(feature = "full_compiler")))]
const EXPECTED_STANDARD_COMPILER_RUNTIME_FACTORIES: usize = 1_428;
#[cfg(all(feature = "standard_compiler", not(feature = "full_compiler")))]
const EXPECTED_STANDARD_SOURCE_SPECIALIZERS: usize = 76;
#[cfg(all(feature = "standard_compiler", not(feature = "full_compiler")))]
const EXPECTED_STANDARD_COMPILER_RUNTIME_SURFACE_DIGEST: &str =
    "a5c6a86ad547f744aeb16abb17ccd4a2faa54509d58b69e7fc1715e165a49bde";
#[cfg(all(feature = "full_source", not(feature = "full_compiler")))]
const EXPECTED_FULL_SOURCE_RUNTIME_FACTORIES: usize = 15_708;
#[cfg(all(feature = "full_source", not(feature = "full_compiler")))]
const EXPECTED_FULL_SOURCE_RUNTIME_SURFACE_DIGEST: &str =
    "c5c2bae913e4482925289b54e58559b7676bb9ad66aede1e2ce6caf9501f2745";
#[cfg(feature = "full_compiler")]
const EXPECTED_FULL_COMPILER_RUNTIME_FACTORIES: usize = 15_712;
#[cfg(feature = "full_compiler")]
const EXPECTED_FULL_COMPILER_RUNTIME_SURFACE_DIGEST: &str =
    "3b4c4ee4f6c5978e8bc5bbe7800630a25664cd1ddaf69aa8a5b03b426ad89740";
#[cfg(feature = "full_runtime")]
const EXPECTED_EXTENDED_RUNTIME_FACTORIES: usize = 122_096;
#[cfg(feature = "full_source")]
const EXPECTED_NAMED_SPECIALIZERS: usize = 134;
#[cfg(feature = "full_source")]
const EXPECTED_INTRINSIC_SPECIALIZERS: usize = 13;
#[cfg(feature = "full_source")]
const EXPECTED_PRELUDE_EXPORTS: usize = 55;
#[cfg(feature = "full_source")]
const EXPECTED_MODULE_EXPORTS: usize = 65;
#[cfg(feature = "full_source")]
const EXPECTED_ALL_EXPORTS: usize = 138;
#[cfg(feature = "full_runtime")]
const EXPECTED_RUNTIME_SURFACE_FILE_SHA256: &str =
    "bcd742d6c4857b06d538f087c7024fd4d82fbf9d292699c0619868b967b073da";
#[cfg(feature = "full_runtime")]
const EXPECTED_EXTENDED_RUNTIME_SURFACE_DIGEST: &str =
    "34db793ac637b3b1bc532978c6e8a6e0be1b8be63c33ec5f3043045f765616f5";

// These qualified identities precede the explicitly checked bits extension.
// Both the unchanged predecessor and every added factory are asserted below.
#[cfg(feature = "full_runtime")]
const EXPECTED_PRE_BITS_RUNTIME_SURFACE_DIGEST: &str =
    "015ad75c464af71d85c889dcc57cb46069f38e8fead589a5df800857b14f373a";
#[cfg(feature = "full_source")]
const EXPECTED_PRE_BITS_SOURCE_ENABLED_RUNTIME_SURFACE_DIGEST: &str =
    "b96cc0c38277d1b8cd5b407f67ad25c01db68698d891986f0d132f3bd32100cb";
#[cfg(feature = "full_compiler")]
const EXPECTED_PRE_BITS_FULL_COMPILER_RUNTIME_SURFACE_DIGEST: &str =
    "212841acea6678f2aa5699b4da758e581955e4045bf3470cd766d1ec43561374";

static CATALOG_TEST_LOCK: Mutex<()> = Mutex::new(());

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
#[path = "support/text_and_radix.rs"]
mod text_and_radix;

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn is_text_or_radix_factory(name: &str) -> bool {
    text_and_radix::FACTORIES
        .iter()
        .any(|(factory, _)| *factory == name)
}

// These factories were added after the frozen runtime and distribution
// surfaces. Their signatures and contracts are checked below.
#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
const SORT_AND_SUM_FACTORY_ADDITIONS: [&str; 3] = [
    "SequenceValueSortIndices",
    "table/sort-indices",
    "stats/sum",
];

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
const BITS_FACTORIES: [(&str, usize); 12] = [
    ("bits/and", 2),
    ("bits/or", 2),
    ("bits/xor", 2),
    ("bits/not", 1),
    ("bits/shift-left-wrap", 2),
    ("bits/shift-right-wrap", 2),
    ("bits/leading-zeros", 1),
    ("bits/trailing-zeros", 1),
    ("bits/count-ones", 1),
    ("bits/wrapping-add", 2),
    ("bits/wrapping-sub", 2),
    ("bits/wrapping-mul", 2),
];

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn is_bits_factory(name: &str) -> bool {
    BITS_FACTORIES.iter().any(|(expected, _)| *expected == name)
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn assert_bits_factories(catalog: &FunctionCatalog) {
    use mech_core::{
        ChangeDetectionPolicy, FunctionValueRepresentation::AnyValue, ImplementationMemoryClass,
        OperationId, RuntimeFunctionId, RuntimeFunctionSignature, RuntimeOperationBinding,
    };
    for (name, arity) in BITS_FACTORIES {
        let entry = catalog
            .runtime_entry(RuntimeFunctionId::from_name(name))
            .unwrap();
        assert_eq!(entry.name, name);
        let expected = if arity == 1 {
            RuntimeFunctionSignature::unary(AnyValue, AnyValue)
        } else {
            RuntimeFunctionSignature::binary(AnyValue, AnyValue, AnyValue)
        };
        assert_eq!(entry.signature(), expected);
        let operation = OperationId::from_name(name);
        assert!(
            matches!(entry.operation_binding(), RuntimeOperationBinding::Fixed(ids)
            if ids.as_ref() == [operation])
        );
        assert_eq!(
            entry.implementation_memory_class(),
            ImplementationMemoryClass::CanonicalFinalize
        );
        assert_eq!(
            entry.operation_contract(operation),
            Some(&mech_core::elementwise_operation_contract(
                arity,
                ChangeDetectionPolicy::ExactScalar
            ))
        );
    }
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn is_exp_factory(name: &str) -> bool {
    name == "math/exp" || name.starts_with("MathExpF32") || name.starts_with("MathExpF64")
}

// An operation can supply more than one factory (for instance, scalar and
// matrix exponentials). Project exactly the checked additions from the frozen
// predecessor without hiding a change to any other identity.
#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn added_factory(name: &str) -> bool {
    is_bits_factory(name)
        || is_exp_factory(name)
        || is_text_or_radix_factory(name)
        || SORT_AND_SUM_FACTORY_ADDITIONS.contains(&name)
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn assert_added_factories(catalog: &FunctionCatalog) -> usize {
    assert_bits_factories(catalog);
    for (name, signature) in text_and_radix::FACTORIES {
        let id = mech_core::RuntimeFunctionId::from_name(name);
        let entry = catalog
            .runtime_entry(id)
            .unwrap_or_else(|| panic!("missing factory {name}"));
        assert_eq!(entry.name, name);
        assert_eq!(entry.signature(), signature, "{name}");
    }
    for name in SORT_AND_SUM_FACTORY_ADDITIONS {
        let id = mech_core::RuntimeFunctionId::from_name(name);
        assert_eq!(catalog.runtime_entry(id).unwrap().name, name);
    }
    BITS_FACTORIES.len()
        + SORT_AND_SUM_FACTORY_ADDITIONS.len()
        + text_and_radix::FACTORIES.len()
        + assert_exp_factories(catalog)
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
const ADDITIONAL_MODULE_OPERATIONS: usize =
    BITS_FACTORIES.len() + text_and_radix::FACTORIES.len() + 1; // math/exp

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
const SORT_AND_SUM_OPERATIONS: [&str; 2] = ["table/sort-indices", "stats/sum"];

/// Verify the additive exponential surface before projecting the retained
/// catalog onto a predecessor fingerprint.
#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn assert_exp_factories(catalog: &FunctionCatalog) -> usize {
    use mech_core::{OperationId, RuntimeFunctionId};

    let sin = OperationId::from_name("math/sin");
    let exp = OperationId::from_name("math/exp");
    let mut expected_count = 0;
    for entry in catalog.runtime_entries() {
        let name = if entry.name == "math/sin" {
            "math/exp".to_owned()
        } else if let Some(shape) = entry.name.strip_prefix("MathSin")
            && (shape.starts_with("F32") || shape.starts_with("F64"))
        {
            format!("MathExp{shape}")
        } else {
            continue;
        };
        let exponential = catalog
            .runtime_entry(RuntimeFunctionId::from_name(&name))
            .unwrap_or_else(|| panic!("missing exponential factory {name}"));
        assert_eq!(exponential.name, name);
        assert_eq!(exponential.signature(), entry.signature());
        assert_eq!(
            exponential.implementation_memory_class(),
            entry.implementation_memory_class(),
        );
        assert_eq!(
            exponential.operation_contract(exp),
            entry.operation_contract(sin),
        );
        expected_count += 1;
    }
    assert!(expected_count > 0);
    assert_eq!(
        catalog
            .runtime_entries()
            .filter(|entry| is_exp_factory(&entry.name))
            .count(),
        expected_count,
    );
    expected_count
}

#[cfg(any(feature = "full_source", feature = "standard_compiler"))]
fn assert_exp_export(catalog: &FunctionCatalog) {
    let operation = mech_core::OperationId::from_name("math/exp");
    assert!(catalog.specializer(operation).is_some());
    let export = catalog.module_export("math", "exp").unwrap();
    assert_eq!(export.operation, operation);
    assert_eq!(export.exposure, FunctionExposure::ModuleOnly);
    assert_eq!(catalog.exports_for_operation(operation).len(), 1);
}

#[cfg(feature = "full_runtime")]
fn pre_bits_runtime_surface_digest(catalog: &FunctionCatalog) -> String {
    let mut entries = catalog
        .runtime_entries()
        .filter(|entry| !added_factory(&entry.name))
        .map(|entry| format!("{}\t{}\n", id_hex(entry.id.raw()), entry.name))
        .collect::<Vec<_>>();
    entries.sort();
    Sha256::digest(entries.concat().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(any(feature = "full_source", feature = "standard_compiler"))]
fn assert_bits_exports(catalog: &FunctionCatalog) {
    assert_eq!(catalog.module_exports("bits").len(), BITS_FACTORIES.len());
    for (name, _) in BITS_FACTORIES {
        let operation = mech_core::OperationId::from_name(name);
        assert!(catalog.specializer(operation).is_some());
        let item = name.strip_prefix("bits/").unwrap();
        let export = catalog.module_export("bits", item).unwrap();
        assert_eq!(export.operation, operation);
        assert_eq!(export.canonical_name, name);
        assert_eq!(export.exposure, FunctionExposure::ModuleOnly);
        assert_eq!(catalog.exports_for_operation(operation).len(), 1);
    }
}

#[cfg(feature = "full_runtime")]
const RUNTIME_SURFACE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/architecture/function-system/runtime-factory-surface.json"
));
#[cfg(feature = "full_source")]
const SOURCE_SURFACE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../tests/architecture/function-system/function-surface.json"
));

#[cfg(feature = "full_runtime")]
#[derive(Debug, Deserialize)]
struct FrozenRuntimeSurface {
    runtime_factories: Vec<FrozenRuntimeFactory>,
}

#[cfg(feature = "full_runtime")]
#[derive(Debug, Deserialize)]
struct FrozenRuntimeFactory {
    name: String,
    id_hex: String,
}

#[cfg(feature = "full_source")]
#[derive(Debug, Deserialize)]
struct FrozenSourceSurface {
    full_source_specializers: Vec<FrozenSpecializer>,
    prelude_source_specializers: Vec<FrozenSpecializer>,
    module_exports: Vec<FrozenModuleExport>,
}

#[cfg(feature = "full_source")]
#[derive(Debug, Deserialize, Eq, PartialEq)]
struct FrozenSpecializer {
    name: String,
    id_hex: String,
}

#[cfg(feature = "full_source")]
#[derive(Debug, Deserialize, Eq, PartialEq)]
struct FrozenModuleExport {
    module: String,
    item: String,
    canonical_name: String,
    id_hex: String,
}

fn id_hex(id: u64) -> String {
    format!("{id:016x}")
}

/// Hashes a selected catalog independently of any JSON formatting. Entries are
/// sorted lexicographically as `id_hex<TAB>name<LF>` before SHA-256 is applied.
fn canonical_runtime_surface_digest(catalog: &FunctionCatalog) -> String {
    let mut entries = catalog
        .runtime_entries()
        .map(|entry| format!("{}\t{}\n", id_hex(entry.id.raw()), entry.name))
        .collect::<Vec<_>>();
    entries.sort();
    Sha256::digest(entries.concat().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Preserve every historical profile digest as an independent compatibility
/// check. The additions excluded from this projection have their signatures,
/// bindings, and contracts checked separately.
#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn retained_runtime_surface_digest(catalog: &FunctionCatalog) -> String {
    use mech_core::{
        AccessMode, AliasPolicy, ChangeDetectionPolicy, DeliveryMode, ExternalInteraction,
        FunctionMatrixElement, FunctionMatrixStoragePattern, FunctionValueRepresentation as Value,
        ImplementationMemoryClass, InputPortLayout, InputPortPolicy, OperationContractDeclaration,
        OperationId, OutputConstruction, OutputPortPolicy, RuntimeFunctionId,
        RuntimeFunctionSignature, RuntimeOperationBinding, ShapeRule,
    };
    let additions = [
        (
            "stats/sum",
            "stats/sum",
            1,
            false,
            RuntimeFunctionSignature::unary(Value::AnyValue, Value::AnyValue),
        ),
        (
            "number/parse-u64",
            "number/parse-u64",
            1,
            false,
            RuntimeFunctionSignature::unary(Value::AnyValue, Value::String),
        ),
        (
            "NumberFormatScalarCanonical",
            "number/format",
            2,
            false,
            RuntimeFunctionSignature::binary(Value::String, Value::AnyValue, Value::AnyValue),
        ),
        (
            "NumberFormatMatrixCanonical",
            "number/format",
            2,
            true,
            RuntimeFunctionSignature::binary(
                Value::Matrix {
                    element: FunctionMatrixElement::String,
                    storage: FunctionMatrixStoragePattern::AnyStorage,
                },
                Value::AnyValue,
                Value::AnyValue,
            ),
        ),
        (
            "sequence/length",
            "sequence/length",
            1,
            false,
            RuntimeFunctionSignature::unary(Value::AnyValue, Value::AnyValue),
        ),
    ];
    for (factory, operation, arity, matrix, signature) in &additions {
        let entry = catalog
            .runtime_entry(RuntimeFunctionId::from_name(factory))
            .unwrap_or_else(|| panic!("profile omitted new factory {factory}"));
        assert_eq!(entry.name, *factory);
        assert_eq!(
            entry.id.raw(),
            match *factory {
                "stats/sum" => 0x0038_afd7_239f_5160,
                "number/parse-u64" => 0x0037_5c52_4331_ece1,
                "NumberFormatScalarCanonical" => 0x0098_6ef1_0109_4a31,
                "NumberFormatMatrixCanonical" => 0x0041_7c7a_5c2d_07f0,
                "sequence/length" => 0x0052_30d2_7927_cb75,
                _ => unreachable!(),
            }
        );
        assert_eq!(entry.signature(), *signature);
        assert!(
            matches!(entry.operation_binding(), RuntimeOperationBinding::Fixed(ids)
            if ids.as_ref() == [OperationId::from_name(operation)])
        );
        assert_eq!(
            entry.implementation_memory_class(),
            ImplementationMemoryClass::CanonicalFinalize
        );
        let expected = OperationContractDeclaration {
            inputs: InputPortLayout::Fixed(
                vec![
                    InputPortPolicy {
                        access: AccessMode::Read,
                        delivery: DeliveryMode::Signal
                    };
                    *arity
                ]
                .into_boxed_slice(),
            ),
            outputs: Box::new([OutputPortPolicy {
                access: AccessMode::Write,
                delivery: DeliveryMode::Signal,
                construction: OutputConstruction::FullWrite {
                    shape: if *operation == "number/format" {
                        ShapeRule::SameAsInput { input: 0 }
                    } else {
                        ShapeRule::Declared
                    },
                },
                alias: AliasPolicy::NoAlias,
                change_detection: if *matrix || *operation == "number/parse-u64" {
                    ChangeDetectionPolicy::KernelReported
                } else {
                    ChangeDetectionPolicy::ExactScalar
                },
            }]),
            interaction: ExternalInteraction::Pure,
        };
        assert_eq!(
            entry.operation_contract(OperationId::from_name(operation)),
            Some(&expected),
            "{operation}"
        );
    }
    assert_bits_factories(catalog);
    let exp_additions = assert_exp_factories(catalog);
    let map_additions = assert_map_runtime_additions(catalog);
    let collection_text_additions = assert_collection_text_runtime_additions(catalog);
    let mut retained = catalog
        .runtime_entries()
        .filter(|entry| {
            !is_bits_factory(&entry.name)
                && !is_exp_factory(&entry.name)
                && !additions.iter().any(|(name, ..)| entry.name == *name)
                && !map_additions.contains(&entry.name.as_str())
                && !collection_text_additions.contains(&entry.name.as_str())
                && !is_text_or_radix_factory(&entry.name)
        })
        .map(|entry| format!("{}\t{}\n", id_hex(entry.id.raw()), entry.name))
        .collect::<Vec<_>>();
    assert_eq!(
        retained.len()
            + additions.len()
            + exp_additions
            + map_additions.len()
            + collection_text_additions.len()
            + text_and_radix::FACTORIES.len()
            + BITS_FACTORIES.len(),
        catalog.runtime_factory_count()
    );
    retained.sort_unstable();
    Sha256::digest(retained.concat().as_bytes())
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn assert_map_runtime_additions(catalog: &FunctionCatalog) -> [&'static str; 6] {
    use mech_core::{
        ExecutionTarget, FunctionValueRepresentation as Value, ImplementationMemoryClass,
        OperationId, RuntimeFunctionId, RuntimeFunctionSignature, RuntimeOperationBinding,
        RuntimeOutputAliasPolicy,
    };
    let additions = [
        (
            "map/histogram",
            0x0089_e5df_42d1_3de4,
            "install_map_histogram",
            ImplementationMemoryClass::CanonicalSortUnique,
        ),
        (
            "map/keys",
            0x0054_5bda_103a_f406,
            "install_map_keys",
            ImplementationMemoryClass::CanonicalFinalize,
        ),
        (
            "map/values",
            0x009a_fda2_41ea_5663,
            "install_map_values",
            ImplementationMemoryClass::CanonicalFinalize,
        ),
    ];
    for (name, id, installer, memory) in additions {
        let entry = catalog
            .runtime_entry(RuntimeFunctionId::from_name(name))
            .unwrap_or_else(|| panic!("profile omitted map factory {name}"));
        assert_eq!(entry.name, name);
        assert_eq!(entry.id.raw(), id);
        assert_eq!(OperationId::from_name(name).raw(), id);
        let operation = OperationId::from_raw(id);
        assert_eq!(
            entry.signature(),
            RuntimeFunctionSignature::unary(Value::AnyValue, Value::AnyValue)
        );
        assert!(
            matches!(entry.operation_binding(), RuntimeOperationBinding::Fixed(ids)
            if ids.as_ref() == [operation])
        );
        assert_eq!(entry.contract_kind(), name);
        assert_eq!(
            entry.output_alias_policy(),
            RuntimeOutputAliasPolicy::DisallowInputAlias
        );
        assert_eq!(entry.implementation_memory_class(), memory);
        assert_eq!(
            entry.operation_contract(operation),
            Some(&map_operation_contract(1, false))
        );
        assert!(entry.supports_target(ExecutionTarget::DirectRuntime));
        #[cfg(feature = "native-plan")]
        {
            assert!(entry.supports_target(ExecutionTarget::Native));
            let linkage = entry
                .native_linkage
                .as_ref()
                .expect("map native linkage is required");
            assert_eq!(linkage.package, "mech-engine");
            assert_eq!(linkage.crate_name, "mech_engine");
            let expected_installer = format!("mech_engine::__mech_native::{installer}");
            assert_eq!(linkage.installer_path, expected_installer.as_str());
            assert_eq!(
                linkage.cargo_features,
                ["map_ops", "native-link", "runtime"]
            );
        }
        #[cfg(not(feature = "native-plan"))]
        let _ = installer;
    }
    for (name, arity, installer, signature) in [
        (
            "map/contains-key",
            2,
            "install_map_contains_key",
            RuntimeFunctionSignature::binary(Value::Bool, Value::AnyValue, Value::AnyValue),
        ),
        (
            "map/new",
            0,
            "install_map_new",
            RuntimeFunctionSignature::nullary(Value::AnyValue),
        ),
        (
            "map/insert",
            3,
            "install_map_insert",
            RuntimeFunctionSignature::ternary(
                Value::AnyValue,
                Value::AnyValue,
                Value::AnyValue,
                Value::AnyValue,
            ),
        ),
    ] {
        let operation = OperationId::from_name(name);
        let entry = catalog
            .runtime_entry(RuntimeFunctionId::from_name(name))
            .unwrap();
        assert_eq!(entry.name, name);
        assert_eq!(entry.signature(), signature);
        assert_eq!(
            entry.output_alias_policy(),
            RuntimeOutputAliasPolicy::DisallowInputAlias
        );
        assert_eq!(
            entry.implementation_memory_class(),
            if name == "map/contains-key" {
                ImplementationMemoryClass::NoAdditionalScratch
            } else {
                ImplementationMemoryClass::CanonicalFinalize
            }
        );
        assert_eq!(
            entry.operation_contract(operation),
            Some(&map_operation_contract(arity, name == "map/contains-key"))
        );
        assert!(entry.supports_target(ExecutionTarget::DirectRuntime));
        #[cfg(feature = "native-plan")]
        {
            let linkage = entry.native_linkage.as_ref().expect("map native linkage");
            assert_eq!(
                linkage.installer_path,
                format!("mech_engine::__mech_native::{installer}")
            );
            if name == "map/contains-key" {
                assert_eq!(
                    linkage.cargo_features,
                    ["bool", "map_ops", "native-link", "runtime"]
                );
            } else {
                assert_eq!(
                    linkage.cargo_features,
                    ["map_ops", "native-link", "runtime"]
                );
            }
        }
        #[cfg(not(feature = "native-plan"))]
        let _ = installer;
    }
    [
        "map/histogram",
        "map/keys",
        "map/values",
        "map/new",
        "map/insert",
        "map/contains-key",
    ]
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn map_operation_contract(
    input_count: usize,
    exact_scalar: bool,
) -> mech_core::OperationContractDeclaration {
    use mech_core::{
        AccessMode, AliasPolicy, ChangeDetectionPolicy, DeliveryMode, ExternalInteraction,
        InputPortLayout, InputPortPolicy, OperationContractDeclaration, OutputConstruction,
        OutputPortPolicy, ShapeRule,
    };
    OperationContractDeclaration {
        inputs: InputPortLayout::Fixed(
            vec![
                InputPortPolicy {
                    access: AccessMode::Read,
                    delivery: DeliveryMode::Signal,
                };
                input_count
            ]
            .into_boxed_slice(),
        ),
        outputs: Box::new([OutputPortPolicy {
            access: AccessMode::Write,
            delivery: DeliveryMode::Signal,
            construction: OutputConstruction::FullWrite {
                shape: ShapeRule::Declared,
            },
            alias: AliasPolicy::NoAlias,
            change_detection: if exact_scalar {
                ChangeDetectionPolicy::ExactScalar
            } else {
                ChangeDetectionPolicy::KernelReported
            },
        }]),
        interaction: ExternalInteraction::Pure,
    }
}

#[cfg(any(feature = "full_source", feature = "standard_compiler"))]
fn assert_map_source_exports(catalog: &FunctionCatalog) {
    for (item, id) in [
        (
            "contains-key",
            mech_core::OperationId::from_name("map/contains-key").raw(),
        ),
        ("new", mech_core::OperationId::from_name("map/new").raw()),
        (
            "insert",
            mech_core::OperationId::from_name("map/insert").raw(),
        ),
        ("histogram", 0x0089_e5df_42d1_3de4),
        ("keys", 0x0054_5bda_103a_f406),
        ("values", 0x009a_fda2_41ea_5663),
    ] {
        let name = format!("map/{item}");
        let operation = mech_core::OperationId::from_name(&name);
        assert_eq!(operation.raw(), id);
        let specializer = catalog.specializer(operation).expect("map specializer");
        assert_eq!(specializer.operation.id, operation);
        assert_eq!(specializer.operation.canonical_name.as_ref(), name.as_str());
        assert_eq!(
            catalog.source_type_declaration(&name),
            Some(&mech_core::maintained_source_type_declaration(&name).unwrap())
        );
        let export = catalog
            .module_export("map", item)
            .expect("map module export");
        assert_eq!(export.operation, operation);
        assert_eq!(export.canonical_name, name);
        assert_eq!(export.exposure, FunctionExposure::ModuleOnly);
        assert_eq!(catalog.exports_for_operation(operation).len(), 1);
        assert_eq!(
            catalog.source_operation_contract(
                &name,
                match item {
                    "new" => 0,
                    "insert" => 3,
                    "contains-key" => 2,
                    _ => 1,
                },
                matches!(item, "keys" | "values" | "contains-key")
            ),
            Some(&map_operation_contract(
                match item {
                    "new" => 0,
                    "insert" => 3,
                    "contains-key" => 2,
                    _ => 1,
                },
                item == "contains-key"
            ))
        );
    }
    assert_eq!(catalog.module_exports("map").len(), 6);
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn assert_collection_text_runtime_additions(catalog: &FunctionCatalog) -> [&'static str; 5] {
    use mech_core::{
        ExecutionTarget, FunctionValueRepresentation as Value, ImplementationMemoryClass,
        OperationId, RuntimeFunctionId, RuntimeFunctionSignature, RuntimeOperationBinding,
        RuntimeOutputAliasPolicy,
    };
    let additions = [
        (
            "sequence/sort-indices",
            "sequence/sort-indices",
            4,
            false,
            "install_sequence_sort_indices",
            "sequence_sort",
            RuntimeFunctionSignature::quaternary(
                Value::AnyValue,
                Value::AnyValue,
                Value::String,
                Value::AnyValue,
                Value::String,
            ),
        ),
        (
            "SequenceValueSortIndices",
            "sequence/sort-indices",
            2,
            false,
            "install_sequence_value_sort_indices",
            "sequence_sort",
            RuntimeFunctionSignature::binary(Value::AnyValue, Value::AnyValue, Value::AnyValue),
        ),
        (
            "table/sort-indices",
            "table/sort-indices",
            2,
            false,
            "install_table_sort_indices",
            "sequence_sort",
            RuntimeFunctionSignature::binary(Value::AnyValue, Value::AnyValue, Value::AnyValue),
        ),
        (
            "text/lines",
            "text/lines",
            1,
            false,
            "install_text_lines",
            "pure_text",
            RuntimeFunctionSignature::unary(Value::AnyValue, Value::AnyValue),
        ),
        (
            "text/join",
            "text/join",
            2,
            true,
            "install_text_join",
            "pure_text",
            RuntimeFunctionSignature::binary(Value::AnyValue, Value::AnyValue, Value::AnyValue),
        ),
    ];
    let factory_names = additions.each_ref().map(|entry| entry.0);
    for (name, operation, arity, scalar, installer, feature, signature) in additions {
        let operation = OperationId::from_name(operation);
        let entry = catalog
            .runtime_entry(RuntimeFunctionId::from_name(name))
            .unwrap_or_else(|| panic!("profile omitted ordinary factory {name}"));
        assert_eq!(entry.name, name);
        assert_eq!(entry.id, RuntimeFunctionId::from_name(name));
        assert_eq!(entry.signature(), signature);
        assert!(
            matches!(entry.operation_binding(), RuntimeOperationBinding::Fixed(ids)
            if ids.as_ref() == [operation])
        );
        assert_eq!(entry.contract_kind(), name);
        assert_eq!(
            entry.output_alias_policy(),
            RuntimeOutputAliasPolicy::DisallowInputAlias
        );
        assert_eq!(
            entry.implementation_memory_class(),
            ImplementationMemoryClass::CanonicalFinalize
        );
        assert_eq!(
            entry.operation_contract(operation),
            Some(&collection_text_operation_contract(arity, scalar))
        );
        assert!(entry.supports_target(ExecutionTarget::DirectRuntime));
        #[cfg(feature = "native-plan")]
        {
            assert!(entry.supports_target(ExecutionTarget::Native));
            let linkage = entry
                .native_linkage
                .as_ref()
                .expect("ordinary factory native linkage");
            assert_eq!(linkage.package, "mech-engine");
            assert_eq!(linkage.crate_name, "mech_engine");
            assert_eq!(
                linkage.installer_path,
                format!("mech_engine::__mech_native::{installer}")
            );
            let mut features = vec![feature, "native-link", "runtime"];
            if name == "sequence/sort-indices" {
                features.push("string"); // The two direction ports are concrete Strings.
            }
            features.sort_unstable();
            assert_eq!(linkage.cargo_features, features);
        }
        #[cfg(not(feature = "native-plan"))]
        let _ = (installer, feature);
    }
    factory_names
}

#[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
fn collection_text_operation_contract(
    arity: usize,
    scalar: bool,
) -> mech_core::OperationContractDeclaration {
    use mech_core::{
        AccessMode, AliasPolicy, ChangeDetectionPolicy, DeliveryMode, ExternalInteraction,
        InputPortLayout, InputPortPolicy, OperationContractDeclaration, OutputConstruction,
        OutputPortPolicy, ShapeRule,
    };
    OperationContractDeclaration {
        inputs: InputPortLayout::Fixed(
            vec![
                InputPortPolicy {
                    access: AccessMode::Read,
                    delivery: DeliveryMode::Signal,
                };
                arity
            ]
            .into_boxed_slice(),
        ),
        outputs: Box::new([OutputPortPolicy {
            access: AccessMode::Write,
            delivery: DeliveryMode::Signal,
            construction: OutputConstruction::FullWrite {
                shape: ShapeRule::Declared,
            },
            alias: AliasPolicy::NoAlias,
            change_detection: if scalar {
                ChangeDetectionPolicy::ExactScalar
            } else {
                ChangeDetectionPolicy::KernelReported
            },
        }]),
        interaction: ExternalInteraction::Pure,
    }
}

#[cfg(any(feature = "full_source", feature = "standard_compiler"))]
fn assert_collection_text_source_exports(catalog: &FunctionCatalog) {
    for (module, item, arity, scalar) in [
        ("sequence", "sort-indices", 4, false),
        ("text", "lines", 1, false),
        ("text", "join", 2, true),
    ] {
        let name = format!("{module}/{item}");
        let operation = mech_core::OperationId::from_name(&name);
        let specializer = catalog
            .specializer(operation)
            .expect("ordinary specializer");
        assert_eq!(specializer.operation.id, operation);
        assert_eq!(specializer.operation.canonical_name.as_ref(), name.as_str());
        assert_eq!(
            catalog.source_type_declaration(&name),
            Some(&mech_core::maintained_source_type_declaration(&name).unwrap())
        );
        let export = catalog
            .module_export(module, item)
            .expect("ordinary module export");
        assert_eq!(export.operation, operation);
        assert_eq!(export.canonical_name, name);
        assert_eq!(export.exposure, FunctionExposure::ModuleOnly);
        assert_eq!(
            catalog.exports_for_operation(operation).len(),
            if module == "sequence" { 2 } else { 1 }
        );
        assert_eq!(
            catalog.source_operation_contract(&name, arity, !scalar),
            Some(&collection_text_operation_contract(arity, scalar))
        );
    }
    assert_eq!(catalog.module_exports("text").len(), 6);
    assert_eq!(catalog.module_exports("sequence").len(), 2);
}

#[cfg(any(feature = "full_source", feature = "standard_compiler"))]
fn assert_pure_text_source_exports(catalog: &FunctionCatalog) {
    let additions = [
        ("number", "format"),
        ("number", "parse-u64"),
        ("sequence", "length"),
    ];
    for (module, item) in additions
        .into_iter()
        .chain(text_and_radix::FACTORIES.map(|(name, _)| name.split_once('/').unwrap()))
    {
        let name = format!("{module}/{item}");
        let operation = mech_core::OperationId::from_name(&name);
        assert!(
            catalog.specializer(operation).is_some(),
            "missing {name} specializer"
        );
        let export = catalog.module_export(module, item).unwrap();
        assert_eq!(export.operation, operation);
        assert_eq!(export.canonical_name, name);
        assert_eq!(export.exposure, FunctionExposure::ModuleOnly);
        assert_eq!(
            catalog.exports_for_operation(operation).len(),
            if module == "sequence" { 2 } else { 1 },
            "{name} has unexpected exposures"
        );
    }
}

#[cfg(all(feature = "standard_compiler", not(feature = "full_compiler")))]
fn assert_standard_compiler_surface(catalog: &FunctionCatalog) {
    assert_bits_exports(catalog);
    assert_pure_text_source_exports(catalog);
    assert_map_source_exports(catalog);
    assert_collection_text_source_exports(catalog);
    assert_exp_export(catalog);
    assert_eq!(
        catalog.runtime_factory_count(),
        EXPECTED_STANDARD_COMPILER_RUNTIME_FACTORIES + assert_added_factories(catalog)
    );
    assert_eq!(
        retained_runtime_surface_digest(catalog),
        EXPECTED_STANDARD_COMPILER_RUNTIME_SURFACE_DIGEST
    );
    assert_eq!(
        catalog.specializer_count(),
        EXPECTED_STANDARD_SOURCE_SPECIALIZERS
            + SORT_AND_SUM_OPERATIONS.len()
            + ADDITIONAL_MODULE_OPERATIONS
    );
}

#[cfg(feature = "compiler")]
fn assert_runtime_catalog_is_a_compiler_subset(
    runtime: &FunctionCatalog,
    compiler: &FunctionCatalog,
) {
    for entry in runtime.runtime_entries() {
        let compiled = compiler
            .runtime_entry(entry.id)
            .unwrap_or_else(|| panic!("compiler catalog omitted runtime factory {}", entry.name));
        assert_eq!(compiled.name, entry.name);
    }
}

fn with_catalog_test_stack(test: impl FnOnce() + Send + 'static) {
    let _guard = CATALOG_TEST_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let test = std::thread::Builder::new()
        .name("stdlib-profile-contract".to_string())
        // Native-linkage registration now follows the complete owner-local
        // factory surface.  Keep the contract test isolated from the small
        // platform default thread stack while it constructs that catalog.
        // Match the exhaustive native-linkage fixture: all-features expands
        // the owner-local catalog far beyond the frozen standard profile.
        .stack_size(64 * 1024 * 1024)
        .spawn(test)
        .expect("profile contract thread must spawn");
    if let Err(payload) = test.join() {
        std::panic::resume_unwind(payload);
    }
}

#[test]
fn distribution_size_report_catalog_counts() {
    with_catalog_test_stack(|| {
        #[cfg(feature = "source")]
        let catalog = mech_stdlib::source_catalog();
        #[cfg(not(feature = "source"))]
        let catalog = mech_stdlib::runtime_catalog();
        let runtime_factory_count = catalog.runtime_factory_count();
        let runtime_surface_digest = canonical_runtime_surface_digest(&catalog);

        println!(
            "MECH_CATALOG_COUNTS\t{}\t{}\t{}",
            runtime_factory_count,
            catalog.specializer_count(),
            runtime_surface_digest,
        );

        // Distribution snapshots may advance for exact retained additions,
        // but every predecessor factory identity must remain unchanged.
        #[cfg(any(feature = "full_runtime", feature = "standard_compiler"))]
        if let Ok(expected) = std::env::var("MECH_EXPECT_PRE_WORD_MAP_RUNTIME_SURFACE_DIGEST") {
            let additions = assert_added_factories(&catalog);
            let mut retained = catalog
                .runtime_entries()
                .filter(|entry| {
                    !added_factory(&entry.name)
                        && !matches!(
                            entry.name.as_str(),
                            "map/new" | "map/insert" | "map/contains-key"
                        )
                })
                .map(|entry| format!("{}\t{}\n", id_hex(entry.id.raw()), entry.name))
                .collect::<Vec<_>>();
            // map/new, map/insert and map/contains-key also postdate
            // the distribution predecessor.
            assert_eq!(runtime_factory_count - retained.len(), additions + 3);
            let expected_count = std::env::var("MECH_EXPECT_PRE_WORD_MAP_RUNTIME_FACTORY_COUNT")
                .unwrap()
                .parse::<usize>()
                .unwrap();
            assert_eq!(retained.len(), expected_count);
            retained.sort();
            let digest = Sha256::digest(retained.concat().as_bytes())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            assert_eq!(digest, expected);
            let expected_source =
                std::env::var("MECH_EXPECT_PRE_WORD_MAP_SOURCE_SPECIALIZER_COUNT")
                    .unwrap()
                    .parse::<usize>()
                    .unwrap();
            for name in SORT_AND_SUM_OPERATIONS
                .into_iter()
                .chain(["math/exp"])
                .chain(text_and_radix::FACTORIES.map(|(name, _)| name))
            {
                let id = mech_core::OperationId::from_name(name);
                assert!(
                    catalog.specializer(id).is_some(),
                    "missing {name} specializer"
                );
            }
            assert_eq!(
                catalog.specializer_count(),
                expected_source + 3 + SORT_AND_SUM_OPERATIONS.len() + ADDITIONAL_MODULE_OPERATIONS
            );
        }

        if let Ok(expected) = std::env::var("MECH_EXPECT_RUNTIME_FACTORY_COUNT") {
            assert_eq!(runtime_factory_count, expected.parse::<usize>().unwrap());
        }
        if let Ok(expected) = std::env::var("MECH_EXPECT_RUNTIME_SURFACE_DIGEST") {
            assert_eq!(runtime_surface_digest, expected);
        }
        if let Ok(expected) = std::env::var("MECH_EXPECT_SOURCE_SPECIALIZER_COUNT") {
            assert_eq!(
                catalog.specializer_count(),
                expected.parse::<usize>().unwrap(),
            );
        }
        if let Ok(expected) = std::env::var("MECH_EXPECT_INTRINSIC_COUNT") {
            assert_eq!(
                catalog.intrinsic_specializer_count(),
                expected.parse::<usize>().unwrap(),
            );
        }
        if let Ok(expected) = std::env::var("MECH_EXPECT_PRELUDE_COUNT") {
            assert_eq!(
                catalog
                    .all_exports()
                    .filter(|export| export.exposure == FunctionExposure::Prelude)
                    .count(),
                expected.parse::<usize>().unwrap(),
            );
        }
        if let Ok(expected) = std::env::var("MECH_EXPECT_MODULE_EXPORT_COUNT") {
            assert_eq!(
                catalog
                    .all_exports()
                    .filter(|export| export.module.is_some() && export.item.is_some())
                    .count(),
                expected.parse::<usize>().unwrap(),
            );
        }
        if let Ok(expected) = std::env::var("MECH_EXPECT_TOTAL_EXPORT_COUNT") {
            assert_eq!(
                catalog.all_exports().len(),
                expected.parse::<usize>().unwrap(),
            );
        }
    });
}

#[cfg(feature = "full_runtime")]
fn frozen_runtime_surface() -> BTreeMap<String, String> {
    let frozen: FrozenRuntimeSurface =
        serde_json::from_slice(RUNTIME_SURFACE).expect("frozen runtime surface must be valid JSON");
    assert_eq!(
        frozen.runtime_factories.len(),
        EXPECTED_RUNTIME_FACTORIES - 3
    );
    frozen
        .runtime_factories
        .into_iter()
        .map(|entry| (entry.id_hex, entry.name))
        .collect()
}

#[cfg(feature = "full_runtime")]
fn assert_runtime_surface(catalog: &FunctionCatalog) {
    assert_map_runtime_additions(catalog);
    assert_collection_text_runtime_additions(catalog);
    let count = catalog.runtime_factory_count() - assert_added_factories(catalog);
    let retained = retained_runtime_surface_digest(catalog);
    #[cfg(feature = "full_source")]
    if count == EXPECTED_SOURCE_ENABLED_RUNTIME_FACTORIES {
        assert_eq!(
            pre_bits_runtime_surface_digest(catalog),
            EXPECTED_PRE_BITS_SOURCE_ENABLED_RUNTIME_SURFACE_DIGEST
        );
        assert_eq!(
            retained, EXPECTED_SOURCE_ENABLED_RUNTIME_SURFACE_DIGEST,
            "source-enabled runtime catalog diverged from its frozen contract",
        );
        return;
    }
    if count == EXPECTED_EXTENDED_RUNTIME_FACTORIES {
        assert_eq!(
            retained, EXPECTED_EXTENDED_RUNTIME_SURFACE_DIGEST,
            "extended runtime catalog diverged from the exhaustive all-features contract",
        );
        return;
    }

    assert_eq!(
        count, EXPECTED_RUNTIME_FACTORIES,
        "selected runtime catalog is neither the frozen standard nor exhaustive profile",
    );

    assert_eq!(
        pre_bits_runtime_surface_digest(catalog),
        EXPECTED_PRE_BITS_RUNTIME_SURFACE_DIGEST
    );
    let expected = frozen_runtime_surface();
    let actual = catalog
        .runtime_entries()
        .filter(|entry| {
            !added_factory(&entry.name)
                && !matches!(
                    entry.name.as_str(),
                    "map/new" | "map/insert" | "map/contains-key"
                )
        })
        .map(|entry| (id_hex(entry.id.raw()), entry.name.clone()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(
        actual, expected,
        "runtime catalog diverged from the standard-linked-dynamic-shape contract"
    );

    let digest = Sha256::digest(RUNTIME_SURFACE)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    assert_eq!(digest, EXPECTED_RUNTIME_SURFACE_FILE_SHA256);
}

#[cfg(any(feature = "full_source", feature = "full_compiler"))]
fn assert_source_runtime_surface(
    catalog: &FunctionCatalog,
    expected_count: usize,
    expected_digest: &str,
) {
    assert_eq!(
        catalog.runtime_factory_count(),
        expected_count + assert_added_factories(catalog)
    );
    #[cfg(feature = "full_compiler")]
    assert_eq!(
        pre_bits_runtime_surface_digest(catalog),
        EXPECTED_PRE_BITS_FULL_COMPILER_RUNTIME_SURFACE_DIGEST
    );
    assert_eq!(retained_runtime_surface_digest(catalog), expected_digest);

    let actual = catalog
        .runtime_entries()
        .map(|entry| (id_hex(entry.id.raw()), entry.name.clone()))
        .collect::<BTreeMap<_, _>>();
    for (id, name) in frozen_runtime_surface() {
        assert_eq!(
            actual.get(&id),
            Some(&name),
            "source-capable catalog changed or omitted frozen runtime factory {name}",
        );
    }
}

#[cfg(feature = "full_source")]
fn assert_source_surface(catalog: &FunctionCatalog) {
    assert_bits_exports(catalog);
    assert_pure_text_source_exports(catalog);
    assert_map_source_exports(catalog);
    assert_collection_text_source_exports(catalog);
    assert_exp_export(catalog);
    assert_eq!(
        catalog.specializer_count(),
        EXPECTED_NAMED_SPECIALIZERS + ADDITIONAL_MODULE_OPERATIONS
    );
    assert_eq!(
        catalog.intrinsic_specializer_count(),
        EXPECTED_INTRINSIC_SPECIALIZERS
    );
    assert_eq!(
        catalog.all_exports().len(),
        EXPECTED_ALL_EXPORTS + ADDITIONAL_MODULE_OPERATIONS
    );
    assert_eq!(
        catalog
            .all_exports()
            .filter(|export| export.exposure == FunctionExposure::Prelude)
            .count(),
        EXPECTED_PRELUDE_EXPORTS,
    );

    let frozen: FrozenSourceSurface =
        serde_json::from_str(SOURCE_SURFACE).expect("frozen source surface must be valid JSON");

    let mut actual_specializers = catalog
        .all_specializers()
        .filter(|entry| {
            !is_bits_factory(entry.operation.canonical_name.as_ref())
                && entry.operation.canonical_name.as_ref() != "math/exp"
                && !is_text_or_radix_factory(&entry.operation.canonical_name)
                && !matches!(
                    entry.operation.canonical_name.as_ref(),
                    "map/new" | "map/insert" | "map/contains-key"
                )
        })
        .map(|entry| FrozenSpecializer {
            name: entry.operation.canonical_name.to_string(),
            id_hex: id_hex(entry.operation.id.raw()),
        })
        .collect::<Vec<_>>();
    actual_specializers
        .sort_by(|left, right| (&left.name, &left.id_hex).cmp(&(&right.name, &right.id_hex)));
    assert_eq!(actual_specializers, frozen.full_source_specializers);

    let mut actual_prelude = catalog
        .all_specializers()
        .filter(|entry| {
            catalog
                .exports_for_operation(entry.operation.id)
                .iter()
                .any(|export| export.exposure == FunctionExposure::Prelude)
        })
        .map(|entry| FrozenSpecializer {
            name: entry.operation.canonical_name.to_string(),
            id_hex: id_hex(entry.operation.id.raw()),
        })
        .collect::<Vec<_>>();
    actual_prelude
        .sort_by(|left, right| (&left.name, &left.id_hex).cmp(&(&right.name, &right.id_hex)));
    assert_eq!(actual_prelude.len(), EXPECTED_PRELUDE_EXPORTS);
    assert_eq!(actual_prelude, frozen.prelude_source_specializers);

    let mut actual_modules = catalog
        .all_exports()
        .filter(|export| {
            !is_bits_factory(&export.canonical_name)
                && export.canonical_name != "math/exp"
                && !is_text_or_radix_factory(&export.canonical_name)
                && !matches!(
                    export.canonical_name.as_str(),
                    "map/new" | "map/insert" | "map/contains-key"
                )
        })
        .filter_map(|export| match (&export.module, &export.item) {
            (Some(module), Some(item)) => Some(FrozenModuleExport {
                module: module.clone(),
                item: item.clone(),
                canonical_name: export.canonical_name.clone(),
                id_hex: id_hex(export.operation.raw()),
            }),
            (None, None) => None,
            _ => panic!("validated export has a partial module/item pair"),
        })
        .collect::<Vec<_>>();
    actual_modules.sort_by(|left, right| {
        (&left.module, &left.item, &left.canonical_name).cmp(&(
            &right.module,
            &right.item,
            &right.canonical_name,
        ))
    });
    assert_eq!(actual_modules.len() + 3, EXPECTED_MODULE_EXPORTS);
    assert_eq!(actual_modules, frozen.module_exports);
}

#[cfg(feature = "full_runtime")]
#[test]
fn selected_runtime_matches_a_frozen_runtime_surface() {
    with_catalog_test_stack(|| {
        let catalog = mech_stdlib::runtime_catalog();
        assert_runtime_surface(&catalog);
        assert_eq!(catalog.specializer_count(), 0);
        assert_eq!(catalog.intrinsic_specializer_count(), 0);
        assert_eq!(catalog.all_exports().len(), 0);
    });
}

#[cfg(all(feature = "full_source", not(feature = "full_compiler")))]
#[test]
fn selected_source_matches_the_frozen_source_surface() {
    with_catalog_test_stack(|| {
        let catalog = mech_stdlib::source_catalog();
        assert_source_runtime_surface(
            &catalog,
            EXPECTED_FULL_SOURCE_RUNTIME_FACTORIES,
            EXPECTED_FULL_SOURCE_RUNTIME_SURFACE_DIGEST,
        );
        assert_source_surface(&catalog);
    });
}

#[cfg(feature = "full_compiler")]
#[test]
fn selected_compiler_closes_the_emitted_factory_surface() {
    with_catalog_test_stack(|| {
        let runtime = mech_stdlib::runtime_catalog();
        assert_runtime_surface(&runtime);
        let catalog = mech_stdlib::source_catalog();
        assert_runtime_catalog_is_a_compiler_subset(&runtime, &catalog);
        assert_source_runtime_surface(
            &catalog,
            EXPECTED_FULL_COMPILER_RUNTIME_FACTORIES,
            EXPECTED_FULL_COMPILER_RUNTIME_SURFACE_DIGEST,
        );
        assert_source_surface(&catalog);
    });
}

#[cfg(all(feature = "standard_compiler", not(feature = "full_compiler")))]
#[test]
fn standard_compiler_closes_the_emitted_factory_surface() {
    with_catalog_test_stack(|| {
        let runtime = mech_stdlib::runtime_catalog();
        let catalog = mech_stdlib::source_catalog();
        assert_runtime_catalog_is_a_compiler_subset(&runtime, &catalog);
        assert_standard_compiler_surface(&catalog);
    });
}

#[cfg(all(feature = "standard_compiler", not(feature = "full_compiler")))]
#[test]
fn standard_profile_executes_words_without_wider_integer_factories() {
    use mech_core::{
        ExecutionTarget, FunctionInvocation, IntegerWidth, OperationId,
        ResolvedOperationDescriptor, RuntimeFunctionId, SchemaBody, SpecializedFunction, ValueCell,
        ValueDataDraft,
    };
    with_catalog_test_stack(|| {
        let catalog = mech_stdlib::source_catalog();
        for (name, words, expected) in [
            ("bits/not", vec![0], u64::MAX),
            ("bits/trailing-zeros", vec![0], 64),
            ("bits/count-ones", vec![u64::MAX], 64),
            ("bits/shift-right-wrap", vec![1 << 63, 63], 1),
            ("bits/wrapping-add", vec![u64::MAX, 1], 0),
        ] {
            let cell = |word| {
                ValueCell::from_schema_data(
                    SchemaBody::UnsignedInteger(IntegerWidth::W64),
                    ValueDataDraft::U64(word),
                )
                .unwrap()
            };
            let inputs = words.into_iter().map(cell).collect::<Vec<_>>();
            let output = cell(0);
            let invocation = match inputs.as_slice() {
                [first] => FunctionInvocation::unary(output.clone(), first.clone()),
                [first, second] => {
                    FunctionInvocation::binary(output.clone(), first.clone(), second.clone())
                }
                _ => unreachable!(),
            };
            let operation = OperationId::from_name(name);
            let entry = catalog
                .runtime_entry(RuntimeFunctionId::from_name(name))
                .unwrap();
            let parts = entry
                .bind_resolved_invocation(operation, ExecutionTarget::DirectRuntime, invocation)
                .unwrap();
            let function = SpecializedFunction::syntax_directed(
                parts,
                ResolvedOperationDescriptor::from_name(
                    name,
                    entry.operation_contract(operation).unwrap().clone(),
                )
                .unwrap(),
                entry.id,
                ExecutionTarget::DirectRuntime,
                entry.implementation_memory_class(),
            )
            .unwrap();
            function.instance().solve_result().unwrap();
            assert_eq!(
                output.snapshot().unwrap().canonical_data_draft().unwrap(),
                ValueDataDraft::U64(expected)
            );
        }
    });
}
