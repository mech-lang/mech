//! Ordinary pure String splitting, joining, replacement and radix rendering.
use crate::*;
use mech_core::snapshot::{SequenceView, prospective_string_value_footprint};
use std::sync::LazyLock;

#[path = "text_radix.rs"]
mod radix;
pub(crate) use radix::digits as radix_digits;

#[cfg(any(test, feature = "resident-artifact"))]
#[path = "text_line_count.rs"]
mod text_line_count;
#[cfg(feature = "resident-artifact")]
pub(crate) use text_line_count::count as line_count;
#[cfg(feature = "native-artifact")]
#[path = "text_line_offsets.rs"]
mod text_line_offsets;
#[cfg(feature = "native-artifact")]
pub(crate) use text_line_offsets::try_for_each_lf;

pub(crate) fn invalid(message: &'static str) -> MechError {
    MechError::new(
        GenericError {
            msg: message.into(),
        },
        None,
    )
    .with_compiler_loc()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Operation {
    Lines,
    Split,
    SplitOnce,
    Join,
    Replace,
    FormatRadix,
}
impl Operation {
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Lines => "text/lines",
            Self::Split => "text/split",
            Self::SplitOnce => "text/split-once",
            Self::Join => "text/join",
            Self::Replace => "text/replace",
            Self::FormatRadix => "number/format-radix",
        }
    }
    pub(crate) fn arity(self) -> usize {
        match self {
            Self::Lines | Self::Split => 1,
            Self::Join | Self::SplitOnce | Self::FormatRadix => 2,
            Self::Replace => 3,
        }
    }

    pub(crate) fn outputs_row(self) -> bool {
        matches!(self, Self::Lines | Self::Split)
    }
    pub(crate) fn contract(self) -> &'static OperationContractDeclaration {
        match self {
            Self::Lines => &LINES,
            Self::Split => &SPLIT,
            Self::SplitOnce => &SPLIT_ONCE,
            Self::Join => &JOIN,
            Self::Replace => &REPLACE,
            Self::FormatRadix => &FORMAT_RADIX,
        }
    }
}
static LINES: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract("text/lines", 1, true).unwrap());
static JOIN: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract("text/join", 2, false).unwrap());
static SPLIT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract("text/split", 1, true).unwrap());
static SPLIT_ONCE: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract("text/split-once", 2, false).unwrap());
static REPLACE: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract("text/replace", 3, false).unwrap());
static FORMAT_RADIX: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| mech_core::maintained_operation_contract("number/format-radix", 2, false).unwrap());

pub(crate) fn is_string_matrix(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Matrix {element, dimensions}
        if element.as_ref() == &SchemaBody::String && dimensions.len() == 2)
}

pub(crate) fn is_optional_string_pair(body: &SchemaBody) -> bool {
    matches!(body, SchemaBody::Option(item) if
        matches!(item.as_ref(), SchemaBody::Tuple(fields) if
            fields.as_ref() == [SchemaBody::String, SchemaBody::String]))
}

pub(crate) fn split_once_footprint(payload_bytes: u64) -> Option<mech_core::snapshot::ValueFootprint> {
    // The option owns a tuple with two String fields. Include the outer
    // Value, four ValueData nodes, both length prefixes and the presence tag.
    let retained = (core::mem::size_of::<Value>() + 4 * core::mem::size_of::<ValueData>()) as u64;
    Some(mech_core::snapshot::ValueFootprint {
        retained_bytes: retained.checked_add(payload_bytes)?,
        encoded_bytes: 17_u64.checked_add(payload_bytes)?,
        node_count: 5,
    })
}

