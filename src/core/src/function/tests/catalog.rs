use super::*;
use crate::{
    AccessMode, AliasPolicy, BoundCall, ChangeDetectionPolicy, DeliveryMode, ExternalInteraction,
    FunctionValueRepresentation, InputPortLayout, InputPortPolicy, KindExpr, MechFunctionImpl,
    OperationContractDeclaration, OutputConstruction, OutputPortPolicy,
    ResolvedOperationDescriptor, SchemaBody, ShapeRule, SpecializationContext,
    SpecializationInvocation, SpecializedFunction, ValueCell,
};
use core::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

static INDEX_COPY_CONTRACT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| OperationContractDeclaration {
        inputs: InputPortLayout::Fixed(
            vec![InputPortPolicy {
                access: AccessMode::Read,
                delivery: DeliveryMode::Signal,
            }]
            .into_boxed_slice(),
        ),
        outputs: vec![OutputPortPolicy {
            access: AccessMode::Write,
            delivery: DeliveryMode::Signal,
            construction: OutputConstruction::FullWrite {
                shape: ShapeRule::SameAsInput { input: 0 },
            },
            alias: AliasPolicy::NoAlias,
            change_detection: ChangeDetectionPolicy::AlwaysChanged,
        }]
        .into_boxed_slice(),
        interaction: ExternalInteraction::Pure,
    });

static WRONG_ARITY_CONTRACT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| OperationContractDeclaration {
        inputs: InputPortLayout::Fixed(Box::new([])),
        outputs: INDEX_COPY_CONTRACT.outputs.clone(),
        interaction: ExternalInteraction::Pure,
    });

static READ_MODIFY_WRITE_CONTRACT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| OperationContractDeclaration {
        inputs: InputPortLayout::Fixed(
            vec![
                InputPortPolicy {
                    access: AccessMode::Read,
                    delivery: DeliveryMode::Signal,
                },
                InputPortPolicy {
                    access: AccessMode::Read,
                    delivery: DeliveryMode::Signal,
                },
            ]
            .into_boxed_slice(),
        ),
        outputs: vec![OutputPortPolicy {
            access: AccessMode::ReadWrite,
            delivery: DeliveryMode::Signal,
            construction: OutputConstruction::ReadModifyWrite {
                base_input: 0,
                regions: crate::RegionPolicy::WholeValue,
            },
            alias: AliasPolicy::MayAlias { input: 0 },
            change_detection: ChangeDetectionPolicy::KernelReported,
        }]
        .into_boxed_slice(),
        interaction: ExternalInteraction::Pure,
    });

struct CatalogTestFunction;

impl MechFunctionImpl for CatalogTestFunction {
    fn solve_managed(
        &self,
        _frame: &mut crate::KernelMemoryFrame<'_>,
        _services: &mut dyn crate::MechExecutionServices,
    ) -> MResult<crate::ReactiveSolveStatus> {
        (|| -> MResult<()> { Ok(()) })()?;
        Ok(crate::ReactiveSolveStatus::Changed)
    }

    fn to_string(&self) -> String {
        "CatalogTestFunction".into()
    }
}

#[cfg(feature = "semantic-compiler")]
impl crate::MechFunctionCompiler for CatalogTestFunction {
    fn compile(
        &self,
        _context: &mut dyn crate::BytecodeCompilerContext,
    ) -> MResult<crate::Register> {
        Ok(0)
    }
}

static FACTORY_CALLS: AtomicUsize = AtomicUsize::new(0);
static WRONG_CONTRACT_FACTORY_CALLS: AtomicUsize = AtomicUsize::new(0);

struct IndexUnaryFactory;

impl MechFunctionFactory for IndexUnaryFactory {
    fn implementation_memory_class() -> crate::ImplementationMemoryClass {
        crate::ImplementationMemoryClass::NoAdditionalScratch
    }

