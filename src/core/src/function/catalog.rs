#[cfg(feature = "no_std")]
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    string::{String, ToString},
    sync::Arc,
    vec,
    vec::Vec,
};
#[cfg(not(feature = "no_std"))]
use std::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
    string::String,
    sync::Arc,
    vec::Vec,
};

use crate::{
    FunctionInvocation, GuardFunctionSafety, ImplementationMemoryClass, InputKindScheme,
    KindScheme, MResult, MechError, MechErrorKind, MechFunction, MechFunctionFactory,
    OperationContractDeclaration, ResidentKernelFactory, ResidentKernelFactoryEntry,
    ResidentOperationKey, ResolvedOutputSchemaRule, RuntimeFunctionContract,
    RuntimeFunctionSignature, RuntimeOutputAliasPolicy, SourceSchemeTemplate,
    SpecializationContext, SpecializationInvocation, SpecializedFunction, hash_str,
};

#[cfg(feature = "native-plan")]
use crate::NativeValueFeature;

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationId(u64);

impl OperationId {
    pub fn from_name(name: &str) -> Self {
        Self(hash_str(name))
    }

    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuntimeFunctionId(u64);

impl RuntimeFunctionId {
    pub fn from_name(name: &str) -> Self {
        Self(hash_str(name))
    }

    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }
}

#[repr(transparent)]
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct RuntimeFamilyId(u64);

impl RuntimeFamilyId {
    pub fn from_name(name: &str) -> Self {
        Self(hash_str(name))
    }

    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    pub const fn raw(self) -> u64 {
        self.0
    }
}

/// An executable destination is a capability claim, not a consequence of an
/// operation having semantic meaning.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum ExecutionTarget {
    DirectRuntime,
    ResidentCpu,
    Native,
    GpuBatch,
}

impl ExecutionTarget {
    const ALL: [Self; 4] = [
        Self::DirectRuntime,
        Self::ResidentCpu,
        Self::Native,
        Self::GpuBatch,
    ];
}

/// Compact target availability for one concrete runtime signature. Semantic
/// contract presence never adds a target implicitly.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub struct ExecutionTargetSet(u8);

impl ExecutionTargetSet {
    pub const NONE: Self = Self(0);
    pub const DIRECT_RUNTIME: Self = Self(1 << 0);
    pub const RESIDENT_CPU: Self = Self(1 << 1);
    pub const NATIVE: Self = Self(1 << 2);
    pub const GPU_BATCH: Self = Self(1 << 3);

    pub const fn contains(self, target: ExecutionTarget) -> bool {
        let bit = match target {
            ExecutionTarget::DirectRuntime => Self::DIRECT_RUNTIME.0,
            ExecutionTarget::ResidentCpu => Self::RESIDENT_CPU.0,
            ExecutionTarget::Native => Self::NATIVE.0,
            ExecutionTarget::GpuBatch => Self::GPU_BATCH.0,
        };
        self.0 & bit != 0
    }

    pub const fn with(self, target: ExecutionTarget) -> Self {
        let bit = match target {
            ExecutionTarget::DirectRuntime => Self::DIRECT_RUNTIME.0,
            ExecutionTarget::ResidentCpu => Self::RESIDENT_CPU.0,
            ExecutionTarget::Native => Self::NATIVE.0,
            ExecutionTarget::GpuBatch => Self::GPU_BATCH.0,
        };
        Self(self.0 | bit)
    }