fn validate(operation: Operation, output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    if inputs.len() != operation.arity() {
        return Err(invalid("text operation arity mismatch"));
    }
    let source = inputs[0].closed_schema_body()?;
    let target = output.closed_schema_body()?;
    let valid = match operation {
        Operation::Lines | Operation::Split => {
            source == SchemaBody::String
                && is_string_matrix(&target)
                && matches!(&target, SchemaBody::Matrix {dimensions, ..} if dimensions[0] == DimensionExpr::Constant(1))
        }
        Operation::Join => {
            is_string_matrix(&source)
                && target == SchemaBody::String
                && inputs[1].closed_schema_body()? == SchemaBody::String
        }
        Operation::SplitOnce => source == SchemaBody::String
            && inputs[1].closed_schema_body()? == SchemaBody::String
            && is_optional_string_pair(&target),
        Operation::Replace => source == SchemaBody::String
            && target == SchemaBody::String
            && inputs[1].closed_schema_body()? == SchemaBody::String
            && inputs[2].closed_schema_body()? == SchemaBody::String,
        Operation::FormatRadix => {
            let word = SchemaBody::UnsignedInteger(IntegerWidth::W64);
            source == word && target == SchemaBody::String
                && inputs[1].closed_schema_body()? == word
        }
    };
    if valid {
        Ok(())
    } else {
        Err(invalid(
            "text operation requires its declared String schemas",
        ))
    }
}
fn validate_lines(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate(Operation::Lines, output, inputs)
}
fn validate_join(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate(Operation::Join, output, inputs)
}
fn validate_split(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate(Operation::Split, output, inputs)
}
fn validate_split_once(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate(Operation::SplitOnce, output, inputs)
}
fn validate_replace(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate(Operation::Replace, output, inputs)
}
fn validate_format_radix(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    validate(Operation::FormatRadix, output, inputs)
}

#[derive(Clone, Copy)]
struct Bounds {
    count: u64,
    payload: u64,
    input_bytes: u64,
}
fn overflow() -> MechError {
    invalid("text operation demand exceeds u64")
}
fn byte_bound(value: CurrentMemoryFootprint) -> MResult<u64> {
    value
        .encoded_bytes
        .max(value.payload_bytes)
        .checked_add(value.fixed_bytes)
        .ok_or_else(overflow)
}
fn bounds(operation: Operation, inputs: &[CurrentMemoryFootprint], count: u64) -> MResult<Bounds> {
    let source = byte_bound(inputs[0])?;
    match operation {
        Operation::Lines | Operation::Split => Ok(Bounds {
            // A byte can end at most one line. This is an envelope, not an
            // observation of the input payload during planning.
            count: source.checked_add(1).ok_or_else(overflow)?,
            payload: source,
            input_bytes: source,
        }),
        Operation::Join => {
            let separator = byte_bound(inputs[1])?;
            Ok(Bounds {
                count: 1,
                payload: if count == 0 {
                    0
                } else {
                    source
                        .checked_add(separator.checked_mul(count - 1).ok_or_else(overflow)?)
                        .ok_or_else(overflow)?
                },
                input_bytes: source.checked_add(separator).ok_or_else(overflow)?,
            })
        }
        Operation::Replace => {
            let needle = byte_bound(inputs[1])?;
            let replacement = byte_bound(inputs[2])?;
            let matches = source.checked_add(1).ok_or_else(overflow)?;
            let payload = replacement.checked_mul(matches)
                .and_then(|bytes| bytes.checked_add(source))
                .ok_or_else(overflow)?;
            Ok(Bounds {
                count: 1,
                payload,
                input_bytes: source.checked_add(needle)
                    .and_then(|bytes| bytes.checked_add(replacement))
                    .ok_or_else(overflow)?,
            })
        }
        Operation::SplitOnce => Ok(Bounds {
            count: 1,
            payload: source,
            input_bytes: source.checked_add(byte_bound(inputs[1])?).ok_or_else(overflow)?,
        }),
        Operation::FormatRadix => Ok(Bounds { count: 1, payload: 64, input_bytes: 64 }),
    }
}