    const SIGNATURE: RuntimeFunctionSignature = RuntimeFunctionSignature::unary(
        FunctionValueRepresentation::Index,
        FunctionValueRepresentation::Index,
    );

    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(&INDEX_COPY_CONTRACT)
    }

    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        FACTORY_CALLS.fetch_add(1, Ordering::SeqCst);
        invocation.expect_unary()?;
        Ok(Box::new(CatalogTestFunction))
    }
}

struct WrongContractFactory;

impl MechFunctionFactory for WrongContractFactory {
    fn implementation_memory_class() -> crate::ImplementationMemoryClass {
        crate::ImplementationMemoryClass::NoAdditionalScratch
    }

    const SIGNATURE: RuntimeFunctionSignature = IndexUnaryFactory::SIGNATURE;

    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(&WRONG_ARITY_CONTRACT)
    }

    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        WRONG_CONTRACT_FACTORY_CALLS.fetch_add(1, Ordering::SeqCst);
        invocation.expect_unary()?;
        Ok(Box::new(CatalogTestFunction))
    }
}

struct DuplicateIndexUnaryFactory;

impl MechFunctionFactory for DuplicateIndexUnaryFactory {
    fn implementation_memory_class() -> crate::ImplementationMemoryClass {
        crate::ImplementationMemoryClass::NoAdditionalScratch
    }

    const SIGNATURE: RuntimeFunctionSignature = IndexUnaryFactory::SIGNATURE;

    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(&INDEX_COPY_CONTRACT)
    }

    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        invocation.expect_unary()?;
        Ok(Box::new(CatalogTestFunction))
    }
}

struct AnyUnaryFactory;

impl MechFunctionFactory for AnyUnaryFactory {
    fn implementation_memory_class() -> crate::ImplementationMemoryClass {
        crate::ImplementationMemoryClass::NoAdditionalScratch
    }

    const SIGNATURE: RuntimeFunctionSignature = RuntimeFunctionSignature::unary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
    );

    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        invocation.expect_unary()?;
        Ok(Box::new(CatalogTestFunction))
    }
}

struct ReadModifyWriteUnaryFactory;

impl MechFunctionFactory for ReadModifyWriteUnaryFactory {
    fn implementation_memory_class() -> crate::ImplementationMemoryClass {
        crate::ImplementationMemoryClass::NoAdditionalScratch
    }

    const SIGNATURE: RuntimeFunctionSignature = RuntimeFunctionSignature::unary(
        FunctionValueRepresentation::Index,
        FunctionValueRepresentation::Index,
    );

    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(&READ_MODIFY_WRITE_CONTRACT)
    }

    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        invocation.expect_unary()?;
        Ok(Box::new(CatalogTestFunction))
    }
}

struct TestSpecializer;

impl CanonicalFunctionSpecializer for TestSpecializer {
    fn specialize_invocation(
        &self,
        _invocation: &SpecializationInvocation,
        _context: &mut SpecializationContext<'_>,
    ) -> MResult<SpecializedFunction> {
        unreachable!("catalog indexing tests do not invoke source specialization")
    }
}

fn specializer() -> Arc<dyn CanonicalFunctionSpecializer> {
    Arc::new(TestSpecializer)
}

fn type_declaration() -> FunctionTypeDeclaration {
    FunctionTypeDeclaration::from_schemes(vec![
        KindScheme::new(
            Box::new([]),
            Box::new([]),
            InputKindScheme::Fixed(Box::new([])),
            vec![KindExpr::Index].into_boxed_slice(),
            Box::new([]),
        )
        .unwrap(),
    ])
}

fn contract(alias: RuntimeOutputAliasPolicy) -> RuntimeFunctionContract {
    RuntimeFunctionContract::no_matrix(alias)
}

fn export(name: &str, module: &str, item: &str) -> FunctionExport {
    FunctionExport {
        operation: OperationId::from_name(name),
        canonical_name: name.into(),
        module: Some(module.into()),
        item: Some(item.into()),
        exposure: FunctionExposure::ModuleOnly,
    }
}