    pub fn iter(self) -> impl Iterator<Item = ExecutionTarget> {
        ExecutionTarget::ALL
            .into_iter()
            .filter(move |target| self.contains(*target))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeExecutionCapability {
    pub runtime_factory: RuntimeFunctionId,
    pub operation_binding: RuntimeOperationBinding,
    pub signature: RuntimeFunctionSignature,
    pub targets: ExecutionTargetSet,
}

/// Declares whether a concrete runtime factory owns one fixed semantic
/// identity or receives the identity selected by the source compiler. This is
/// explicit capability data; absence never implies target support.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeOperationBinding {
    Fixed(Box<[OperationId]>),
    CompilerResolved(RuntimeFamilyId),
}

impl RuntimeOperationBinding {
    pub fn fixed(operations: impl IntoIterator<Item = OperationId>) -> MResult<Self> {
        let mut operations = operations.into_iter().collect::<Vec<_>>();
        operations.sort_unstable();
        operations.dedup();
        if operations.is_empty() {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: None,
                    reason: "a fixed runtime binding must declare at least one operation".into(),
                },
                None,
            )
            .with_compiler_loc());
        }
        Ok(Self::Fixed(operations.into_boxed_slice()))
    }

    pub fn permits(&self, operation: OperationId) -> bool {
        match self {
            Self::Fixed(operations) => operations.binary_search(&operation).is_ok(),
            // A compiler family is selected by its explicit stable family ID
            // before the concrete runtime entry is certified. The certificate
            // retains the already-resolved semantic operation separately.
            Self::CompilerResolved(_) => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum RuntimeBindingSelector {
    Operation(OperationId),
    CompilerFamily(RuntimeFamilyId),
}

type RuntimeFunctionInvocationFactory = fn(FunctionInvocation) -> MResult<Box<dyn MechFunction>>;

#[cfg(feature = "native-plan")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeFunctionLinkage {
    pub package: &'static str,
    pub crate_name: &'static str,
    pub installer_path: &'static str,
    pub cargo_features: Vec<&'static str>,
}

#[cfg(feature = "native-plan")]
impl NativeFunctionLinkage {
    #[doc(hidden)]
    pub fn for_factory<F: MechFunctionFactory>(
        package: &'static str,
        crate_name: &'static str,
        installer_path: &'static str,
        extra_cargo_features: &[&'static str],
    ) -> MResult<Self> {
        let mut cargo_features = Vec::with_capacity(extra_cargo_features.len() + 5);
        F::SIGNATURE.visit_native_features(|feature| {
            let feature = feature.cargo_feature();
            if !cargo_features.contains(&feature) {
                cargo_features.push(feature);
            }
        });
        for feature in extra_cargo_features {
            if NativeValueFeature::from_cargo_feature(feature).is_some() {
                return Err(MechError::new(
                    NativeRepresentationFeatureDeclaredAsExtra { feature: *feature },
                    None,
                )
                .with_compiler_loc());
            }
            cargo_features.push(feature);
        }
        cargo_features.extend(["native-link", "runtime"]);
        cargo_features.sort_unstable();
        cargo_features.dedup();
        Ok(Self {
            package,
            crate_name,
            installer_path,
            cargo_features,
        })
    }
}

/// Production source specialization over canonical cells and explicit source
/// control inputs.
pub trait CanonicalFunctionSpecializer: Send + Sync {
    fn specialize_invocation(
        &self,
        invocation: &SpecializationInvocation,
        context: &mut SpecializationContext<'_>,
    ) -> MResult<SpecializedFunction>;

    fn guard_safety(&self) -> GuardFunctionSafety {
        GuardFunctionSafety::Unsupported
    }
}

pub struct RuntimeFunctionEntry {
    pub id: RuntimeFunctionId,
    pub name: String,
    invocation_factory: RuntimeFunctionInvocationFactory,
    signature: RuntimeFunctionSignature,
    contract: RuntimeFunctionContract,
    // Fixed bindings share one declaration from the runtime factory.
    operation_contract: Option<&'static OperationContractDeclaration>,
    operation_binding: RuntimeOperationBinding,
    execution_targets: ExecutionTargetSet,
    implementation_memory: ImplementationMemoryClass,

    #[cfg(feature = "native-plan")]
    pub native_linkage: Option<NativeFunctionLinkage>,
}

impl Clone for RuntimeFunctionEntry {
    fn clone(&self) -> Self {
        Self {
            id: self.id,
            name: self.name.clone(),
            invocation_factory: self.invocation_factory,
            signature: self.signature,
            contract: self.contract,
            operation_contract: self.operation_contract,
            operation_binding: self.operation_binding.clone(),
            execution_targets: self.execution_targets,
            implementation_memory: self.implementation_memory,
            #[cfg(feature = "native-plan")]
            native_linkage: self.native_linkage.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuntimeFunctionContractViolation {
    pub id: RuntimeFunctionId,
    pub name: String,
    pub reason: String,
}

impl MechErrorKind for RuntimeFunctionContractViolation {
    fn name(&self) -> &str {
        "RuntimeFunctionContractViolation"
    }

    fn message(&self) -> String {
        format!(
            "runtime function {} (0x{:016x}) rejected its argument contract: {}",
            self.name,
            self.id.raw(),
            self.reason,
        )
    }
}

impl RuntimeFunctionEntry {
    pub fn signature(&self) -> RuntimeFunctionSignature {
        self.signature
    }

    pub fn contract_kind(&self) -> &'static str {
        self.contract.kind
    }

    pub fn output_alias_policy(&self) -> RuntimeOutputAliasPolicy {
        self.contract.output_alias
    }

    pub fn semantic_contract(&self) -> Option<&'static OperationContractDeclaration> {
        self.operation_contract
    }

    pub fn operation_contract(
        &self,
        operation: OperationId,
    ) -> Option<&'static OperationContractDeclaration> {
        let contract = self.operation_contract?;
        self.operation_binding.permits(operation).then_some(contract)
    }

    pub fn execution_capability(&self) -> RuntimeExecutionCapability {
        RuntimeExecutionCapability {
            runtime_factory: self.id,
            operation_binding: self.operation_binding.clone(),
            signature: self.signature,
            targets: self.execution_targets,
        }
    }

    pub fn operation_binding(&self) -> &RuntimeOperationBinding {
        &self.operation_binding
    }

    pub const fn supports_target(&self, target: ExecutionTarget) -> bool {
        self.execution_targets.contains(target)
    }

    pub const fn implementation_memory_class(&self) -> ImplementationMemoryClass {
        self.implementation_memory
    }

    fn wrap_contract_error(&self, error: MechError) -> MechError {
        MechError::new(
            RuntimeFunctionContractViolation {
                id: self.id,
                name: self.name.clone(),
                reason: error.simple_message(),
            },
            None,
        )
        .with_source(error)
        .with_compiler_loc()
    }

    pub fn validate_invocation(&self, invocation: &FunctionInvocation) -> MResult<()> {
        let invocation = invocation.clone().normalize_for_signature(self.signature);
        invocation
            .validate_signature(self.signature)
            .map_err(|error| self.wrap_contract_error(error))?;
        invocation
            .validate_contract(self.contract)
            .map_err(|error| self.wrap_contract_error(error))?;
        let function = (self.invocation_factory)(invocation)
            .map_err(|error| self.wrap_contract_error(error))?;
        drop(function);
        Ok(())
    }

    pub fn bind_resolved_invocation(
        &self,
        operation: OperationId,
        target: ExecutionTarget,
        invocation: FunctionInvocation,
    ) -> MResult<(Box<dyn MechFunction>, FunctionInvocation)> {
        if !self.operation_binding.permits(operation) {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(operation),
                    reason: format!(
                        "runtime function {} does not declare the selected operation",
                        self.name
                    ),
                },
                None,
            )
            .with_compiler_loc());
        }
        if !self.execution_targets.contains(target) {
            return Err(MechError::new(
                RuntimeExecutionTargetUnsupported {
                    function: self.id,
                    target,
                },
                None,
            )
            .with_compiler_loc());
        }
        let invocation = invocation.normalize_for_signature(self.signature);
        invocation
            .validate_signature(self.signature)
            .map_err(|error| self.wrap_contract_error(error))?;
        invocation
            .validate_contract(self.contract)
            .map_err(|error| self.wrap_contract_error(error))?;
        let operation_contract = self.operation_contract.ok_or_else(|| {
            MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(operation),
                    reason: format!(
                        "runtime function {} has no authoritative operation contract",
                        self.name
                    ),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        invocation
            .check_operation_memory_contract(operation_contract)
            .map_err(|error| self.wrap_contract_error(error))?;
        self.construct_validated_physical_invocation(invocation)
    }

    fn construct_validated_physical_invocation(
        &self,
        invocation: FunctionInvocation,
    ) -> MResult<(Box<dyn MechFunction>, FunctionInvocation)> {
        let invocation = invocation.normalize_for_signature(self.signature);
        invocation
            .validate_signature(self.signature)
            .map_err(|error| self.wrap_contract_error(error))?;
        invocation
            .validate_contract(self.contract)
            .map_err(|error| self.wrap_contract_error(error))?;
        let implementation = (self.invocation_factory)(invocation.clone())
            .map_err(|error| self.wrap_contract_error(error))?;
        Ok((implementation, invocation))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeOperationBindingMismatch {
    pub operation: Option<OperationId>,
    pub reason: String,
}

impl MechErrorKind for RuntimeOperationBindingMismatch {
    fn name(&self) -> &str {
        "RuntimeOperationBindingMismatch"
    }

    fn message(&self) -> String {
        self.reason.clone()
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimeExecutionTargetUnsupported {
    pub function: RuntimeFunctionId,
    pub target: ExecutionTarget,
}

impl MechErrorKind for RuntimeExecutionTargetUnsupported {
    fn name(&self) -> &str {
        "RuntimeExecutionTargetUnsupported"
    }

    fn message(&self) -> String {
        format!(
            "runtime function 0x{:016x} does not support {:?}",
            self.function.raw(),
            self.target
        )
    }
}

#[derive(Clone)]
pub struct FunctionSpecializerEntry {
    pub operation: crate::ResolvedOperationDescriptor,
    operation_contracts: Box<[OperationContractDeclaration]>,
    pub type_authority: SourceTypeAuthority,
    pub specializer: Arc<dyn CanonicalFunctionSpecializer>,
}

impl FunctionSpecializerEntry {
    /// All registered semantic contract variants, for descriptive tooling.
    /// Returning metadata does not select a contract or authorize execution.
    pub fn operation_contracts(&self) -> &[OperationContractDeclaration] {
        &self.operation_contracts
    }

    fn matching_contract(
        &self,
        input_count: usize,
        output_count: usize,
        output_is_matrix: bool,
    ) -> Option<&OperationContractDeclaration> {
        self.operation_contracts
            .iter()
            .filter(|contract| {
                contract.outputs.len() == output_count && contract.inputs.accepts_arity(input_count)
            })
            // The last equal-ranked variant wins, as for explicit overload order.
            .max_by_key(|contract| {
                contract.outputs.first().is_some_and(|output| {
                    let scalar = output.change_detection == crate::ChangeDetectionPolicy::ExactScalar;
                    scalar != output_is_matrix
                })
            })
    }

    pub fn resolved_operation(
        &self,
        input_count: usize,
        outputs: &[crate::ResolvedType],
    ) -> MResult<crate::ResolvedOperationDescriptor> {
        let output_is_matrix = outputs
            .first()
            .is_some_and(|output| matches!(output.kind(), crate::KindExpr::Matrix { .. }));
        let Some(contract) = self.matching_contract(input_count, outputs.len(), output_is_matrix) else {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(self.operation.id),
                    reason: format!(
                        "semantic operation {} has no contract for {input_count} inputs and {} outputs",
                        self.operation.canonical_name,
                        outputs.len(),
                    ),
                },
                None,
            )
            .with_compiler_loc());
        };
        crate::ResolvedOperationDescriptor::new(
            self.operation.id,
            self.operation.canonical_name.clone(),
            contract.clone(),
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SourceInputKind {
    Value,
    Absent,
    MatrixAllSelection,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionTypeOverload {
    pub id: u32,
    pub input_layout: Box<[SourceInputKind]>,
    pub scheme: KindScheme,
    pub output_schema_rules: Box<[ResolvedOutputSchemaRule]>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FunctionTypeDeclaration {
    pub overloads: Box<[FunctionTypeOverload]>,
    pub template: Option<SourceSchemeTemplate>,
    /// Semantic input names shared by all fixed-arity overloads. Absence means
    /// callers must use positional arguments, never guessed parameter names.
    pub parameter_names: Option<Box<[String]>>,
}

impl FunctionTypeDeclaration {
    pub fn from_schemes(schemes: Vec<KindScheme>) -> Self {
        let overloads = schemes
            .into_iter()
            .enumerate()
            .map(|(index, scheme)| {
                let value_count = match scheme.inputs() {
                    InputKindScheme::Fixed(inputs) => inputs.len(),
                    InputKindScheme::Variadic { prefix, .. } => prefix.len() + 1,
                };
                FunctionTypeOverload {
                    id: index as u32,
                    input_layout: vec![SourceInputKind::Value; value_count].into_boxed_slice(),
                    output_schema_rules: vec![
                        ResolvedOutputSchemaRule::FromResolvedType;
                        scheme.outputs().len()
                    ]
                    .into_boxed_slice(),
                    scheme,
                }
            })
            .collect::<Vec<_>>()
            .into_boxed_slice();
        Self {
            overloads,
            template: None,
            parameter_names: None,
        }
    }

    pub fn from_template(template: SourceSchemeTemplate) -> Self {
        Self {
            overloads: Box::new([]),
            template: Some(template),
            parameter_names: None,
        }
    }

    pub fn with_layout(mut self, layout: Box<[SourceInputKind]>) -> Self {
        for overload in &mut self.overloads {
            overload.input_layout = layout.clone();
        }
        self
    }

    pub fn with_output_schema_rules(
        mut self,
        rules: Box<[ResolvedOutputSchemaRule]>,
    ) -> MResult<Self> {
        for overload in &mut self.overloads {
            if overload.scheme.outputs().len() != rules.len() {
                return Err(MechError::new(
                    FunctionCatalogInvalidTypeDeclaration {
                        canonical_name: String::from("resolved output schema rules"),
                        reason: format!(
                            "{} semantic outputs have {} schema rules",
                            overload.scheme.outputs().len(),
                            rules.len(),
                        ),
                    },
                    None,
                )
                .with_compiler_loc());
            }
            overload.output_schema_rules = rules.clone();
        }
        Ok(self)
    }
}

pub fn maintained_source_type_declaration(
    canonical_name: &str,
) -> MResult<FunctionTypeDeclaration> {
    let declaration = build_maintained_source_type_declaration(canonical_name)?;
    validate_type_declaration(canonical_name, &declaration)?;
    Ok(declaration)
}

fn build_maintained_source_type_declaration(
    canonical_name: &str,
) -> MResult<FunctionTypeDeclaration> {
    if let Some(template) = crate::type_system::maintained_source_scheme_template(canonical_name) {
        let mut declaration = FunctionTypeDeclaration::from_template(template);
        if template == SourceSchemeTemplate::Addition {
            declaration.parameter_names =
                Some(vec!["left".into(), "right".into()].into_boxed_slice());
        }
        if template == SourceSchemeTemplate::SequenceSortIndices {
            declaration.parameter_names = Some(vec!["values".into(), "direction".into()].into_boxed_slice());
        }
        if template == SourceSchemeTemplate::TableSortIndices {
            declaration.parameter_names = Some(vec!["table".into(), "by".into()].into_boxed_slice());
        }
        return Ok(declaration);
    }
    let Some(schemes) = crate::type_system::maintained_source_schemes(canonical_name)? else {
        return Err(MechError::new(
            FunctionCatalogInvalidTypeDeclaration {
                canonical_name: canonical_name.into(),
                reason: "the maintained source operation has no explicit semantic scheme".into(),
            },
            None,
        )
        .with_compiler_loc());
    };
    let mut declaration = FunctionTypeDeclaration::from_schemes(schemes);
    if matches!(
        canonical_name,
        "math/add" | "math/sub" | "math/mul" | "math/div" | "math/mod" | "math/pow"
    ) {
        declaration.parameter_names = Some(vec!["left".into(), "right".into()].into_boxed_slice());
    }
    match canonical_name {
        "number/parse-u64" => {
            declaration.parameter_names = Some(vec!["text".into()].into_boxed_slice())
        }
        "number/format" => {
            declaration.parameter_names =
                Some(vec!["value".into(), "precision".into()].into_boxed_slice())
        }
        "sequence/length" => {
            declaration.parameter_names = Some(vec!["value".into()].into_boxed_slice())
        }
        "sequence/with-capacity" => {
            declaration.parameter_names =
                Some(vec!["prototype".into(), "capacity".into()].into_boxed_slice())
        }
        "sequence/reserve" => {
            declaration.parameter_names =
                Some(vec!["values".into(), "additional".into()].into_boxed_slice())
        }
        "sequence/append" => {
            declaration.parameter_names =
                Some(vec!["values".into(), "element".into()].into_boxed_slice())
        }
        "sequence/clear" => {
            declaration.parameter_names = Some(vec!["values".into()].into_boxed_slice())
        }
        "text/lines" | "text/split" => {
            declaration.parameter_names = Some(vec!["text".into()].into_boxed_slice())
        }
        "text/replace" => {
            declaration.parameter_names =
                Some(vec!["text".into(), "from".into(), "to".into()].into_boxed_slice())
        }
        "number/format-radix" => {
            declaration.parameter_names = Some(vec!["value".into(), "radix".into()].into_boxed_slice())
        }
        "text/join" | "text/split-once" => {
            let source = if canonical_name == "text/join" { "values" } else { "text" };
            declaration.parameter_names =
                Some(vec![source.into(), "separator".into()].into_boxed_slice())
        }
        "map/contains-key" => {
            declaration.parameter_names = Some(vec!["map".into(), "key".into()].into_boxed_slice())
        }
        "map/insert" => {
            declaration.parameter_names =
                Some(vec!["map".into(), "key".into(), "value".into()].into_boxed_slice())
        }
        "map/histogram" | "map/keys" | "map/values" => {
            declaration.parameter_names = Some(vec!["value".into()].into_boxed_slice())
        }
        _ => {}
    }
    let output_rule = match canonical_name {
        "map/new" | "map/insert" => Some(ResolvedOutputSchemaRule::DynamicMap),
        "map/histogram" => Some(ResolvedOutputSchemaRule::Declared(crate::SchemaBody::Map {
            key: Box::new(crate::SchemaBody::String),
            value: Box::new(crate::SchemaBody::UnsignedInteger(crate::IntegerWidth::W64)),
            cardinality: crate::CardinalitySpec::Dynamic { upper_bound: None },
        })),
        "matrix/transpose" => Some(ResolvedOutputSchemaRule::TransposeOfInput(0)),
        "set/cartesian-product" => Some(ResolvedOutputSchemaRule::DynamicSetCartesianProduct),
        "set/powerset" => Some(ResolvedOutputSchemaRule::DynamicSetPowerset),
        "set/difference"
        | "set/insert"
        | "set/intersection"
        | "set/remove"
        | "set/symmetric-difference"
        | "set/union" => Some(ResolvedOutputSchemaRule::FromInput(0)),
        _ => None,
    };
    if let Some(rule) = output_rule {
        declaration = declaration.with_output_schema_rules(vec![rule].into_boxed_slice())?;
    }
    if canonical_name.ends_with("/range-all") {
        Ok(declaration.with_layout(
            vec![
                SourceInputKind::Value,
                SourceInputKind::Value,
                SourceInputKind::Value,
                SourceInputKind::MatrixAllSelection,
            ]
            .into_boxed_slice(),
        ))
    } else {
        Ok(declaration)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceTypeAuthority {
    Schemes(FunctionTypeDeclaration),
    SyntaxDirectedIntrinsic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum FunctionExposure {
    Internal,
    Prelude,
    ModuleOnly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionExport {
    pub operation: OperationId,
    pub canonical_name: String,
    pub module: Option<String>,
    pub item: Option<String>,
    pub exposure: FunctionExposure,
}

pub struct FunctionCatalog {
    /// The standard source surface can resolve concrete factories on first legacy use.
    /// Source declarations and resident kernels are complete in either representation.
    deferred_runtime: Option<fn() -> &'static FunctionCatalog>,
    runtime_factories: BTreeMap<RuntimeFunctionId, RuntimeFunctionEntry>,
    runtime_by_binding: BTreeMap<RuntimeBindingSelector, Vec<RuntimeFunctionId>>,
    specializers: BTreeMap<OperationId, FunctionSpecializerEntry>,
    intrinsic_specializers: BTreeMap<OperationId, FunctionSpecializerEntry>,
    // Built in ResidentOperationKey order. Each entry already owns its key.
    resident_factories: Vec<ResidentKernelFactoryEntry>,
    exports_by_module_item: BTreeMap<(String, String), FunctionExport>,
    exports_by_module: BTreeMap<String, Vec<FunctionExport>>,
    exports_by_operation: BTreeMap<OperationId, Vec<FunctionExport>>,
    all_exports: Vec<FunctionExport>,
}

impl FunctionCatalog {
    /// Constructs a catalog with no runtime factories, source specializers, or exports.
    pub fn empty() -> Self {
        Self {
            deferred_runtime: None,
            runtime_factories: BTreeMap::new(),
            runtime_by_binding: BTreeMap::new(),
            specializers: BTreeMap::new(),
            intrinsic_specializers: BTreeMap::new(),
            resident_factories: Vec::new(),
            exports_by_module_item: BTreeMap::new(),
            exports_by_module: BTreeMap::new(),
            exports_by_operation: BTreeMap::new(),
            all_exports: Vec::new(),
        }
    }

    fn concrete_catalog(&self) -> &Self {
        self.deferred_runtime.map_or(self, |load| load())
    }

    pub fn runtime_entry(&self, id: RuntimeFunctionId) -> Option<&RuntimeFunctionEntry> {
        self.concrete_catalog().runtime_factories.get(&id)
    }

    pub fn runtime_entry_by_raw(&self, raw: u64) -> Option<&RuntimeFunctionEntry> {
        let function = RuntimeFunctionId::from_raw(raw);
        self.runtime_entry(function)
    }

    pub fn runtime_entries(&self) -> impl ExactSizeIterator<Item = &RuntimeFunctionEntry> + '_ {
        self.concrete_catalog().runtime_factories.values()
    }

    pub fn runtime_entries_for_binding(
        &self,
        selector: RuntimeBindingSelector,
        target: ExecutionTarget,
    ) -> impl Iterator<Item = &RuntimeFunctionEntry> {
        let catalog = self.concrete_catalog();
        catalog.runtime_by_binding
            .get(&selector)
            .map(Vec::as_slice)
            .unwrap_or_else(|| {
                direct_family_id(&catalog.runtime_factories, selector)
                    .map_or(&[], core::slice::from_ref)
            })
            .iter()
            .map(|id| &catalog.runtime_factories[id])
            .filter(move |entry| entry.execution_targets.contains(target))
    }

    /// Revalidates one immutable semantic binding before a lower execution
    /// target performs ABI, linkage, or feature analysis.
    pub fn validate_bound_call_for_target(
        &self,
        binding: &crate::BoundCall,
        target: ExecutionTarget,
    ) -> MResult<&RuntimeFunctionEntry> {
        let runtime_function = binding.runtime_function().ok_or_else(|| {
            MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(binding.operation()),
                    reason: "resident implementation cannot be used as a runtime factory".into(),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        let entry = self.runtime_entry(runtime_function).ok_or_else(|| {
            MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(binding.operation()),
                    reason: format!(
                        "bound runtime function 0x{:016x} is not registered",
                        runtime_function.raw(),
                    ),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        if !entry.operation_binding().permits(binding.operation()) {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(binding.operation()),
                    reason: format!(
                        "runtime function {} does not declare the bound operation",
                        entry.name,
                    ),
                },
                None,
            )
            .with_compiler_loc());
        }
        if !entry.supports_target(target) {
            return Err(MechError::new(
                RuntimeExecutionTargetUnsupported {
                    function: entry.id,
                    target,
                },
                None,
            )
            .with_compiler_loc());
        }
        validate_bound_physical_signature(entry.signature(), binding)?;
        Ok(entry)
    }

    pub fn runtime_execution_capabilities(
        &self,
    ) -> impl ExactSizeIterator<Item = RuntimeExecutionCapability> + '_ {
        self.concrete_catalog().runtime_factories
            .values()
            .map(RuntimeFunctionEntry::execution_capability)
    }

    pub fn specializer(&self, operation: OperationId) -> Option<&FunctionSpecializerEntry> {
        self.specializers.get(&operation)
    }

    /// Resolves a parser-only language intrinsic. Intrinsics are deliberately
    /// absent from named source lookup and the frozen named-specializer count.
    pub fn intrinsic_specializer(
        &self,
        operation: OperationId,
    ) -> Option<&FunctionSpecializerEntry> {
        self.intrinsic_specializers.get(&operation)
    }

    /// Resolves either a named static specializer or a parser-only intrinsic.
    pub fn operation_specializer(
        &self,
        operation: OperationId,
    ) -> Option<&FunctionSpecializerEntry> {
        self.specializer(operation)
            .or_else(|| self.intrinsic_specializer(operation))
    }

    pub fn specializer_entries(
        &self,
    ) -> impl ExactSizeIterator<Item = &FunctionSpecializerEntry> + '_ {
        self.specializers.values()
    }

    /// Returns every named specializer in ascending [`OperationId`] order.
    /// Parser-only intrinsics are intentionally excluded.
    pub fn all_specializers(
        &self,
    ) -> impl ExactSizeIterator<Item = &FunctionSpecializerEntry> + '_ {
        self.specializers.values()
    }

    pub fn intrinsic_specializer_entries(
        &self,
    ) -> impl ExactSizeIterator<Item = &FunctionSpecializerEntry> + '_ {
        self.intrinsic_specializers.values()
    }

    pub fn exports_for_operation(&self, operation: OperationId) -> &[FunctionExport] {
        self.exports_by_operation
            .get(&operation)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    pub fn module_export(&self, module: &str, item: &str) -> Option<&FunctionExport> {
        let exports = self.exports_by_module.get(module)?;
        let index = exports
            .binary_search_by(|export| export.item.as_deref().cmp(&Some(item)))
            .ok()?;
        Some(&exports[index])
    }

    fn exported_specializer(&self, canonical_name: &str) -> Option<&FunctionSpecializerEntry> {
        let id = OperationId::from_name(canonical_name);
        let export = self.exports_for_operation(id).first()?;
        // An unregistered name could hash to the ID of a registered export.
        if export.canonical_name != canonical_name {
            return None;
        }
        self.specializer(id)
    }

    /// Returns the source type declaration registered for one canonical
    /// operation name. Product source frontends use this catalog authority so
    /// module-only operations receive the same type selection as the runtime.
    pub fn source_type_declaration(
        &self,
        canonical_name: &str,
    ) -> Option<&FunctionTypeDeclaration> {
        let entry = self.exported_specializer(canonical_name)?;
        match &entry.type_authority {
            SourceTypeAuthority::Schemes(declaration) => Some(declaration),
            SourceTypeAuthority::SyntaxDirectedIntrinsic => None,
        }
    }

    /// Returns the semantic contract selected for a canonical source call.
    /// Type inference has already established whether its output is scalar or
    /// matrix-shaped; this completes catalog selection without planning an old
    /// interpreter tree.
    pub fn source_operation_contract(
        &self,
        canonical_name: &str,
        input_count: usize,
        output_is_matrix: bool,
    ) -> Option<&OperationContractDeclaration> {
        self.exported_specializer(canonical_name)?
            .matching_contract(input_count, 1, output_is_matrix)
    }

    /// Returns the exports for one exact module in ascending module/item order.
    pub fn module_exports(
        &self,
        module: &str,
    ) -> impl ExactSizeIterator<Item = &FunctionExport> + '_ {
        self.exports_by_module
            .get(module)
            .map(Vec::as_slice)
            .unwrap_or(&[])
            .iter()
    }

    pub fn has_module(&self, module: &str) -> bool {
        self.module_exports(module).next().is_some()
    }

    /// Returns every export exactly once in deterministic order: first by
    /// [`OperationId`], then by module, item, exposure, and canonical name.
    pub fn all_exports(&self) -> impl ExactSizeIterator<Item = &FunctionExport> + '_ {
        self.all_exports.iter()
    }

    pub fn runtime_factory_count(&self) -> usize {
        self.concrete_catalog().runtime_factories.len()
    }

    pub fn specializer_count(&self) -> usize {
        self.specializers.len()
    }

    pub fn intrinsic_specializer_count(&self) -> usize {
        self.intrinsic_specializers.len()
    }

    pub fn resident_factory(
        &self,
        module_path: &[String],
        operation_name: &str,
    ) -> Option<&ResidentKernelFactoryEntry> {
        let index = self
            .resident_factories
            .binary_search_by(|entry| {
                let key = entry.key();
                key.module_path
                    .as_ref()
                    .cmp(module_path)
                    .then_with(|| key.operation_name.as_str().cmp(operation_name))
            })
            .ok()?;
        self.resident_factories.get(index)
    }

    pub fn resident_factory_count(&self) -> usize {
        self.resident_factories.len()
    }

    /// Inspect the selected resident profile for qualification. Entries are
    /// metadata only; enumerating them does not bind or execute custom code.
    pub fn resident_factories(
        &self,
    ) -> impl ExactSizeIterator<Item = (&ResidentOperationKey, &ResidentKernelFactoryEntry)> {
        self.resident_factories
            .iter()
            .map(|entry| (entry.key(), entry))
    }
}

pub(crate) fn runtime_input_storage_mismatch(
    signature: crate::RuntimeFunctionInputs,
    descriptors: &[crate::ResolvedValueDescriptor],
) -> Option<String> {
    let representations = match signature {
        crate::RuntimeFunctionInputs::Nullary => Vec::new(),
        crate::RuntimeFunctionInputs::Unary(first) => vec![first],
        crate::RuntimeFunctionInputs::Binary(first, second) => vec![first, second],
        crate::RuntimeFunctionInputs::Ternary(first, second, third) => {
            vec![first, second, third]
        }
        crate::RuntimeFunctionInputs::Quaternary(first, second, third, fourth) => {
            vec![first, second, third, fourth]
        }
        crate::RuntimeFunctionInputs::Variadic { element } => {
            vec![element; descriptors.len()]
        }
    };
    if representations.len() != descriptors.len() {
        return Some("physical input descriptor arity mismatch".into());
    }
    representations
        .into_iter()
        .zip(descriptors)
        .enumerate()
        .find_map(|(ordinal, (representation, descriptor))| {
            // AnyStorage is an implementation promise, not an opaque backing.
            // Exact matrix layouts still have to satisfy resolved dimensions.
            if matches!(
                representation,
                crate::FunctionValueRepresentation::Matrix {
                    storage: crate::FunctionMatrixStoragePattern::AnyStorage,
                    ..
                }
            ) {
                return None;
            }
            let capabilities = crate::runtime_storage::actual_backing_capabilities(representation);
            crate::check_schema_storage_compatibility(
                descriptor.schema(),
                descriptor.shape(),
                &capabilities,
            )
            .err()
            .map(|error| {
                format!(
                    "input {ordinal} storage is incompatible with the physical runtime signature: {error:?}",
                )
            })
        })
}

fn validate_bound_physical_signature(
    signature: RuntimeFunctionSignature,
    binding: &crate::BoundCall,
) -> MResult<()> {
    if binding.outputs().len() != 1 {
        return Err(MechError::new(
            RuntimeOperationBindingMismatch {
                operation: Some(binding.operation()),
                reason: "bound descriptor arity differs from the physical runtime signature".into(),
            },
            None,
        )
        .with_compiler_loc());
    }
    let mut physical_inputs = binding.inputs().to_vec();
    if let Some(base_input) = binding
        .operation_descriptor()
        .contract
        .outputs
        .iter()
        .find_map(|output| match output.construction {
            crate::OutputConstruction::ReadModifyWrite { base_input, .. } => {
                Some(base_input as usize)
            }
            _ => None,
        })
    {
        if base_input >= physical_inputs.len() {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(binding.operation()),
                    reason: "read/modify/write base input is outside the bound inputs".into(),
                },
                None,
            )
            .with_compiler_loc());
        }
        // Existing-output kernels receive the read/modify/write base through
        // the destination port. It remains a semantic input in BoundCall but
        // is deliberately absent from the physical runtime input signature.
        physical_inputs.remove(base_input);
    }
    if let Some(reason) = runtime_input_storage_mismatch(signature.inputs, &physical_inputs) {
        return Err(MechError::new(
            RuntimeOperationBindingMismatch {
                operation: Some(binding.operation()),
                reason,
            },
            None,
        )
        .with_compiler_loc());
    }
    let output = &binding.outputs()[0];
    let capabilities = crate::runtime_storage::actual_backing_capabilities(signature.output);
    crate::check_schema_storage_compatibility(output.schema(), output.shape(), &capabilities)
        .map_err(|error| {
            MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(binding.operation()),
                    reason: format!(
                        "output is incompatible with the physical runtime signature: {error:?}",
                    ),
                },
                None,
            )
            .with_compiler_loc()
        })
}

impl Default for FunctionCatalog {
    fn default() -> Self {
        Self::empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogRuntimeIdCollision {
    pub id: RuntimeFunctionId,
    pub existing_name: String,
    pub incoming_name: String,
}

impl MechErrorKind for FunctionCatalogRuntimeIdCollision {
    fn name(&self) -> &str {
        "FunctionCatalogRuntimeIdCollision"
    }

    fn message(&self) -> String {
        format!(
            "runtime function names {:?} and {:?} collide at ID 0x{:016x}",
            self.existing_name,
            self.incoming_name,
            self.id.raw(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogOperationIdCollision {
    pub operation: OperationId,
    pub existing_name: String,
    pub incoming_name: String,
}

impl MechErrorKind for FunctionCatalogOperationIdCollision {
    fn name(&self) -> &str {
        "FunctionCatalogOperationIdCollision"
    }

    fn message(&self) -> String {
        format!(
            "function operation names {:?} and {:?} collide at ID 0x{:016x}",
            self.existing_name,
            self.incoming_name,
            self.operation.raw(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogDuplicateRuntimeFactory {
    pub id: RuntimeFunctionId,
    pub name: String,
}

impl MechErrorKind for FunctionCatalogDuplicateRuntimeFactory {
    fn name(&self) -> &str {
        "FunctionCatalogDuplicateRuntimeFactory"
    }

    fn message(&self) -> String {
        format!(
            "runtime factory {:?} is already registered at ID 0x{:016x}",
            self.name,
            self.id.raw(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogDuplicateRuntimeCapability {
    pub operation: OperationId,
    pub target: ExecutionTarget,
    pub signature: RuntimeFunctionSignature,
    pub existing_name: String,
    pub incoming_name: String,
}

impl MechErrorKind for FunctionCatalogDuplicateRuntimeCapability {
    fn name(&self) -> &str {
        "FunctionCatalogDuplicateRuntimeCapability"
    }

    fn message(&self) -> String {
        format!(
            "runtime factories {:?} and {:?} declare the same {:?} capability for operation 0x{:016x} with signature {:?}",
            self.existing_name,
            self.incoming_name,
            self.target,
            self.operation.raw(),
            self.signature,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogDuplicateSpecializer {
    pub operation: OperationId,
    pub canonical_name: String,
}

impl MechErrorKind for FunctionCatalogDuplicateSpecializer {
    fn name(&self) -> &str {
        "FunctionCatalogDuplicateSpecializer"
    }

    fn message(&self) -> String {
        format!(
            "specializer {:?} is already registered for operation 0x{:016x}",
            self.canonical_name,
            self.operation.raw(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogInvalidExport {
    pub operation: OperationId,
    pub canonical_name: String,
    pub module: Option<String>,
    pub item: Option<String>,
    pub reason: String,
}

impl MechErrorKind for FunctionCatalogInvalidExport {
    fn name(&self) -> &str {
        "FunctionCatalogInvalidExport"
    }

    fn message(&self) -> String {
        format!(
            "invalid export {:?} for operation 0x{:016x} (module {:?}, item {:?}): {}",
            self.canonical_name,
            self.operation.raw(),
            self.module,
            self.item,
            self.reason,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogMissingExportSpecializer {
    pub operation: OperationId,
    pub canonical_name: String,
}

impl MechErrorKind for FunctionCatalogMissingExportSpecializer {
    fn name(&self) -> &str {
        "FunctionCatalogMissingExportSpecializer"
    }

    fn message(&self) -> String {
        format!(
            "export {:?} refers to operation 0x{:016x}, which has no registered specializer",
            self.canonical_name,
            self.operation.raw(),
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogInvalidName {
    pub category: &'static str,
    pub name: String,
    pub id: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogInvalidTypeDeclaration {
    pub canonical_name: String,
    pub reason: String,
}

impl MechErrorKind for FunctionCatalogInvalidTypeDeclaration {
    fn name(&self) -> &str {
        "FunctionCatalogInvalidTypeDeclaration"
    }

    fn message(&self) -> String {
        format!(
            "invalid semantic declaration for {:?}: {}",
            self.canonical_name, self.reason,
        )
    }
}

#[cfg(feature = "native-plan")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionCatalogInvalidNativeLinkage {
    pub id: RuntimeFunctionId,
    pub name: String,
    pub linkage: NativeFunctionLinkage,
    pub reason: String,
}

#[cfg(feature = "native-plan")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NativeRepresentationFeatureDeclaredAsExtra {
    pub feature: &'static str,
}

#[cfg(feature = "native-plan")]
impl MechErrorKind for NativeRepresentationFeatureDeclaredAsExtra {
    fn name(&self) -> &str {
        "NativeRepresentationFeatureDeclaredAsExtra"
    }

    fn message(&self) -> String {
        format!(
            "native representation feature {:?} must be derived from the runtime signature",
            self.feature,
        )
    }
}

#[cfg(feature = "native-plan")]
impl MechErrorKind for FunctionCatalogInvalidNativeLinkage {
    fn name(&self) -> &str {
        "FunctionCatalogInvalidNativeLinkage"
    }

    fn message(&self) -> String {
        format!(
            "invalid native linkage for runtime factory {:?} at ID 0x{:016x}: {}",
            self.name,
            self.id.raw(),
            self.reason,
        )
    }
}

impl MechErrorKind for FunctionCatalogInvalidName {
    fn name(&self) -> &str {
        "FunctionCatalogInvalidName"
    }

    fn message(&self) -> String {
        format!(
            "{} name {:?} is invalid at ID 0x{:016x}: names must not be empty",
            self.category, self.name, self.id,
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionOperationNotVisible {
    pub operation: OperationId,
    pub canonical_name: Option<String>,
}

impl MechErrorKind for FunctionOperationNotVisible {
    fn name(&self) -> &str {
        "FunctionOperationNotVisible"
    }

    fn message(&self) -> String {
        match &self.canonical_name {
            Some(canonical_name) => format!(
                "function operation `{canonical_name}` (0x{:016x}) is not visible in this program",
                self.operation.raw(),
            ),
            None => format!(
                "function operation 0x{:016x} is not visible in this program",
                self.operation.raw(),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionOperationUnavailable {
    pub operation: OperationId,
    pub canonical_name: Option<String>,
}

impl MechErrorKind for FunctionOperationUnavailable {
    fn name(&self) -> &str {
        "FunctionOperationUnavailable"
    }

    fn message(&self) -> String {
        match &self.canonical_name {
            Some(canonical_name) => format!(
                "function operation `{canonical_name}` (0x{:016x}) is unavailable in the catalog",
                self.operation.raw(),
            ),
            None => format!(
                "function operation 0x{:016x} is unavailable in the catalog",
                self.operation.raw(),
            ),
        }
    }
}

// A compiler family named after its only factory is already indexed by the
// runtime ID. Keep a separate candidate list only for differently named members.
fn direct_family_id(
    factories: &BTreeMap<RuntimeFunctionId, RuntimeFunctionEntry>,
    selector: RuntimeBindingSelector,
) -> Option<&RuntimeFunctionId> {
    let RuntimeBindingSelector::CompilerFamily(family) = selector else {
        return None;
    };
    let entry = factories.get(&RuntimeFunctionId::from_raw(family.raw()))?;
    (entry.operation_binding == RuntimeOperationBinding::CompilerResolved(family))
        .then_some(&entry.id)
}

type RuntimeCapabilityIndex = BTreeMap<
    (OperationId, RuntimeFunctionSignature),
    [Option<RuntimeFunctionId>; ExecutionTarget::ALL.len()],
>;

fn index_runtime_capability(
    index: &mut RuntimeCapabilityIndex,
    operation: OperationId,
    entry: &RuntimeFunctionEntry,
) {
    let owners = index.entry((operation, entry.signature)).or_default();
    for target in entry.execution_targets.iter() {
        owners[target as usize] = Some(entry.id);
    }
}

struct DeferredRuntimeRegistration {
    load: fn() -> &'static FunctionCatalog,
    contracts: BTreeMap<OperationId, Vec<&'static OperationContractDeclaration>>,
}

impl DeferredRuntimeRegistration {
    fn record(&mut self, operation: OperationId, contract: &'static OperationContractDeclaration) {
        let variants = self.contracts.entry(operation).or_default();
        if !variants.iter().any(|old| core::ptr::eq(*old, contract) || *old == contract) {
            variants.push(contract);
        }
    }
}

pub struct FunctionCatalogBuilder {
    deferred_runtime: Option<DeferredRuntimeRegistration>,
    #[cfg(feature = "native-plan")]
    include_generated_linkage: bool,
    runtime_capabilities: RuntimeCapabilityIndex,
    runtime_factories: BTreeMap<RuntimeFunctionId, RuntimeFunctionEntry>,
    runtime_by_binding: BTreeMap<RuntimeBindingSelector, Vec<RuntimeFunctionId>>,
    specializers: BTreeMap<OperationId, FunctionSpecializerEntry>,
    intrinsic_specializers: BTreeMap<OperationId, FunctionSpecializerEntry>,
    resident_factories: BTreeMap<ResidentOperationKey, ResidentKernelFactoryEntry>,
    exports_by_module_item: BTreeMap<(String, String), FunctionExport>,
    exports_by_operation: BTreeMap<OperationId, Vec<FunctionExport>>,
}

impl Default for FunctionCatalogBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl FunctionCatalogBuilder {
    pub fn new() -> Self {
        Self {
            deferred_runtime: None,
            #[cfg(feature = "native-plan")]
            include_generated_linkage: true,
            runtime_capabilities: BTreeMap::new(),
            runtime_factories: BTreeMap::new(),
            runtime_by_binding: BTreeMap::new(),
            specializers: BTreeMap::new(),
            intrinsic_specializers: BTreeMap::new(),
            resident_factories: BTreeMap::new(),
            exports_by_module_item: BTreeMap::new(),
            exports_by_operation: BTreeMap::new(),
        }
    }

    /// Build a catalog for in-process execution. Generated factories keep their
    /// native execution targets and omit their Cargo packaging metadata.
    #[cfg(feature = "native-plan")]
    pub fn for_execution() -> Self {
        Self { include_generated_linkage: false, ..Self::new() }
    }

    /// First pass of a frozen standard-library registrar. Its loader replays
    /// that same registrar with an ordinary builder when concrete factories are needed.
    #[doc(hidden)]
    pub fn with_deferred_runtime(mut self, load: fn() -> &'static FunctionCatalog) -> Self {
        self.deferred_runtime = Some(DeferredRuntimeRegistration {
            load,
            contracts: BTreeMap::new(),
        });
        self
    }

    #[doc(hidden)]
    pub fn defers_runtime_factories(&self) -> bool {
        self.deferred_runtime.is_some()
    }

    /// Generated fixed-operation registrars have semantic authority even when
    /// their concrete calling convention and packaging metadata are deferred.
    #[doc(hidden)]
    pub fn record_deferred_factory_contract<F: MechFunctionFactory>(
        &mut self,
        operations: impl IntoIterator<Item = OperationId>,
    ) -> MResult<()> {
        let mut operations = operations.into_iter().peekable();
        let first = operations.peek().copied();
        let contract = F::declared_operation_contract().ok_or_else(|| MechError::new(
            RuntimeOperationBindingMismatch {
                operation: first,
                reason: format!("fixed runtime factory {} has no authoritative operation contract", core::any::type_name::<F>()),
            },
            None,
        ).with_compiler_loc())?;
        if first.is_none() {
            return Err(MechError::new(RuntimeOperationBindingMismatch {
                operation: None,
                reason: "a fixed runtime binding must declare at least one operation".into(),
            }, None).with_compiler_loc());
        }
        let deferred = self.deferred_runtime.as_mut().expect("deferred registration");
        for operation in operations {
            deferred.record(operation, contract);
        }
        Ok(())
    }

    /// Extend an immutable catalog while retaining every existing binding and
    /// linkage. Building the result applies the ordinary collision checks.
    pub fn from_catalog(catalog: &FunctionCatalog) -> Self {
        let catalog = catalog.concrete_catalog();
        let mut runtime_capabilities = BTreeMap::new();
        for entry in catalog.runtime_factories.values() {
            if let RuntimeOperationBinding::Fixed(operations) = &entry.operation_binding {
                for operation in operations {
                    index_runtime_capability(&mut runtime_capabilities, *operation, entry);
                }
            }
        }
        Self {
            deferred_runtime: None,
            #[cfg(feature = "native-plan")]
            include_generated_linkage: true,
            runtime_capabilities,
            runtime_factories: catalog.runtime_factories.clone(),
            runtime_by_binding: catalog.runtime_by_binding.clone(),
            specializers: catalog.specializers.clone(),
            intrinsic_specializers: catalog.intrinsic_specializers.clone(),
            resident_factories: catalog
                .resident_factories()
                .map(|(key, entry)| (key.clone(), entry.clone()))
                .collect(),
            exports_by_module_item: catalog.exports_by_module_item.clone(),
            exports_by_operation: catalog.exports_by_operation.clone(),
        }
    }

    pub fn contains_runtime_factory(&self, id: RuntimeFunctionId) -> bool {
        self.runtime_factories.contains_key(&id)
    }

    pub fn insert_runtime_factory<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        compiler_family: RuntimeFamilyId,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let name = name.into();
        let id = RuntimeFunctionId::from_name(&name);
        self.insert_runtime_entry(RuntimeFunctionEntry {
            id,
            name,
            invocation_factory: F::new_invocation,
            signature: F::SIGNATURE,
            contract,
            operation_contract: None,
            operation_binding: RuntimeOperationBinding::CompilerResolved(compiler_family),
            execution_targets: ExecutionTargetSet::DIRECT_RUNTIME,
            implementation_memory: F::implementation_memory_class(),
            #[cfg(feature = "native-plan")]
            native_linkage: None,
        })
    }

    pub fn insert_runtime_factory_for_operations<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        operations: impl IntoIterator<Item = OperationId>,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let name = name.into();
        let id = RuntimeFunctionId::from_name(&name);
        let operations = operations.into_iter().collect::<Vec<_>>();
        let semantic_contract = F::declared_operation_contract().ok_or_else(|| {
            MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: operations.first().copied(),
                    reason: format!(
                        "fixed runtime function {name} has no authoritative operation contract"
                    ),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        self.insert_runtime_entry(RuntimeFunctionEntry {
            id,
            name,
            invocation_factory: F::new_invocation,
            signature: F::SIGNATURE,
            contract,
            operation_contract: Some(semantic_contract),
            operation_binding: RuntimeOperationBinding::fixed(operations)?,
            execution_targets: ExecutionTargetSet::DIRECT_RUNTIME,
            implementation_memory: F::implementation_memory_class(),
            #[cfg(feature = "native-plan")]
            native_linkage: None,
        })
    }

    pub fn insert_resident_factory(
        &mut self,
        module_path: impl IntoIterator<Item = impl Into<String>>,
        operation_name: impl Into<String>,
        implementation_memory: ImplementationMemoryClass,
        factory: ResidentKernelFactory,
    ) -> MResult<()> {
        let module_path = module_path
            .into_iter()
            .map(Into::into)
            .collect::<Vec<_>>()
            .into_boxed_slice();
        let operation_name = operation_name.into();
        let Some(key) = ResidentOperationKey::new(module_path, operation_name) else {
            return Err(MechError::new(
                FunctionCatalogInvalidName {
                    category: "resident function",
                    name: String::new(),
                    id: 0,
                },
                None,
            )
            .with_compiler_loc());
        };
        self.insert_resident_factory_entry(ResidentKernelFactoryEntry::new(
            key,
            implementation_memory,
            factory,
        ))
    }

    /// Installs an unchanged implementation entry. Existing registration
    /// callers use insert_resident_factory and start without an attachment.
    pub fn insert_resident_factory_entry(
        &mut self,
        entry: ResidentKernelFactoryEntry,
    ) -> MResult<()> {
        let key = entry.key();
        if key.module_path.is_empty()
            || key.module_path.iter().any(String::is_empty)
            || key.operation_name.is_empty()
        {
            return Err(MechError::new(
                FunctionCatalogInvalidName {
                    category: "resident function",
                    name: String::new(),
                    id: 0,
                },
                None,
            )
            .with_compiler_loc());
        }
        if self.resident_factories.contains_key(key) {
            return Err(MechError::new(
                FunctionCatalogInvalidName {
                    category: "duplicate resident function",
                    name: key.operation_name.clone(),
                    id: hash_str(&key.operation_name),
                },
                None,
            )
            .with_compiler_loc());
        }
        self.resident_factories.insert(key.clone(), entry);
        Ok(())
    }

    pub fn insert_runtime_factory_with_semantic_contract<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        semantic_operation: OperationId,
        semantic_contract: &'static OperationContractDeclaration,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let name = name.into();
        let id = RuntimeFunctionId::from_name(&name);
        self.insert_runtime_entry(RuntimeFunctionEntry {
            id,
            name,
            invocation_factory: F::new_invocation,
            signature: F::SIGNATURE,
            contract,
            operation_contract: Some(semantic_contract),
            operation_binding: RuntimeOperationBinding::fixed([semantic_operation])?,
            execution_targets: ExecutionTargetSet::DIRECT_RUNTIME,
            implementation_memory: F::implementation_memory_class(),
            #[cfg(feature = "native-plan")]
            native_linkage: None,
        })
    }

    #[cfg(feature = "native-plan")]
    pub fn insert_runtime_factory_with_linkage<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: NativeFunctionLinkage,
        compiler_family: RuntimeFamilyId,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        self.insert_native_factory::<F>(name, contract, Some(linkage), compiler_family)
    }

    #[doc(hidden)]
    #[cfg(feature = "native-plan")]
    pub fn insert_declared_native_factory<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: impl FnOnce() -> MResult<NativeFunctionLinkage>,
        compiler_family: RuntimeFamilyId,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let linkage = self.include_generated_linkage.then(linkage).transpose()?;
        self.insert_native_factory::<F>(name, contract, linkage, compiler_family)
    }

    #[cfg(feature = "native-plan")]
    fn insert_native_factory<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: Option<NativeFunctionLinkage>,
        compiler_family: RuntimeFamilyId,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let name = name.into();
        let id = RuntimeFunctionId::from_name(&name);
        self.insert_runtime_entry(RuntimeFunctionEntry {
            id,
            name,
            invocation_factory: F::new_invocation,
            signature: F::SIGNATURE,
            contract,
            operation_contract: None,
            operation_binding: RuntimeOperationBinding::CompilerResolved(compiler_family),
            execution_targets: ExecutionTargetSet::DIRECT_RUNTIME.with(ExecutionTarget::Native),
            implementation_memory: F::implementation_memory_class(),
            native_linkage: linkage,
        })
    }

    #[cfg(feature = "native-plan")]
    pub fn insert_runtime_factory_with_linkage_for_operations<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: NativeFunctionLinkage,
        operations: impl IntoIterator<Item = OperationId>,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        self.insert_native_factory_for_operations::<F>(name, contract, Some(linkage), operations)
    }

    #[doc(hidden)]
    #[cfg(feature = "native-plan")]
    pub fn insert_declared_native_factory_for_operations<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: impl FnOnce() -> MResult<NativeFunctionLinkage>,
        operations: impl IntoIterator<Item = OperationId>,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let linkage = self.include_generated_linkage.then(linkage).transpose()?;
        self.insert_native_factory_for_operations::<F>(name, contract, linkage, operations)
    }

    #[cfg(feature = "native-plan")]
    fn insert_native_factory_for_operations<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: Option<NativeFunctionLinkage>,
        operations: impl IntoIterator<Item = OperationId>,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let name = name.into();
        let id = RuntimeFunctionId::from_name(&name);
        let operations = operations.into_iter().collect::<Vec<_>>();
        let semantic_contract = F::declared_operation_contract().ok_or_else(|| {
            MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: operations.first().copied(),
                    reason: format!(
                        "fixed runtime function {name} has no authoritative operation contract"
                    ),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        self.insert_runtime_entry(RuntimeFunctionEntry {
            id,
            name,
            invocation_factory: F::new_invocation,
            signature: F::SIGNATURE,
            contract,
            operation_contract: Some(semantic_contract),
            operation_binding: RuntimeOperationBinding::fixed(operations)?,
            execution_targets: ExecutionTargetSet::DIRECT_RUNTIME.with(ExecutionTarget::Native),
            implementation_memory: F::implementation_memory_class(),
            native_linkage: linkage,
        })
    }

    #[cfg(feature = "native-plan")]
    pub fn insert_runtime_factory_with_linkage_and_semantic_contract<F>(
        &mut self,
        name: impl Into<String>,
        contract: RuntimeFunctionContract,
        linkage: NativeFunctionLinkage,
        semantic_operation: OperationId,
        semantic_contract: &'static OperationContractDeclaration,
    ) -> MResult<()>
    where
        F: MechFunctionFactory,
    {
        let name = name.into();
        let id = RuntimeFunctionId::from_name(&name);
        self.insert_runtime_entry(RuntimeFunctionEntry {
            id,
            name,
            invocation_factory: F::new_invocation,
            signature: F::SIGNATURE,
            contract,
            operation_contract: Some(semantic_contract),
            operation_binding: RuntimeOperationBinding::fixed([semantic_operation])?,
            execution_targets: ExecutionTargetSet::DIRECT_RUNTIME.with(ExecutionTarget::Native),
            implementation_memory: F::implementation_memory_class(),
            native_linkage: Some(linkage),
        })
    }

    /// Registers a maintained source declaration using the registered operation contracts.
    pub fn insert_maintained_specializer(
        &mut self,
        canonical_name: &str,
        specializer: Arc<dyn CanonicalFunctionSpecializer>,
    ) -> MResult<OperationId> {
        let declaration = build_maintained_source_type_declaration(canonical_name)?;
        self.insert_canonical_specializer(canonical_name, declaration, specializer)
    }

    /// Registers a maintained source declaration with explicit contract variants.
    pub fn insert_maintained_specializer_with_contracts(
        &mut self,
        canonical_name: &str,
        contracts: Vec<OperationContractDeclaration>,
        specializer: Arc<dyn CanonicalFunctionSpecializer>,
    ) -> MResult<OperationId> {
        let declaration = build_maintained_source_type_declaration(canonical_name)?;
        self.insert_canonical_specializer_with_contracts(
            canonical_name,
            declaration,
            contracts,
            specializer,
        )
    }

    pub fn insert_canonical_specializer(
        &mut self,
        canonical_name: impl Into<String>,
        type_declaration: FunctionTypeDeclaration,
        specializer: Arc<dyn CanonicalFunctionSpecializer>,
    ) -> MResult<OperationId> {
        let canonical_name = canonical_name.into();
        let operation = OperationId::from_name(&canonical_name);
        let contracts = self.registered_operation_contracts(operation, &canonical_name)?;
        self.insert_specializer_entry(FunctionSpecializerEntry {
            operation: crate::ResolvedOperationDescriptor::new(
                operation,
                canonical_name,
                contracts[0].clone(),
            )?,
            operation_contracts: contracts,
            type_authority: SourceTypeAuthority::Schemes(type_declaration),
            specializer,
        })
    }

    pub fn insert_canonical_specializer_with_contract(
        &mut self,
        canonical_name: impl Into<String>,
        type_declaration: FunctionTypeDeclaration,
        contract: OperationContractDeclaration,
        specializer: Arc<dyn CanonicalFunctionSpecializer>,
    ) -> MResult<OperationId> {
        self.insert_canonical_specializer_with_contracts(
            canonical_name,
            type_declaration,
            vec![contract],
            specializer,
        )
    }

    pub fn insert_canonical_specializer_with_contracts(
        &mut self,
        canonical_name: impl Into<String>,
        type_declaration: FunctionTypeDeclaration,
        contracts: Vec<OperationContractDeclaration>,
        specializer: Arc<dyn CanonicalFunctionSpecializer>,
    ) -> MResult<OperationId> {
        let canonical_name = canonical_name.into();
        let operation = OperationId::from_name(&canonical_name);
        let first = contracts.first().cloned().ok_or_else(|| {
            MechError::new(
                FunctionCatalogInvalidTypeDeclaration {
                    canonical_name: canonical_name.clone(),
                    reason: "a canonical specializer must declare at least one operation contract"
                        .into(),
                },
                None,
            )
            .with_compiler_loc()
        })?;
        self.insert_specializer_entry(FunctionSpecializerEntry {
            operation: crate::ResolvedOperationDescriptor::new(operation, canonical_name, first)?,
            operation_contracts: contracts.into_boxed_slice(),
            type_authority: SourceTypeAuthority::Schemes(type_declaration),
            specializer,
        })
    }

    pub fn insert_canonical_intrinsic_specializer(
        &mut self,
        canonical_name: impl Into<String>,
        contract: OperationContractDeclaration,
        specializer: Arc<dyn CanonicalFunctionSpecializer>,
    ) -> MResult<OperationId> {
        let canonical_name = canonical_name.into();
        let operation = OperationId::from_name(&canonical_name);
        self.insert_intrinsic_specializer_entry(FunctionSpecializerEntry {
            operation: crate::ResolvedOperationDescriptor::new(
                operation,
                canonical_name,
                contract.clone(),
            )?,
            operation_contracts: vec![contract].into_boxed_slice(),
            type_authority: SourceTypeAuthority::SyntaxDirectedIntrinsic,
            specializer,
        })
    }

    fn registered_operation_contracts(
        &self,
        operation: OperationId,
        canonical_name: &str,
    ) -> MResult<Box<[OperationContractDeclaration]>> {
        let mut contracts = self.deferred_runtime.as_ref()
            .and_then(|deferred| deferred.contracts.get(&operation))
            .cloned()
            .unwrap_or_default();
        for contract in self
            .runtime_by_binding
            .get(&RuntimeBindingSelector::Operation(operation))
            .into_iter()
            .flatten()
            .filter_map(|id| self.runtime_factories[id].semantic_contract())
        {
            if !contracts
                .last()
                .is_some_and(|previous| core::ptr::eq(*previous, contract))
            {
                contracts.push(contract);
            }
        }
        contracts.sort_unstable();
        contracts.dedup();
        if contracts.is_empty() {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: Some(operation),
                    reason: format!(
                        "source operation {canonical_name} has no catalog-declared operation contract"
                    ),
                },
                None,
            )
            .with_compiler_loc());
        }
        Ok(contracts.into_iter().cloned().collect())
    }

    pub fn insert_export(&mut self, export: FunctionExport) -> MResult<()> {
        validate_export(&export)?;

        if let Some(existing) = self.specializers.get(&export.operation)
            && existing.operation.canonical_name.as_ref() != export.canonical_name
        {
            return Err(MechError::new(
                FunctionCatalogOperationIdCollision {
                    operation: export.operation,
                    existing_name: existing.operation.canonical_name.to_string(),
                    incoming_name: export.canonical_name.clone(),
                },
                None,
            )
            .with_compiler_loc());
        }

        let module_key = match (&export.module, &export.item) {
            (Some(module), Some(item)) => Some((module.clone(), item.clone())),
            (None, None) => None,
            _ => unreachable!("validate_export rejects incomplete module/item pairs"),
        };

        if let Some(key) = &module_key
            && let Some(existing) = self.exports_by_module_item.get(key)
        {
            return Err(invalid_export_error(
                &export,
                format!(
                    "module item {:?}/{:?} conflicts with existing export {:?} (operation 0x{:016x})",
                    key.0,
                    key.1,
                    existing.canonical_name,
                    existing.operation.raw(),
                ),
            ));
        }

        if self
            .exports_by_operation
            .get(&export.operation)
            .is_some_and(|exports| exports.contains(&export))
        {
            return Err(invalid_export_error(
                &export,
                String::from("duplicate export"),
            ));
        }

        if let Some(key) = module_key {
            self.exports_by_module_item.insert(key, export.clone());
        }
        self.exports_by_operation
            .entry(export.operation)
            .or_default()
            .push(export);
        Ok(())
    }

    pub fn build(mut self) -> MResult<FunctionCatalog> {
        for (operation, exports) in &self.exports_by_operation {
            let Some(specializer) = self.specializers.get(operation) else {
                let export = &exports[0];
                return Err(MechError::new(
                    FunctionCatalogMissingExportSpecializer {
                        operation: *operation,
                        canonical_name: export.canonical_name.clone(),
                    },
                    None,
                )
                .with_compiler_loc());
            };

            for export in exports {
                validate_export(export)?;
                if specializer.operation.canonical_name.as_ref() != export.canonical_name {
                    return Err(MechError::new(
                        FunctionCatalogOperationIdCollision {
                            operation: *operation,
                            existing_name: specializer.operation.canonical_name.to_string(),
                            incoming_name: export.canonical_name.clone(),
                        },
                        None,
                    )
                    .with_compiler_loc());
                }
            }
        }

        for exports in self.exports_by_operation.values_mut() {
            exports.sort_by(|left, right| {
                left.module
                    .cmp(&right.module)
                    .then_with(|| left.item.cmp(&right.item))
                    .then_with(|| left.exposure.cmp(&right.exposure))
                    .then_with(|| left.canonical_name.cmp(&right.canonical_name))
            });
        }

        let mut exports_by_module = BTreeMap::<String, Vec<FunctionExport>>::new();
        for ((module, _), export) in &self.exports_by_module_item {
            exports_by_module
                .entry(module.clone())
                .or_default()
                .push(export.clone());
        }
        let all_exports = self
            .exports_by_operation
            .values()
            .flatten()
            .cloned()
            .collect();

        // Bindings have always been offered in ascending runtime ID order,
        // independently of installation order and of extensions to a catalog.
        for (selector, ids) in &mut self.runtime_by_binding {
            if let Some(id) = direct_family_id(&self.runtime_factories, *selector)
                && !ids.contains(id)
            {
                ids.push(*id);
            }
            ids.sort_unstable();
        }
        let catalog = FunctionCatalog {
            deferred_runtime: self.deferred_runtime.map(|registration| registration.load),
            runtime_factories: self.runtime_factories,
            runtime_by_binding: self.runtime_by_binding,
            specializers: self.specializers,
            intrinsic_specializers: self.intrinsic_specializers,
            resident_factories: self.resident_factories.into_values().collect(),
            exports_by_module_item: self.exports_by_module_item,
            exports_by_module,
            exports_by_operation: self.exports_by_operation,
            all_exports,
        };

        Ok(catalog)
    }

    fn insert_runtime_entry(&mut self, entry: RuntimeFunctionEntry) -> MResult<()> {
        if entry.name.is_empty() {
            return Err(MechError::new(
                FunctionCatalogInvalidName {
                    category: "runtime function",
                    name: entry.name,
                    id: entry.id.raw(),
                },
                None,
            )
            .with_compiler_loc());
        }

        #[cfg(feature = "native-plan")]
        if let Some(linkage) = &entry.native_linkage {
            validate_native_linkage(entry.id, &entry.name, linkage)?;
        }

        if matches!(&entry.operation_binding, RuntimeOperationBinding::Fixed(_))
            != entry.operation_contract.is_some()
        {
            return Err(MechError::new(
                RuntimeOperationBindingMismatch {
                    operation: None,
                    reason: format!(
                        "runtime function {} does not carry one authoritative contract for every fixed operation",
                        entry.name
                    ),
                },
                None,
            )
            .with_compiler_loc());
        }

        if let Some(deferred) = &mut self.deferred_runtime {
            if let (RuntimeOperationBinding::Fixed(operations), Some(contract)) =
                (&entry.operation_binding, entry.operation_contract)
            {
                for &operation in operations {
                    deferred.record(operation, contract);
                }
            }
            return Ok(());
        }

        if let RuntimeOperationBinding::Fixed(incoming_operations) = &entry.operation_binding {
            // Choose the same first conflict as a scan in runtime ID,
            // operation ID, and then execution target order.
            let conflict = incoming_operations
                .iter()
                .filter_map(|&operation| {
                    let owners = self.runtime_capabilities.get(&(operation, entry.signature))?;
                    Some((operation, owners))
                })
                .flat_map(|(operation, owners)| {
                    entry
                        .execution_targets
                        .iter()
                        .filter_map(move |target| {
                            owners[target as usize].map(|id| (id, operation, target))
                        })
                })
                .min();
            if let Some((id, operation, target)) = conflict {
                return Err(MechError::new(
                    FunctionCatalogDuplicateRuntimeCapability {
                        operation,
                        target,
                        signature: entry.signature,
                        existing_name: self.runtime_factories[&id].name.clone(),
                        incoming_name: entry.name,
                    },
                    None,
                )
                .with_compiler_loc());
            }
        }

        if let Some(existing) = self.runtime_factories.get(&entry.id) {
            let kind = if existing.name == entry.name {
                MechError::new(
                    FunctionCatalogDuplicateRuntimeFactory {
                        id: entry.id,
                        name: entry.name,
                    },
                    None,
                )
            } else {
                MechError::new(
                    FunctionCatalogRuntimeIdCollision {
                        id: entry.id,
                        existing_name: existing.name.clone(),
                        incoming_name: entry.name,
                    },
                    None,
                )
            };
            return Err(kind.with_compiler_loc());
        }

        match &entry.operation_binding {
            RuntimeOperationBinding::Fixed(operations) => {
                for operation in operations {
                    self.runtime_by_binding
                        .entry(RuntimeBindingSelector::Operation(*operation))
                        .or_default()
                        .push(entry.id);
                    index_runtime_capability(&mut self.runtime_capabilities, *operation, &entry);
                }
            }
            RuntimeOperationBinding::CompilerResolved(family) if family.raw() != entry.id.raw() => {
                self.runtime_by_binding
                    .entry(RuntimeBindingSelector::CompilerFamily(*family))
                    .or_default()
                    .push(entry.id);
            }
            RuntimeOperationBinding::CompilerResolved(_) => {}
        }
        self.runtime_factories.insert(entry.id, entry);
        Ok(())
    }

    fn insert_specializer_entry(
        &mut self,
        entry: FunctionSpecializerEntry,
    ) -> MResult<OperationId> {
        entry.operation.validate()?;
        if entry.operation.canonical_name.is_empty() {
            return Err(MechError::new(
                FunctionCatalogInvalidName {
                    category: "function operation",
                    name: entry.operation.canonical_name.to_string(),
                    id: entry.operation.id.raw(),
                },
                None,
            )
            .with_compiler_loc());
        }

        let SourceTypeAuthority::Schemes(declaration) = &entry.type_authority else {
            return Err(invalid_type_declaration(
                &entry.operation.canonical_name,
                "named source operations must be scheme-authoritative",
            ));
        };
        validate_type_declaration(&entry.operation.canonical_name, declaration)?;

        if let Some(existing) = self
            .specializers
            .get(&entry.operation.id)
            .or_else(|| self.intrinsic_specializers.get(&entry.operation.id))
        {
            let kind = if existing.operation.canonical_name == entry.operation.canonical_name {
                MechError::new(
                    FunctionCatalogDuplicateSpecializer {
                        operation: entry.operation.id,
                        canonical_name: entry.operation.canonical_name.to_string(),
                    },
                    None,
                )
            } else {
                MechError::new(
                    FunctionCatalogOperationIdCollision {
                        operation: entry.operation.id,
                        existing_name: existing.operation.canonical_name.to_string(),
                        incoming_name: entry.operation.canonical_name.to_string(),
                    },
                    None,
                )
            };
            return Err(kind.with_compiler_loc());
        }

        let operation = entry.operation.id;
        self.specializers.insert(operation, entry);
        Ok(operation)
    }

    fn insert_intrinsic_specializer_entry(
        &mut self,
        entry: FunctionSpecializerEntry,
    ) -> MResult<OperationId> {
        entry.operation.validate()?;
        if entry.operation.canonical_name.is_empty() {
            return Err(MechError::new(
                FunctionCatalogInvalidName {
                    category: "function intrinsic",
                    name: entry.operation.canonical_name.to_string(),
                    id: entry.operation.id.raw(),
                },
                None,
            )
            .with_compiler_loc());
        }

        if !matches!(
            entry.type_authority,
            SourceTypeAuthority::SyntaxDirectedIntrinsic
        ) {
            return Err(invalid_type_declaration(
                &entry.operation.canonical_name,
                "parser-only intrinsics must be explicitly syntax-directed",
            ));
        }

        if let Some(existing) = self
            .intrinsic_specializers
            .get(&entry.operation.id)
            .or_else(|| self.specializers.get(&entry.operation.id))
        {
            let kind = if existing.operation.canonical_name == entry.operation.canonical_name {
                MechError::new(
                    FunctionCatalogDuplicateSpecializer {
                        operation: entry.operation.id,
                        canonical_name: entry.operation.canonical_name.to_string(),
                    },
                    None,
                )
            } else {
                MechError::new(
                    FunctionCatalogOperationIdCollision {
                        operation: entry.operation.id,
                        existing_name: existing.operation.canonical_name.to_string(),
                        incoming_name: entry.operation.canonical_name.to_string(),
                    },
                    None,
                )
            };
            return Err(kind.with_compiler_loc());
        }

        let operation = entry.operation.id;
        self.intrinsic_specializers.insert(operation, entry);
        Ok(operation)
    }
}

fn invalid_type_declaration(canonical_name: &str, reason: impl Into<String>) -> MechError {
    MechError::new(
        FunctionCatalogInvalidTypeDeclaration {
            canonical_name: canonical_name.into(),
            reason: reason.into(),
        },
        None,
    )
    .with_compiler_loc()
}

fn validate_type_declaration(
    canonical_name: &str,
    declaration: &FunctionTypeDeclaration,
) -> MResult<()> {
    if declaration.overloads.is_empty() && declaration.template.is_none() {
        return Err(invalid_type_declaration(
            canonical_name,
            "at least one overload is required",
        ));
    }
    if declaration.template.is_some() && !declaration.overloads.is_empty() {
        return Err(invalid_type_declaration(
            canonical_name,
            "a declaration cannot combine fixed overloads with a source scheme template",
        ));
    }
    if let Some(names) = &declaration.parameter_names {
        let unique = names.iter().collect::<BTreeSet<_>>();
        if declaration.template.is_some_and(|template| {
            !matches!(template, SourceSchemeTemplate::Addition | SourceSchemeTemplate::TableSortIndices | SourceSchemeTemplate::SequenceSortIndices) || names.len() != 2
        }) || unique.len() != names.len() || names.iter().any(|name| name.is_empty())
            || declaration.overloads.iter().any(|overload| {
                !matches!(overload.scheme.inputs(), InputKindScheme::Fixed(inputs) if inputs.len() == names.len())
                    || overload.input_layout.iter().any(|input| *input != SourceInputKind::Value)
            }) {
            return Err(invalid_type_declaration(canonical_name, "parameter names require unique nonempty names and equal fixed value arity"));
        }
    }
    let mut ids = BTreeSet::new();
    for (index, overload) in declaration.overloads.iter().enumerate() {
        if !ids.insert(overload.id) {
            return Err(invalid_type_declaration(
                canonical_name,
                format!("overload ID {} is repeated", overload.id),
            ));
        }
        let value_slots = overload
            .input_layout
            .iter()
            .filter(|input| **input == SourceInputKind::Value)
            .count();
        let expected_values = match overload.scheme.inputs() {
            InputKindScheme::Fixed(inputs) => inputs.len(),
            InputKindScheme::Variadic { prefix, .. } => prefix.len() + 1,
        };
        if value_slots != expected_values {
            return Err(invalid_type_declaration(
                canonical_name,
                format!(
                    "overload {} has {value_slots} Value slots but its scheme has {expected_values} inputs",
                    overload.id,
                ),
            ));
        }
        if overload.output_schema_rules.len() != overload.scheme.outputs().len() {
            return Err(invalid_type_declaration(
                canonical_name,
                format!(
                    "overload {} has {} outputs but {} output schema rules",
                    overload.id,
                    overload.scheme.outputs().len(),
                    overload.output_schema_rules.len(),
                ),
            ));
        }
        if declaration.overloads[..index].iter().any(|existing| {
            existing.input_layout == overload.input_layout && existing.scheme == overload.scheme
        }) {
            return Err(invalid_type_declaration(
                canonical_name,
                format!(
                    "overload {} duplicates an earlier semantic declaration",
                    overload.id
                ),
            ));
        }
    }
    Ok(())
}

#[cfg(feature = "native-plan")]
fn validate_native_linkage(
    id: RuntimeFunctionId,
    name: &str,
    linkage: &NativeFunctionLinkage,
) -> MResult<()> {
    if !is_cargo_package_name(linkage.package) {
        return Err(invalid_native_linkage_error(
            id,
            name,
            linkage,
            format!("package {:?} must match [a-z][a-z0-9-]*", linkage.package,),
        ));
    }

    if !is_rust_identifier(linkage.crate_name) {
        return Err(invalid_native_linkage_error(
            id,
            name,
            linkage,
            format!(
                "crate name {:?} must match [A-Za-z_][A-Za-z0-9_]*",
                linkage.crate_name,
            ),
        ));
    }

    let valid_installer = linkage.installer_path.split_once("::").is_some_and(|(first, rest)| {
        is_rust_identifier(first) && rest.split("::").all(is_rust_identifier)
    });
    if !valid_installer {
        return Err(invalid_native_linkage_error(
            id,
            name,
            linkage,
            format!(
                "installer path {:?} must contain at least two `::`-separated identifiers",
                linkage.installer_path,
            ),
        ));
    }

    if linkage.cargo_features.is_empty() {
        return Err(invalid_native_linkage_error(
            id,
            name,
            linkage,
            String::from("Cargo features must not be empty"),
        ));
    }

    for feature in &linkage.cargo_features {
        if !is_cargo_feature_name(feature) {
            return Err(invalid_native_linkage_error(
                id,
                name,
                linkage,
                format!(
                    "Cargo feature {:?} must match [A-Za-z_][A-Za-z0-9_-]*",
                    feature,
                ),
            ));
        }
    }

    for features in linkage.cargo_features.windows(2) {
        if features[0] == features[1] {
            return Err(invalid_native_linkage_error(
                id,
                name,
                linkage,
                format!("Cargo feature {:?} is duplicated", features[0]),
            ));
        }
        if features[0] > features[1] {
            return Err(invalid_native_linkage_error(
                id,
                name,
                linkage,
                String::from("Cargo features must be sorted"),
            ));
        }
    }

    Ok(())
}

#[cfg(feature = "native-plan")]
fn invalid_native_linkage_error(
    id: RuntimeFunctionId,
    name: &str,
    linkage: &NativeFunctionLinkage,
    reason: String,
) -> MechError {
    MechError::new(
        FunctionCatalogInvalidNativeLinkage {
            id,
            name: String::from(name),
            linkage: linkage.clone(),
            reason,
        },
        None,
    )
    .with_compiler_loc()
}

#[cfg(feature = "native-plan")]
fn is_cargo_package_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
}

#[cfg(feature = "native-plan")]
fn is_rust_identifier(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

#[cfg(feature = "native-plan")]
fn is_cargo_feature_name(name: &str) -> bool {
    let mut bytes = name.bytes();
    bytes
        .next()
        .is_some_and(|byte| byte.is_ascii_alphabetic() || byte == b'_')
        && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

/// Declares one runtime factory together with its exact native-build linkage.
///
/// The private registration function is intended for the owner's aggregate
/// runtime installer. The public, documentation-hidden installer is the only
/// entry point generated native applications call.
#[macro_export]
macro_rules! declare_native_runtime_factory {
    (
        cfg: $cfg:meta,

        registration: $registration:ident,
        installer: $installer:ident,

        name: $name:expr,
        factory_type: $factory:ty,
        contract: $contract:expr,
        compiler_family: $compiler_family:expr,

        package: $package:literal,
        crate_name: $crate_name:literal,
        installer_path: $installer_path:expr,

        extra_cargo_features: [$($cargo_feature:expr),* $(,)?],
    ) => {
        #[cfg($cfg)]
        pub(crate) fn $registration(
            builder: &mut $crate::FunctionCatalogBuilder,
        ) -> $crate::MResult<()> {
            if builder.defers_runtime_factories() {
                return Ok(());
            }
            #[cfg(feature = "native-plan")]
            {
                return builder.insert_declared_native_factory::<$factory>(
                    $name,
                    $contract,
                    || $crate::NativeFunctionLinkage::for_factory::<$factory>(
                        $package, $crate_name, $installer_path, &[$($cargo_feature),*],
                    ),
                    $compiler_family,
                );
            }

            #[cfg(not(feature = "native-plan"))]
            {
                builder.insert_runtime_factory::<$factory>(
                    $name,
                    $contract,
                    $compiler_family,
                )
            }
        }

        #[doc(hidden)]
        #[cfg(feature = "native-link")]
        #[cfg($cfg)]
        pub fn $installer(
            builder: &mut $crate::FunctionCatalogBuilder,
        ) -> $crate::MResult<()> {
            builder.insert_runtime_factory::<$factory>(
                $name,
                $contract,
                $compiler_family,
            )
        }
    };

    (
        cfg: $cfg:meta,

        registration: $registration:ident,
        installer: $installer:ident,

        name: $name:expr,
        factory_type: $factory:ty,
        contract: $contract:expr,
        operations: $operations:expr,

        package: $package:literal,
        crate_name: $crate_name:literal,
        installer_path: $installer_path:expr,

        extra_cargo_features: [$($cargo_feature:expr),* $(,)?],
    ) => {
        #[cfg($cfg)]
        pub(crate) fn $registration(
            builder: &mut $crate::FunctionCatalogBuilder,
        ) -> $crate::MResult<()> {
            if builder.defers_runtime_factories() {
                return builder.record_deferred_factory_contract::<$factory>($operations);
            }
            #[cfg(feature = "native-plan")]
            {
                return builder.insert_declared_native_factory_for_operations::<$factory>(
                    $name,
                    $contract,
                    || $crate::NativeFunctionLinkage::for_factory::<$factory>(
                        $package, $crate_name, $installer_path, &[$($cargo_feature),*],
                    ),
                    $operations,
                );
            }

            #[cfg(not(feature = "native-plan"))]
            {
                builder.insert_runtime_factory_for_operations::<$factory>(
                    $name,
                    $contract,
                    $operations,
                )
            }
        }

        #[doc(hidden)]
        #[cfg(feature = "native-link")]
        #[cfg($cfg)]
        pub fn $installer(
            builder: &mut $crate::FunctionCatalogBuilder,
        ) -> $crate::MResult<()> {
            builder.insert_runtime_factory_for_operations::<$factory>(
                $name,
                $contract,
                $operations,
            )
        }
    };

}

fn invalid_export_error(export: &FunctionExport, reason: String) -> MechError {
    MechError::new(
        FunctionCatalogInvalidExport {
            operation: export.operation,
            canonical_name: export.canonical_name.clone(),
            module: export.module.clone(),
            item: export.item.clone(),
            reason,
        },
        None,
    )
    .with_compiler_loc()
}

fn validate_export(export: &FunctionExport) -> MResult<()> {
    if export.canonical_name.is_empty() {
        return Err(invalid_export_error(
            export,
            String::from("canonical name must not be empty"),
        ));
    }

    let expected = OperationId::from_name(&export.canonical_name);
    if expected != export.operation {
        return Err(invalid_export_error(
            export,
            format!(
                "canonical name hashes to 0x{:016x}, not 0x{:016x}",
                expected.raw(),
                export.operation.raw(),
            ),
        ));
    }

    match export.exposure {
        FunctionExposure::Internal | FunctionExposure::Prelude => {
            if export.module.is_none() && export.item.is_none() {
                Ok(())
            } else {
                Err(invalid_export_error(
                    export,
                    String::from("internal and prelude exports cannot declare a module or item"),
                ))
            }
        }
        FunctionExposure::ModuleOnly => match (&export.module, &export.item) {
            (Some(module), Some(_)) if module.is_empty() => Err(invalid_export_error(
                export,
                String::from("module name must not be empty"),
            )),
            (Some(_), Some(item)) if item.is_empty() => Err(invalid_export_error(
                export,
                String::from("item name must not be empty"),
            )),
            (Some(_), Some(_)) => Ok(()),
            _ => Err(invalid_export_error(
                export,
                String::from("module-only exports must declare both a module and an item"),
            )),
        },
    }
}

#[cfg(test)]
#[path = "tests/catalog.rs"]
mod tests;