#[derive(Debug)]
struct TextRuntime {
    operation: Operation,
    inputs: Vec<ValueCell>,
    output: ValueCell,
}
impl TextRuntime {
    fn new(operation: Operation, invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        validate(
            operation,
            invocation.output_cell(),
            invocation.input_cells(),
        )?;
        Ok(Box::new(Self {
            operation,
            inputs: invocation.input_cells().to_vec(),
            output: invocation.output_cell().clone(),
        }))
    }
    fn planned_bounds(
        &self,
        input: &ResolvedValueDescriptor,
        footprints: &[CurrentMemoryFootprint],
    ) -> MResult<Bounds> {
        let count = if self.operation == Operation::Join {
            let SchemaBody::Matrix { dimensions, .. } = input.schema().body() else {
                return Err(invalid("text/join expects a matrix descriptor"));
            };
            dimensions.iter().try_fold(1u64, |count, dimension| {
                count
                    .checked_mul(
                        input
                            .shape()
                            .resolve_dimension(dimension)
                            .map_err(MechError::from)?,
                    )
                    .ok_or_else(overflow)
            })?
        } else {
            1
        };
        bounds(self.operation, footprints, count)
    }
    fn footprint(&self, bounds: Bounds) -> MResult<CurrentMemoryFootprint> {
        let parameters = self.output.shape().parameter_values().len();
        let value = if self.operation == Operation::SplitOnce {
            split_once_footprint(bounds.payload).ok_or_else(overflow)?
        } else {
            prospective_string_value_footprint(
                parameters,
                self.operation.outputs_row(),
                bounds.count,
                bounds.payload,
            )
            .map_err(|_| overflow())?
        };
        Ok(CurrentMemoryFootprint {
            logical_elements: bounds.count,
            payload_bytes: value.retained_bytes,
            encoded_bytes: value.encoded_bytes,
            retained_nodes: value.node_count,
            shape_parameter_count: parameters as u64,
            schema_bytes: self
                .output
                .retained_schema_table()
                .clone_allocation_bound_bytes()
                .ok_or_else(overflow)?,
            ..CurrentMemoryFootprint::default()
        })
    }
    fn construct(
        &self,
        construction: &mut FrozenSnapshotConstruction,
        inputs: &[Value],
    ) -> MResult<Value> {
        let string = |index: usize| match inputs[index].data() {
            ValueData::String(value) => Ok(value.as_ref()),
            _ => Err(invalid("text operation expects String")),
        };
        match self.operation {
            Operation::Lines => self.construct_row(construction, string(0)?.lines()),
            Operation::Split => self.construct_row(construction, string(0)?.split_whitespace()),
            Operation::SplitOnce => {
                let value = if let Some((left, right)) = string(0)?.split_once(string(1)?) {
                    let fields = [left, right];
                    let tuple = construction.try_boxed_slice_with(2, |construction, index| {
                        Ok(ValueDataDraft::String(
                            construction.try_concatenate_string(fields[index], "")?,
                        ))
                    })?;
                    Some(construction.try_box(ValueDataDraft::Tuple(tuple))?)
                } else {
                    None
                };
                construction.try_rebuild_data_draft(
                    &self.output,
                    ValueDataDraft::Option(mech_core::snapshot::OptionDraft {
                        present: value.is_some(),
                        value,
                    }),
                )
            }
            Operation::Join => {
                let ValueData::Matrix(matrix) = inputs[0].data() else {
                    return Err(invalid("text/join expects a String matrix"));
                };
                let SequenceView::String(strings) = matrix.elements() else {
                    return Err(invalid("text/join expects String elements"));
                };
                self.construct_join(construction, strings.iter().map(AsRef::as_ref), string(1)?)
            }
            Operation::Replace => self.construct_join(construction, string(0)?.split(string(1)?), string(2)?),
            Operation::FormatRadix => {
                let [value, radix] = inputs else { return Err(invalid("number/format-radix expects two inputs")); };
                let (ValueData::U64(value), ValueData::U64(radix)) = (value.data(), radix.data()) else {
                    return Err(invalid("number/format-radix expects unsigned words"));
                };
                let mut buffer = [0; 64];
                let digits = radix_digits(*value, *radix, &mut buffer)
                    .ok_or_else(|| invalid("radix must be between 2 and 36"))?;
                self.construct_join(construction, core::iter::once(digits), "")
            }
        }
    }