fn runtime_entry(id: RuntimeFunctionId, name: &str) -> RuntimeFunctionEntry {
    RuntimeFunctionEntry {
        id,
        name: name.into(),
        invocation_factory: IndexUnaryFactory::new_invocation,
        signature: IndexUnaryFactory::SIGNATURE,
        contract: contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
        operation_contract: None,
        operation_binding: RuntimeOperationBinding::CompilerResolved(RuntimeFamilyId::from_name(
            name,
        )),
        execution_targets: ExecutionTargetSet::DIRECT_RUNTIME,
        implementation_memory: ImplementationMemoryClass::NoAdditionalScratch,
        #[cfg(feature = "native-plan")]
        native_linkage: None,
    }
}

#[test]
fn self_named_family_and_extended_candidates_keep_the_same_order() {
    let family = RuntimeFamilyId::from_raw(10);
    let selector = RuntimeBindingSelector::CompilerFamily(family);
    let member = |id| {
        let mut entry = runtime_entry(RuntimeFunctionId::from_raw(id), "test-member");
        entry.operation_binding = RuntimeOperationBinding::CompilerResolved(family);
        entry
    };
    let ids = |catalog: &FunctionCatalog, target| {
        catalog.runtime_entries_for_binding(selector, target)
            .map(|entry| entry.id.raw())
            .collect::<Vec<_>>()
    };

    let mut builder = FunctionCatalogBuilder::new();
    builder.insert_runtime_entry(member(10)).unwrap();
    let single = builder.build().unwrap();
    assert!(!single.runtime_by_binding.contains_key(&selector));
    assert_eq!(ids(&single, ExecutionTarget::DirectRuntime), [10]);
    assert!(ids(&single, ExecutionTarget::Native).is_empty());

    let mut builder = FunctionCatalogBuilder::from_catalog(&single);
    for id in [12, 8] {
        builder.insert_runtime_entry(member(id)).unwrap();
    }
    let extended = builder.build().unwrap();
    assert_eq!(ids(&extended, ExecutionTarget::DirectRuntime), [8, 10, 12]);
    let rebuilt = FunctionCatalogBuilder::from_catalog(&extended).build().unwrap();
    assert_eq!(ids(&rebuilt, ExecutionTarget::DirectRuntime), [8, 10, 12]);
    assert!(rebuilt.runtime_entries_for_binding(
        RuntimeBindingSelector::CompilerFamily(RuntimeFamilyId::from_raw(8)),
        ExecutionTarget::DirectRuntime,
    ).next().is_none());
}

#[test]
fn stable_operation_and_runtime_ids_are_preserved() {
    assert_eq!(
        OperationId::from_name("math/add").raw(),
        0x00cc_5290_41cb_60c3
    );
    assert_eq!(
        RuntimeFunctionId::from_name("AddSS<f64>").raw(),
        0x000a_2c77_6884_86f3
    );
}

#[test]
fn runtime_ids_reject_collisions_and_duplicate_registrations() {
    let mut builder = FunctionCatalogBuilder::new();
    let id = RuntimeFunctionId::from_raw(42);
    builder
        .insert_runtime_entry(runtime_entry(id, "first"))
        .unwrap();

    let collision = builder
        .insert_runtime_entry(runtime_entry(id, "second"))
        .unwrap_err();
    assert_eq!(collision.kind_name(), "FunctionCatalogRuntimeIdCollision");

    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory::<IndexUnaryFactory>(
            "IndexUnary",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            RuntimeFamilyId::from_name("IndexUnary"),
        )
        .unwrap();
    let duplicate = builder
        .insert_runtime_factory::<IndexUnaryFactory>(
            "IndexUnary",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            RuntimeFamilyId::from_name("IndexUnary"),
        )
        .unwrap_err();
    assert_eq!(
        duplicate.kind_name(),
        "FunctionCatalogDuplicateRuntimeFactory"
    );
}

