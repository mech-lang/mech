use crate::*;
use mech_core::snapshot::{checked_numeric_sum, numeric_sum_element};

const NAME: &str = "stats/sum";

pub(super) static CONTRACT: LazyLock<OperationContractDeclaration> =
    LazyLock::new(|| maintained_operation_contract(NAME, 1, false).expect("stats/sum contract"));

fn validate(output: &ValueCell, inputs: &[ValueCell]) -> MResult<()> {
    let [input] = inputs else {
        return Err(function_shape_contract_violation(
            NAME,
            "expected one input",
        ));
    };
    let SchemaBody::Matrix {
        element,
        dimensions,
    } = input.closed_schema_body()?
    else {
        return Err(function_shape_contract_violation(
            NAME,
            "expected a numeric matrix",
        ));
    };
    if dimensions.len() != 2
        || !numeric_sum_element(&element)
        || *element != output.closed_schema_body()?
    {
        return Err(function_shape_contract_violation(
            NAME,
            "expected a rank-two numeric matrix and a scalar of its element kind",
        ));
    }
    Ok(())
}

#[derive(Debug)]
pub(super) struct CanonicalSum {
    input: ValueCell,
    output: ValueCell,
}

impl MechFunctionFactory for CanonicalSum {
    const SIGNATURE: RuntimeFunctionSignature = RuntimeFunctionSignature::unary(
        FunctionValueRepresentation::AnyValue,
        FunctionValueRepresentation::AnyValue,
    );

    fn implementation_memory_class() -> ImplementationMemoryClass {
        ImplementationMemoryClass::CanonicalFinalize
    }

    fn declared_operation_contract() -> Option<&'static OperationContractDeclaration> {
        Some(&CONTRACT)
    }

    fn new_invocation(invocation: FunctionInvocation) -> MResult<Box<dyn MechFunction>> {
        let output = invocation.output_cell().clone();
        validate(&output, invocation.input_cells())?;
        Ok(Box::new(Self {
            input: invocation.input_cells()[0].clone(),
            output,
        }))
    }
}