    fn construct_row<'a>(
        &self,
        construction: &mut FrozenSnapshotConstruction,
        mut parts: impl Iterator<Item = &'a str> + Clone,
    ) -> MResult<Value> {
        let count = parts.clone().count();
        let values = construction.try_boxed_slice_with(count, |construction, _| {
            Ok(ValueDataDraft::String(
                construction.try_concatenate_string(parts.next().expect("counted text parts"), "")?,
            ))
        })?;
        let dimensions = construction.try_boxed_slice_with(2, |_, axis| {
            Ok(if axis == 0 { 1 } else { count as u64 })
        })?;
        construction.try_rebuild_matrix_drafts(&self.output, dimensions, values)
    }

    fn construct_join<'a>(
        &self,
        construction: &mut FrozenSnapshotConstruction,
        parts: impl Iterator<Item = &'a str> + Clone,
        separator: &str,
    ) -> MResult<Value> {
        let (count, bytes) = parts.clone().try_fold((0usize, 0usize), |(count, bytes), text| {
            Some((count.checked_add(1)?, bytes.checked_add(text.len())?))
        }).ok_or_else(overflow)?;
        let bytes = separator.len().checked_mul(count.saturating_sub(1))
            .and_then(|separators| bytes.checked_add(separators)).ok_or_else(overflow)?;
        let mut joined = construction.try_vec_with_capacity(bytes)?;
        for (index, text) in parts.enumerate() {
            if index != 0 {
                joined.extend_from_slice(separator.as_bytes());
            }
            joined.extend_from_slice(text.as_bytes());
        }
        let joined =
            String::from_utf8(joined).map_err(|_| invalid("text assembly produced invalid UTF-8"))?;
        construction.try_rebuild_data_draft(&self.output, ValueDataDraft::String(joined))
    }
}
impl MechFunctionImpl for TextRuntime {
    fn planned_output_footprints_with_request(
        &self,
        request: &ExecutionDemandPlanningRequest<'_>,
    ) -> MResult<Option<Box<[CurrentMemoryFootprint]>>> {
        let mut inputs = [CurrentMemoryFootprint::default(); 3];
        for (index, footprint) in inputs.iter_mut().take(self.inputs.len()).enumerate() {
            *footprint = request.input_footprint(index)
                .map_err(|error| MechError::new(error, None).with_compiler_loc())?;
        }
        Ok(Some(
            vec![self.footprint(self.planned_bounds(&request.inputs[0], &inputs)?)?]
                .into_boxed_slice(),
        ))
    }
    fn planned_execution_demand(
        &self,
        request: &ExecutionDemandPlanningRequest<'_>,
    ) -> MResult<PlannedExecutionDemand> {
        let mut inputs = [CurrentMemoryFootprint::default(); 3];
        for (index, footprint) in inputs.iter_mut().take(self.inputs.len()).enumerate() {
            *footprint = request.input_footprint(index)
                .map_err(|error| MechError::new(error, None).with_compiler_loc())?;
        }
        let bounds = self.planned_bounds(&request.inputs[0], &inputs)?;
        let footprint = self.footprint(bounds)?;
        let scratch = footprint
            .payload_bytes
            .checked_mul(4)
            .and_then(|bytes| bytes.checked_add(bounds.input_bytes.checked_mul(4)?))
            .and_then(|bytes| bytes.checked_add(footprint.schema_bytes.checked_mul(4)?))
            .ok_or_else(overflow)?;
        let compute = bounds
            .payload
            .checked_add(bounds.input_bytes)
            .and_then(|work| work.checked_add(bounds.count))
            .and_then(|work| work.checked_add(footprint.schema_bytes))
            .and_then(|work| work.checked_mul(16))
            .ok_or_else(overflow)?;
        Ok(PlannedExecutionDemand {
            temporary_bytes: scratch,
            cloned_bytes: scratch,
            retained_nodes: footprint
                .retained_nodes
                .checked_mul(4)
                .ok_or_else(overflow)?,
            work: WorkDemand {
                compute,
                ..WorkDemand::default()
            },
        })
    }
    fn solve_managed(
        &self,
        frame: &mut KernelMemoryFrame<'_>,
        _: &mut dyn MechExecutionServices,
    ) -> MResult<ReactiveSolveStatus> {
        // Reuse the exact frozen input witnesses admitted by this frame. The
        // implementation keeps no cross-call planning cache or ambient views.
        let descriptor = frame.input_cell_descriptor(&self.inputs[0], 0)?;
        let mut footprints = [CurrentMemoryFootprint::default(); 3];
        for (index, input) in self.inputs.iter().enumerate() {
            footprints[index] = frame.input_cell_footprint(input, index)?;
        }
        let footprint = self.footprint(self.planned_bounds(descriptor, &footprints)?)?;
        frame.with_admitted_canonical_output(&self.output, footprint, |frame, construction| {
            let mut inputs = construction.try_vec_with_capacity(self.inputs.len())?;
            for (index, input) in self.inputs.iter().enumerate() {
                inputs.push(frame.snapshot_input_cell_with_construction(input, index, construction)?);
            }
            Ok(((), self.construct(construction, &inputs)?))
        })?;
        Ok(ReactiveSolveStatus::Changed)
    }
    fn semantic_operation_name(&self) -> Option<&str> {
        Some(self.operation.name())
    }
    fn semantic_operation_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(self.operation.contract())
    }
    fn to_string(&self) -> String {
        self.operation.name().into()
    }
}
#[cfg(feature = "semantic-compiler")]
impl MechFunctionCompiler for TextRuntime {
    fn compiler_owned_value_cells(&self) -> Vec<ValueCell> {
        self.inputs
            .iter()
            .cloned()
            .chain(std::iter::once(self.output.clone()))
            .collect()
    }
    fn compile(&self, context: &mut dyn BytecodeCompilerContext) -> MResult<Register> {
        let output = compile_value_cell_register(&self.output, context)?;
        let function = context.function_id(self.operation.name())?;
        let inputs = self.inputs.iter().map(|input| compile_value_cell_register(input, context))
            .collect::<MResult<Vec<_>>>()?;
        match inputs.as_slice() {
            [first] => context.emit_unop(function, output, *first),
            [first, second] => context.emit_binop(function, output, *first, *second),
            [first, second, third] => context.emit_ternop(function, output, *first, *second, *third),
            _ => return Err(invalid("text operation arity mismatch")),
        }
        Ok(output)
    }
}
macro_rules! factory {
    ($name:ident, $operation:ident, $signature:expr) => {
        struct $name;
        impl MechFunctionFactory for $name {
            const SIGNATURE: RuntimeFunctionSignature = $signature;
            fn implementation_memory_class() -> ImplementationMemoryClass {
                ImplementationMemoryClass::CanonicalFinalize
            }
            fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
                TextRuntime::new(Operation::$operation, invocation)
            }
            fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
                Some(Operation::$operation.contract())
            }
        }
    };
}
factory!(
    LinesRuntime,
    Lines,
    RuntimeFunctionSignature::unary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue
    )
);
factory!(
    JoinRuntime,
    Join,
    RuntimeFunctionSignature::binary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue
    )
);
factory!(
    SplitRuntime,
    Split,
    RuntimeFunctionSignature::unary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue
    )
);
factory!(
    SplitOnceRuntime,
    SplitOnce,
    RuntimeFunctionSignature::binary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue
    )
);
factory!(
    ReplaceRuntime,
    Replace,
    RuntimeFunctionSignature::ternary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue
    )
);
factory!(
    FormatRadixRuntime,
    FormatRadix,
    RuntimeFunctionSignature::binary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue
    )
);
macro_rules! registration {
    ($register:ident, $install:ident, $factory:ty, $name:literal, $validator:ident) => {
        mech_core::declare_native_runtime_factory! {
            cfg: feature = "pure_text", registration: $register, installer: $install,
            name: $name, factory_type: $factory,
            contract: RuntimeFunctionContract::canonical_custom($name, RuntimeOutputAliasPolicy::DisallowInputAlias, $validator),
            operations: [OperationId::from_name($name)],
            package: "mech-engine", crate_name: "mech_engine",
            installer_path: concat!("mech_engine::__mech_native::", stringify!($install)),
            extra_cargo_features: ["pure_text"],
        }
    };
}
registration!(
    register_lines,
    install_text_lines,
    LinesRuntime,
    "text/lines",
    validate_lines
);
registration!(
    register_join,
    install_text_join,
    JoinRuntime,
    "text/join",
    validate_join
);
registration!(register_split, install_text_split, SplitRuntime, "text/split", validate_split);
registration!(register_split_once, install_text_split_once, SplitOnceRuntime, "text/split-once", validate_split_once);
registration!(register_replace, install_text_replace, ReplaceRuntime, "text/replace", validate_replace);
registration!(
    register_format_radix,
    install_number_format_radix,
    FormatRadixRuntime,
    "number/format-radix",
    validate_format_radix
);
pub(crate) fn install_runtime(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    register_lines(builder)?;
    register_join(builder)?;
    register_split(builder)?;
    register_split_once(builder)?;
    register_replace(builder)?;
    register_format_radix(builder)
}