#[test]
fn runtime_entries_preserve_the_factory_memory_class() {
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory::<IndexUnaryFactory>(
            "IndexUnaryMemoryClass",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            RuntimeFamilyId::from_name("IndexUnaryMemoryClass"),
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let entry = catalog
        .runtime_entry(RuntimeFunctionId::from_name("IndexUnaryMemoryClass"))
        .unwrap();
    assert_eq!(
        entry.implementation_memory_class(),
        ImplementationMemoryClass::NoAdditionalScratch
    );
}

#[test]
fn duplicate_exact_operation_target_signatures_are_rejected() {
    let operation = OperationId::from_name("test/index-copy");
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory_with_semantic_contract::<IndexUnaryFactory>(
            "IndexUnaryPrimary",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            operation,
            &INDEX_COPY_CONTRACT,
        )
        .unwrap();
    let duplicate = builder
        .insert_runtime_factory_with_semantic_contract::<DuplicateIndexUnaryFactory>(
            "IndexUnaryDuplicate",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            operation,
            &INDEX_COPY_CONTRACT,
        )
        .unwrap_err();

    assert_eq!(
        duplicate.kind_name(),
        "FunctionCatalogDuplicateRuntimeCapability"
    );
}

#[test]
fn extending_a_catalog_preserves_collision_order_and_recovers_after_failed_insertions() {
    fn fixed_entry(
        id: RuntimeFunctionId,
        name: &str,
        operations: &[OperationId],
        targets: ExecutionTargetSet,
    ) -> RuntimeFunctionEntry {
        let mut entry = runtime_entry(id, name);
        entry.operation_binding =
            RuntimeOperationBinding::fixed(operations.iter().copied()).unwrap();
        entry.operation_contract = Some(&INDEX_COPY_CONTRACT);
        entry.execution_targets = targets;
        entry
    }

    let mut names = ["first", "second"];
    names.sort_by_key(|name| RuntimeFunctionId::from_name(name));
    let [first_name, second_name] = names;
    let first_id = RuntimeFunctionId::from_name(first_name);
    let second_id = RuntimeFunctionId::from_name(second_name);
    let recovered_id = RuntimeFunctionId::from_name("recovered");
    let first = OperationId::from_raw(2);
    let second = OperationId::from_raw(1);
    let third = OperationId::from_raw(3);
    let fourth = OperationId::from_raw(4);
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_entry(fixed_entry(
            first_id,
            first_name,
            &[first],
            ExecutionTargetSet::DIRECT_RUNTIME,
        ))
        .unwrap();
    builder
        .insert_runtime_entry(fixed_entry(
            second_id,
            second_name,
            &[second],
            ExecutionTargetSet::RESIDENT_CPU,
        ))
        .unwrap();
    let catalog = builder.build().unwrap();
    let mut builder = FunctionCatalogBuilder::from_catalog(&catalog);

    let error = builder
        .insert_runtime_entry(fixed_entry(
            recovered_id,
            "overlapping",
            &[first, second],
            ExecutionTargetSet::DIRECT_RUNTIME.with(ExecutionTarget::ResidentCpu),
        ))
        .unwrap_err();
    let duplicate = error
        .kind_as::<FunctionCatalogDuplicateRuntimeCapability>()
        .unwrap();
    assert_eq!(duplicate.existing_name, first_name);
    assert_eq!(duplicate.operation, first);
    assert_eq!(duplicate.target, ExecutionTarget::DirectRuntime);

    builder
        .insert_runtime_entry(fixed_entry(
            recovered_id,
            "recovered",
            &[third],
            ExecutionTargetSet::DIRECT_RUNTIME,
        ))
        .unwrap();
    let error = builder
        .insert_runtime_entry(fixed_entry(
            first_id,
            "colliding-id",
            &[fourth],
            ExecutionTargetSet::DIRECT_RUNTIME,
        ))
        .unwrap_err();
    assert_eq!(error.kind_name(), "FunctionCatalogRuntimeIdCollision");
    builder
        .insert_runtime_entry(fixed_entry(
            RuntimeFunctionId::from_name("after-id-collision"),
            "after-id-collision",
            &[fourth],
            ExecutionTargetSet::DIRECT_RUNTIME,
        ))
        .unwrap();
    let error = builder
        .insert_runtime_entry(fixed_entry(
            RuntimeFunctionId::from_name("duplicate"),
            "duplicate",
            &[fourth],
            ExecutionTargetSet::DIRECT_RUNTIME,
        ))
        .unwrap_err();
    assert_eq!(
        error
            .kind_as::<FunctionCatalogDuplicateRuntimeCapability>()
            .unwrap()
            .existing_name,
        "after-id-collision"
    );
    let family = RuntimeFamilyId::from_raw(first.raw());
    for id in [8, 6, 7] {
        let mut entry = runtime_entry(RuntimeFunctionId::from_raw(id), "bridge");
        entry.operation_binding = RuntimeOperationBinding::CompilerResolved(family);
        builder.insert_runtime_entry(entry).unwrap();
    }
    let extended = builder.build().unwrap();
    assert_eq!(extended.runtime_factory_count(), 7);
    let candidates = |binding, target| {
        extended
            .runtime_entries_for_binding(binding, target)
            .map(|entry| entry.id)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        candidates(
            RuntimeBindingSelector::CompilerFamily(family),
            ExecutionTarget::DirectRuntime
        ),
        [6, 7, 8].map(RuntimeFunctionId::from_raw)
    );
    assert_eq!(
        candidates(
            RuntimeBindingSelector::Operation(first),
            ExecutionTarget::DirectRuntime
        ),
        [first_id]
    );
    assert!(
        candidates(
            RuntimeBindingSelector::Operation(first),
            ExecutionTarget::ResidentCpu
        )
        .is_empty()
    );
    assert_eq!(
        candidates(
            RuntimeBindingSelector::Operation(second),
            ExecutionTarget::ResidentCpu
        ),
        [second_id]
    );
    assert_eq!(
        candidates(
            RuntimeBindingSelector::Operation(fourth),
            ExecutionTarget::DirectRuntime
        ),
        [RuntimeFunctionId::from_name("after-id-collision")]
    );
    assert_eq!(catalog.runtime_factory_count(), 2);
}

#[test]
fn generated_runtime_capability_matrix_does_not_infer_backend_support() {
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory::<IndexUnaryFactory>(
            "IndexUnaryCapability",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            RuntimeFamilyId::from_name("IndexUnaryCapability"),
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let capabilities = catalog.runtime_execution_capabilities().collect::<Vec<_>>();
    let [capability] = capabilities.as_slice() else {
        panic!("one registered runtime factory must produce one capability row")
    };
    assert_eq!(
        capability.runtime_factory,
        RuntimeFunctionId::from_name("IndexUnaryCapability")
    );
    assert_eq!(capability.signature, IndexUnaryFactory::SIGNATURE);
    assert_eq!(
        capability.operation_binding,
        RuntimeOperationBinding::CompilerResolved(RuntimeFamilyId::from_name(
            "IndexUnaryCapability"
        ))
    );
    assert_eq!(
        capability.targets.iter().collect::<Vec<_>>(),
        vec![ExecutionTarget::DirectRuntime]
    );
}

#[test]
fn fixed_operation_registration_requires_a_preconstruction_contract() {
    let mut builder = FunctionCatalogBuilder::new();
    let error = builder
        .insert_runtime_factory_for_operations::<AnyUnaryFactory>(
            "UncontractedFixedRuntime",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            [OperationId::from_name("test/uncontracted")],
        )
        .unwrap_err();
    assert_eq!(error.kind_name(), "RuntimeOperationBindingMismatch");
}

#[test]
fn operation_memory_contract_is_checked_before_factory_construction() {
    let operation = OperationId::from_name("test/wrong-contract");
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory_for_operations::<WrongContractFactory>(
            "WrongContractRuntime",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            [operation],
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let entry = catalog
        .runtime_entry(RuntimeFunctionId::from_name("WrongContractRuntime"))
        .unwrap();
    let before = WRONG_CONTRACT_FACTORY_CALLS.load(Ordering::SeqCst);
    let error = entry
        .bind_resolved_invocation(
            operation,
            ExecutionTarget::DirectRuntime,
            FunctionInvocation::unary(
                ValueCell::from_exact(1usize).unwrap(),
                ValueCell::from_exact(2usize).unwrap(),
            ),
        )
        .err()
        .expect("the wrong operation-memory contract must fail");
    assert_eq!(error.kind_name(), "RuntimeFunctionContractViolation");
    assert_eq!(WRONG_CONTRACT_FACTORY_CALLS.load(Ordering::SeqCst), before);
}

#[test]
fn bound_call_validation_maps_read_modify_write_base_to_the_output_port() {
    let operation_name = "test/read-modify-write";
    let operation = OperationId::from_name(operation_name);
    let runtime_name = "ReadModifyWriteUnary";
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory_for_operations::<ReadModifyWriteUnaryFactory>(
            runtime_name,
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            [operation],
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let sink = ValueCell::from_exact(1usize)
        .unwrap()
        .resolved_descriptor()
        .unwrap();
    let source = ValueCell::from_exact(2usize)
        .unwrap()
        .resolved_descriptor()
        .unwrap();
    let binding = BoundCall::syntax_directed(
        ResolvedOperationDescriptor::from_name(operation_name, READ_MODIFY_WRITE_CONTRACT.clone())
            .unwrap(),
        vec![sink.clone(), source].into_boxed_slice(),
        vec![sink].into_boxed_slice(),
        RuntimeFunctionId::from_name(runtime_name),
        ExecutionTarget::DirectRuntime,
    )
    .unwrap();

    assert!(
        catalog
            .validate_bound_call_for_target(&binding, ExecutionTarget::DirectRuntime)
            .is_ok()
    );
}

#[test]
fn operation_ids_reject_colliding_and_duplicate_specializers() {
    let operation = OperationId::from_raw(77);
    let mut builder = FunctionCatalogBuilder::new();
    let invalid = builder
        .insert_specializer_entry(FunctionSpecializerEntry {
            operation: ResolvedOperationDescriptor {
                id: operation,
                canonical_name: "first/op".into(),
                contract: INDEX_COPY_CONTRACT.clone(),
            },
            operation_contracts: vec![INDEX_COPY_CONTRACT.clone()].into_boxed_slice(),
            type_authority: SourceTypeAuthority::Schemes(type_declaration()),
            specializer: specializer(),
        })
        .unwrap_err();
    assert_eq!(invalid.kind_name(), "RuntimeOperationBindingMismatch");

    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_canonical_specializer_with_contract(
            "core/test",
            type_declaration(),
            INDEX_COPY_CONTRACT.clone(),
            specializer(),
        )
        .unwrap();
    let duplicate = builder
        .insert_canonical_specializer_with_contract(
            "core/test",
            type_declaration(),
            INDEX_COPY_CONTRACT.clone(),
            specializer(),
        )
        .unwrap_err();
    assert_eq!(duplicate.kind_name(), "FunctionCatalogDuplicateSpecializer");
}

#[test]
fn exports_are_validated_and_indexed_by_exact_module_item() {
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_canonical_specializer_with_contract(
            "math/add",
            maintained_source_type_declaration("math/add").unwrap(),
            INDEX_COPY_CONTRACT.clone(),
            specializer(),
        )
        .unwrap();
    builder
        .insert_export(export("math/add", "math", "add"))
        .unwrap();
    let catalog = builder.build().unwrap();

    assert_eq!(
        catalog.module_export("math", "add").unwrap().canonical_name,
        "math/add"
    );
    assert!(catalog.module_export("math", "Add").is_none());
    assert_eq!(
        catalog
            .exports_for_operation(OperationId::from_name("math/add"))
            .len(),
        1
    );

    let mut missing = FunctionCatalogBuilder::new();
    missing
        .insert_export(export("math/missing", "math", "missing"))
        .unwrap();
    let error = missing.build().err().expect("missing export must fail");
    assert_eq!(error.kind_name(), "FunctionCatalogMissingExportSpecializer");
}

#[test]
fn canonical_invocation_validation_fails_before_factory_dispatch() {
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory::<IndexUnaryFactory>(
            "IndexUnary",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            RuntimeFamilyId::from_name("IndexUnary"),
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let entry = catalog
        .runtime_entry(RuntimeFunctionId::from_name("IndexUnary"))
        .unwrap();
    let output = ValueCell::from_exact(1usize).unwrap();
    let input = ValueCell::from_exact(2usize).unwrap();

    let before = FACTORY_CALLS.load(Ordering::SeqCst);
    let arity = entry
        .validate_invocation(&FunctionInvocation::nullary(output.clone()))
        .unwrap_err();
    assert!(arity.simple_message().contains("Expected 1 arguments"));
    assert_eq!(FACTORY_CALLS.load(Ordering::SeqCst), before);

    let wrong_type = entry
        .validate_invocation(&FunctionInvocation::unary(
            output.clone(),
            ValueCell::from_schema_data(
                SchemaBody::String,
                crate::ValueDataDraft::String("wrong".into()),
            )
            .unwrap(),
        ))
        .unwrap_err();
    assert!(
        wrong_type.simple_message().contains("Input(0)"),
        "unexpected wrong-type error: {}",
        wrong_type.simple_message()
    );
    assert_eq!(FACTORY_CALLS.load(Ordering::SeqCst), before);

    let alias = entry
        .validate_invocation(&FunctionInvocation::unary(output.clone(), output.clone()))
        .unwrap_err();
    assert!(
        alias
            .simple_message()
            .contains("aliases canonical input cell 0"),
        "unexpected alias error: {}",
        alias.simple_message()
    );
    assert_eq!(FACTORY_CALLS.load(Ordering::SeqCst), before);

    entry
        .validate_invocation(&FunctionInvocation::unary(output, input))
        .unwrap();
    assert_eq!(FACTORY_CALLS.load(Ordering::SeqCst), before + 1);
}

#[cfg(feature = "matrix")]
#[test]
fn canonical_invocation_shape_validation_fails_closed() {
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory::<AnyUnaryFactory>(
            "SameShape",
            RuntimeFunctionContract::same_shape(RuntimeOutputAliasPolicy::DisallowInputAlias),
            RuntimeFamilyId::from_name("SameShape"),
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let entry = catalog
        .runtime_entry(RuntimeFunctionId::from_name("SameShape"))
        .unwrap();
    let output = ValueCell::dynamic_matrix(
        SchemaBody::Index,
        vec![2, 2].into_boxed_slice(),
        vec![crate::ValueDataDraft::Index(1); 4].into_boxed_slice(),
    )
    .unwrap();
    let input = ValueCell::dynamic_matrix(
        SchemaBody::Index,
        vec![3, 1].into_boxed_slice(),
        vec![crate::ValueDataDraft::Index(1); 3].into_boxed_slice(),
    )
    .unwrap();

    let error = entry
        .validate_invocation(&FunctionInvocation::unary(output, input))
        .unwrap_err();
    assert!(error.simple_message().contains("same_shape"));
}

#[cfg(feature = "native-plan")]
#[test]
fn native_linkage_is_preserved_and_invalid_metadata_is_rejected() {
    let linkage = NativeFunctionLinkage::for_factory::<IndexUnaryFactory>(
        "mech-core",
        "mech_core",
        "mech_core::__mech_native::install_index_unary",
        &[],
    )
    .unwrap();
    let mut builder = FunctionCatalogBuilder::new();
    builder
        .insert_runtime_factory_with_linkage::<IndexUnaryFactory>(
            "IndexUnaryLinked",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            linkage.clone(),
            RuntimeFamilyId::from_name("IndexUnaryLinked"),
        )
        .unwrap();
    let catalog = builder.build().unwrap();
    let stored = catalog
        .runtime_entry(RuntimeFunctionId::from_name("IndexUnaryLinked"))
        .unwrap()
        .native_linkage
        .as_ref()
        .unwrap();
    assert_eq!(stored, &linkage);
    let capability = catalog
        .runtime_execution_capabilities()
        .next()
        .expect("linked factory has a capability row");
    assert!(capability.targets.contains(ExecutionTarget::DirectRuntime));
    assert!(capability.targets.contains(ExecutionTarget::Native));
    assert!(!capability.targets.contains(ExecutionTarget::ResidentCpu));
    assert!(!capability.targets.contains(ExecutionTarget::GpuBatch));

    let invalid = NativeFunctionLinkage {
        package: "Invalid Package",
        crate_name: "mech_core",
        installer_path: "mech_core::install",
        cargo_features: vec!["native-link", "runtime"],
    };
    for mut builder in [FunctionCatalogBuilder::new(), FunctionCatalogBuilder::for_execution()] {
        let error = builder
            .insert_runtime_factory_with_linkage::<IndexUnaryFactory>(
                "InvalidLinked",
                contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
                invalid.clone(),
                RuntimeFamilyId::from_name("InvalidLinked"),
            )
            .unwrap_err();
        assert_eq!(error.kind_name(), "FunctionCatalogInvalidNativeLinkage");
    }
}

#[test]
fn source_catalog_defers_factories_until_concrete_lookup_or_extension() {
    use std::sync::OnceLock;
    static COMPLETE: OnceLock<FunctionCatalog> = OnceLock::new();
    fn register(builder: &mut FunctionCatalogBuilder) {
        let operation = OperationId::from_name("test/projected");
        builder
            .insert_runtime_factory_for_operations::<IndexUnaryFactory>(
                "projected-index",
                contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
                [operation],
            )
            .unwrap();
        builder
            .insert_runtime_factory::<AnyUnaryFactory>(
                "projected-any",
                contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
                RuntimeFamilyId::from_name("projected-family"),
            )
            .unwrap();
        builder
            .insert_canonical_specializer("test/projected", type_declaration(), specializer())
            .unwrap();
        builder
            .insert_export(export("test/projected", "test", "alias"))
            .unwrap();
    }
    fn full() -> &'static FunctionCatalog {
        COMPLETE.get_or_init(|| {
            let mut builder = FunctionCatalogBuilder::new();
            register(&mut builder);
            builder.build().unwrap()
        })
    }
    let mut builder = FunctionCatalogBuilder::new().with_deferred_runtime(full);
    register(&mut builder);
    let catalog = builder.build().unwrap();
    let operation = OperationId::from_name("test/projected");
    assert!(catalog.source_type_declaration("test/projected").is_some());
    assert_eq!(
        catalog.module_export("test", "alias").unwrap().operation,
        operation
    );
    assert_eq!(
        catalog
            .specializer(operation)
            .unwrap()
            .operation_contracts(),
        core::slice::from_ref(&*INDEX_COPY_CONTRACT)
    );
    assert!(COMPLETE.get().is_none());
    let selector =
        RuntimeBindingSelector::CompilerFamily(RuntimeFamilyId::from_name("projected-family"));
    let ids: Vec<_> = catalog
        .runtime_entries_for_binding(selector, ExecutionTarget::DirectRuntime)
        .map(|entry| entry.id)
        .collect();
    assert_eq!(ids, [RuntimeFunctionId::from_name("projected-any")]);
    assert!(COMPLETE.get().is_some());
    assert_eq!(catalog.runtime_factory_count(), 2);
    assert_eq!(catalog.runtime_execution_capabilities().len(), 2);
    for entry in catalog.runtime_entries() {
        assert!(core::ptr::eq(
            entry,
            full().runtime_entry_by_raw(entry.id.raw()).unwrap()
        ));
    }
    let mut extension = FunctionCatalogBuilder::from_catalog(&catalog);
    assert!(!extension.defers_runtime_factories());
    assert!(extension.contains_runtime_factory(ids[0]));
    let rejected = extension
        .insert_runtime_factory_for_operations::<IndexUnaryFactory>(
            "conflicting",
            contract(RuntimeOutputAliasPolicy::DisallowInputAlias),
            [operation],
        )
        .unwrap_err();
    assert_eq!(
        rejected.kind_name(),
        "FunctionCatalogDuplicateRuntimeCapability"
    );
    assert_eq!(extension.build().unwrap().runtime_factory_count(), 2);
}