impl CanonicalSum {
    #[cfg(any(
        feature = "u8",
        feature = "u16",
        feature = "u32",
        feature = "u64",
        feature = "u128",
        feature = "i8",
        feature = "i16",
        feature = "i32",
        feature = "i64",
        feature = "i128",
        feature = "f32",
        feature = "f64"
    ))]
    fn fold_dense<T: ManagedElement, A>(
        &self,
        frame: &KernelMemoryFrame<'_>,
        seed: A,
        mut add: impl FnMut(A, T) -> Option<A>,
    ) -> MResult<A> {
        frame.with_input_cell_value_view::<T, _>(&self.input, 0, |values| {
            let mut sum = seed;
            for row in 0..values.rows() {
                for column in 0..values.columns() {
                    let value = values.get(row, column).ok_or_else(|| {
                        function_shape_contract_violation(NAME, "dense input geometry is invalid")
                    })?;
                    sum = add(sum, value).ok_or_else(|| overflow(std::any::type_name::<T>()))?;
                }
            }
            Ok(sum)
        })
    }

    fn sum_dense(&self, frame: &KernelMemoryFrame<'_>) -> MResult<ValueDataDraft> {
        #[cfg(feature = "c64")]
        use mech_core::snapshot::Complex64Bits;
        #[cfg(feature = "f32")]
        use mech_core::snapshot::F32Bits;
        #[cfg(feature = "f64")]
        use mech_core::snapshot::F64Bits;
        #[cfg(feature = "r64")]
        use mech_core::snapshot::checked_rational_combine;

        #[cfg(any(
            feature = "u8",
            feature = "u16",
            feature = "u32",
            feature = "u64",
            feature = "u128",
            feature = "i8",
            feature = "i16",
            feature = "i32",
            feature = "i64",
            feature = "i128"
        ))]
        macro_rules! integer {
            ($type:ty, $variant:ident) => {
                self.fold_dense(frame, 0, <$type>::checked_add)
                    .map(ValueDataDraft::$variant)
            };
        }
        match self.output.closed_schema_body()? {
            #[cfg(feature = "u8")]
            SchemaBody::UnsignedInteger(IntegerWidth::W8) => integer!(u8, U8),
            #[cfg(feature = "u16")]
            SchemaBody::UnsignedInteger(IntegerWidth::W16) => integer!(u16, U16),
            #[cfg(feature = "u32")]
            SchemaBody::UnsignedInteger(IntegerWidth::W32) => integer!(u32, U32),
            #[cfg(feature = "u64")]
            SchemaBody::UnsignedInteger(IntegerWidth::W64) => integer!(u64, U64),
            #[cfg(feature = "u128")]
            SchemaBody::UnsignedInteger(IntegerWidth::W128) => integer!(u128, U128),
            #[cfg(feature = "i8")]
            SchemaBody::SignedInteger(IntegerWidth::W8) => integer!(i8, I8),
            #[cfg(feature = "i16")]
            SchemaBody::SignedInteger(IntegerWidth::W16) => integer!(i16, I16),
            #[cfg(feature = "i32")]
            SchemaBody::SignedInteger(IntegerWidth::W32) => integer!(i32, I32),
            #[cfg(feature = "i64")]
            SchemaBody::SignedInteger(IntegerWidth::W64) => integer!(i64, I64),
            #[cfg(feature = "i128")]
            SchemaBody::SignedInteger(IntegerWidth::W128) => integer!(i128, I128),
            #[cfg(feature = "f32")]
            SchemaBody::FloatingPoint(FloatWidth::W32) => {
                let value = self.fold_dense(frame, 0.0, |sum, value: f32| Some(sum + value))?;
                Ok(ValueDataDraft::F32(F32Bits::from_f32(value)))
            }
            #[cfg(feature = "f64")]
            SchemaBody::FloatingPoint(FloatWidth::W64) => {
                let value = self.fold_dense(frame, 0.0, |sum, value: f64| Some(sum + value))?;
                Ok(ValueDataDraft::F64(F64Bits::from_f64(value)))
            }
            #[cfg(feature = "c64")]
            SchemaBody::Complex(FloatWidth::W64) => {
                let total = self.fold_dense(frame, None, |sum, value: C64| {
                    Some(Some(sum.map_or(value.0, |previous| previous + value.0)))
                })?;
                let value = total.unwrap_or_default();
                Ok(ValueDataDraft::Complex64(Complex64Bits::new(
                    F64Bits::from_f64(value.re),
                    F64Bits::from_f64(value.im),
                )))
            }
            #[cfg(feature = "r64")]
            SchemaBody::Rational64 => {
                let (numerator, denominator) =
                    self.fold_dense(frame, (0, 1), |sum, value: R64| {
                        checked_rational_combine(
                            sum,
                            (*value.numer(), u64::try_from(*value.denom()).ok()?),
                            false,
                        )
                    })?;
                Ok(ValueDataDraft::Rational64 {
                    numerator,
                    denominator,
                })
            }
            _ => {
                let _ = frame;
                Err(function_shape_contract_violation(
                    NAME,
                    "unsupported dense numeric storage",
                ))
            }
        }
    }
}

fn overflow(operand_type: &'static str) -> MechError {
    MechError::new(
        StatsArithmeticOverflow {
            operation: NAME,
            operand_type,
        },
        None,
    )
    .with_compiler_loc()
}

impl MechFunctionImpl for CanonicalSum {
    fn planned_output_footprints(&self) -> MResult<Option<Box<[CurrentMemoryFootprint]>>> {
        Ok(Some(Box::new([self.output.current_memory_footprint()?])))
    }