#[cfg(feature = "semantic-compiler")]
struct SourceOperation(Operation);
#[cfg(feature = "semantic-compiler")]
impl CanonicalFunctionSpecializer for SourceOperation {
    fn specialize_invocation(
        &self,
        invocation: &SpecializationInvocation,
        context: &mut SpecializationContext<'_>,
    ) -> MResult<SpecializedFunction> {
        if invocation.len() != self.0.arity() {
            return Err(invalid("text operation arity mismatch"));
        }
        let inputs = invocation.inputs().iter().collect::<Vec<_>>();
        // The line count is discovered during admitted execution. No payload
        // evaluation is needed to seed the Turn-scoped lower-bound shape.
        let shape = if self.0.outputs_row() {
            vec![1, 0].into_boxed_slice()
        } else {
            Box::new([])
        };
        context.bind_resolved_runtime(
            RuntimeBindingSelector::Operation(OperationId::from_name(self.0.name())),
            ExecutionTarget::DirectRuntime,
            vec![shape].into_boxed_slice(),
            &inputs,
        )
    }
}
#[cfg(feature = "semantic-compiler")]
pub(crate) fn install_source(builder: &mut FunctionCatalogBuilder) -> MResult<()> {
    for operation in [
        Operation::Lines, Operation::Join, Operation::Split, Operation::SplitOnce,
        Operation::Replace, Operation::FormatRadix,
    ] {
        let name = operation.name();
        let (module, item) = name.split_once('/').expect("standard text operation has a module");
        let id = builder.insert_maintained_specializer_with_contracts(
            name,
            vec![operation.contract().clone()],
            std::sync::Arc::new(SourceOperation(operation)),
        )?;
        builder.insert_export(FunctionExport {
            operation: id,
            canonical_name: name.into(),
            module: Some(module.into()),
            item: Some(item.into()),
            exposure: FunctionExposure::ModuleOnly,
        })?;
    }
    Ok(())
}