    fn solve_managed(
        &self,
        frame: &mut KernelMemoryFrame<'_>,
        _: &mut dyn MechExecutionServices,
    ) -> MResult<ReactiveSolveStatus> {
        let total = if self.input.requires_canonical_output_builder()? {
            let input = frame.snapshot_input_cell(&self.input, 0)?;
            let matrix = input.matrix_view().ok_or_else(|| {
                function_shape_contract_violation(NAME, "expected a numeric matrix")
            })?;
            checked_numeric_sum(matrix.elements()).ok_or_else(|| overflow("matrix element"))?
        } else {
            self.sum_dense(frame)?
        };
        frame.with_admitted_canonical_output(
            &self.output,
            self.output.current_memory_footprint()?,
            |_frame, construction| {
                let next = construction.try_rebuild_data_draft(&self.output, total)?;
                Ok(((), next))
            },
        )?;
        Ok(ReactiveSolveStatus::Changed)
    }

    fn semantic_operation_name(&self) -> Option<&str> {
        Some(NAME)
    }

    fn semantic_operation_contract(&self) -> Option<&'static OperationContractDeclaration> {
        Some(&CONTRACT)
    }

    fn to_string(&self) -> String {
        NAME.to_owned()
    }
}

#[cfg(feature = "semantic-compiler")]
impl MechFunctionCompiler for CanonicalSum {
    fn compiler_owned_value_cells(&self) -> Vec<ValueCell> {
        vec![self.input.clone(), self.output.clone()]
    }

    fn compile(&self, context: &mut dyn BytecodeCompilerContext) -> MResult<Register> {
        let output = compile_value_cell_register(&self.output, context)?;
        let input = compile_value_cell_register(&self.input, context)?;
        let function = context.function_id(NAME)?;
        context.emit_unop(function, output, input);
        Ok(output)
    }
}

mech_core::declare_native_runtime_factory! {
    cfg: feature = "sum",
    registration: register_sum,
    installer: install_sum,
    name: "stats/sum",
    factory_type: CanonicalSum,
    contract: RuntimeFunctionContract::canonical_custom(
        NAME,
        RuntimeOutputAliasPolicy::DisallowInputAlias,
        validate,
    ),
    operations: [OperationId::from_name("stats/sum")],
    package: "mech-stats",
    crate_name: "mech_stats",
    installer_path: "mech_stats::__mech_native::install_sum",
    extra_cargo_features: ["sum"],
}

#[cfg(feature = "source")]
pub(super) struct StatsSum;

#[cfg(feature = "source")]
impl CanonicalFunctionSpecializer for StatsSum {
    fn specialize_invocation(
        &self,
        invocation: &SpecializationInvocation,
        context: &mut SpecializationContext<'_>,
    ) -> MResult<SpecializedFunction> {
        let [input] = invocation.inputs() else {
            return Err(MechError::new(
                IncorrectNumberOfArguments {
                    expected: 1,
                    found: invocation.len(),
                },
                None,
            )
            .with_compiler_loc());
        };
        context.bind_resolved_runtime(
            RuntimeBindingSelector::Operation(OperationId::from_name(NAME)),
            ExecutionTarget::DirectRuntime,
            Box::new([Box::new([])]),
            &[input],
        )
    }
}

#[cfg(all(test, feature = "source", feature = "matrixd", feature = "f64"))]
mod tests {
    use super::*;

    #[test]
    fn managed_sum_publishes_one_scalar_in_row_major_order() {
        let input = ValueCell::from_exact(nalgebra::DMatrix::from_row_slice(
            2,
            2,
            &[1.0e16f64, 1.0, -1.0e16, 1.0],
        ))
        .unwrap();
        let descriptor = ValueCell::from_exact(0.0f64)
            .unwrap()
            .resolved_descriptor()
            .unwrap();
        let output =
            ValueCell::allocate_for_descriptor(&descriptor, FunctionValueRepresentation::AnyValue)
                .unwrap();
        let specialized = crate::test_managed_factory::<CanonicalSum>(
            FunctionInvocation::unary(output, input),
            NAME,
        );
        specialized.instance().solve_result().unwrap();
        crate::assert_test_value(
            &specialized.output(),
            ValueCell::from_exact(1.0f64).unwrap(),
        );
    }
}
