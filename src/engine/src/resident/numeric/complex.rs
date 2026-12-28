//! Checked, scalar complex primitives. The compiler has already fixed the
//! representation of each operand, the operation and its remaining scale.
//! No unit names, syntax or specialization records reach these kernels.
use super::*;
use crate::numeric_storage::Component;
use mech_core::type_system::quantity::{Number, Repr};

fn representation(body: &SchemaBody) -> Option<Repr> {
    match body {
        SchemaBody::Tuple(fields)
            if matches!(
                fields.as_ref(),
                [SchemaBody::Rational64, SchemaBody::Rational64]
            ) =>
        {
            Some(Repr::Cr64)
        }
        other => Repr::from_builtin(mech_core::BuiltinScalarKind::from_schema_body(other)?),
    }
}

fn read(inputs: &dyn ResidentKernelInputs, i: usize) -> Result<Number, ResidentKernelError> {
    match input(inputs, i)? {
        ResidentValueRef::F64([x]) => {
            Number::from_f64(*x).map_err(|_| ResidentKernelError::Arithmetic)
        }
        ResidentValueRef::Snapshot([Some(value)]) => crate::numeric_storage::number(
            &value
                .canonical_data_draft()
                .map_err(|_| ResidentKernelError::InvalidInput)?,
        )
        .map_err(|_| ResidentKernelError::Arithmetic),
        _ => Err(ResidentKernelError::InvalidInput),
    }
}

#[derive(Clone, Copy)]
enum Primitive {
    Binary(&'static str),
    Convert,
    Equal(bool),
    Component(Component),
}

impl Primitive {
    fn bind(
        self,
        request: &ResidentKernelBindRequest<'_>,
        executor: mech_core::ResidentKernelExecutor,
    ) -> Result<BoundResidentKernel, ResidentKernelBindError> {
        let unsupported = ResidentKernelBindError::UnsupportedLayout;
        let arity = match self {
            Self::Binary(_) | Self::Equal(_) => 4,
            Self::Convert => 3,
            _ => 1,
        };
        validate_full_write(
            request,
            arity,
            ShapeRule::Declared,
            ChangeDetectionPolicy::KernelReported,
        )?;
        if request.inputs.len() != arity || (arity > 1 && !scale_ports(request, arity - 2)) {
            return Err(unsupported);
        }
        let repr = |port: &mech_core::ResidentPortLayout| {
            let r = representation(request.schemas.get(port.schema_id)?.body())?;
            match (r, port.kind) {
                (Repr::F64, ResidentValueKind::F64) => Some(r),
                (Repr::F64, _) => None,
                (Repr::Cr64, _) if !cfg!(feature = "r64") => None,
                (Repr::C32 | Repr::C64, _) if !cfg!(feature = "complex") => None,
                (_, ResidentValueKind::Snapshot) => Some(r),
                _ => None,
            }
        };
        let first = repr(&request.inputs[0]).ok_or(ResidentKernelBindError::UnsupportedLayout)?;
        let target = repr(&request.output);
        let valid = match self {
            Self::Equal(_) => {
                request.output.kind == ResidentValueKind::Bool
                    && matches!(
                        request
                            .schemas
                            .get(request.output.schema_id)
                            .map(|s| s.body()),
                        Some(SchemaBody::Bool)
                    )
                    && repr(&request.inputs[1])
                        .is_some_and(|b| first.is_complex() || b.is_complex())
            }
            Self::Binary(_) => repr(&request.inputs[1]).is_some_and(|b| {
                target.is_some_and(|out| {
                    out.is_complex() && first.lossless_to(out) && b.lossless_to(out)
                })
            }),
            Self::Convert => target.is_some_and(|out| out.is_complex() || first.is_complex()),
            Self::Component(Component::Conj) => target == Some(first),
            Self::Component(_) => target == Some(first.component()),
        };
        if !valid {
            return Err(unsupported);
        }
        Ok(bound(executor, Vec::<u64>::new())?
            .with_snapshot_schemas(request.schemas.clone())
            .with_snapshot_output(snapshot_output_metadata(request)))
    }

    fn execute(
        self,
        kernel: &BoundResidentKernel,
        inputs: &dyn ResidentKernelInputs,
        output: ResidentValueMut<'_>,
    ) -> Result<bool, ResidentKernelError> {
        // All inputs are bounded scalars. A binary64 primitive operates on
        // at most 2,150 denominator bits before the next rounding point.
        // Reserve scratch before constructing any exact intermediates.
        PreparedKernel::new(
            (),
            budget::resident_cost! {
                compute_work: 512, comparison_work: 2, output_elements: 2,
                output_bytes: 256, retained_nodes: 3, temporary_bytes: 32 * 1024,
                ..budget::KernelCostEstimate::default()
            },
        )
        .admit()?
        .into_plan();
        let x = read(inputs, 0)?;
        if let Self::Equal(equal) = self {
            let y = read(inputs, 1)?;
            let same = x
                .represented_equal(&y, scale_inputs(inputs, 2)?)
                .ok_or(ResidentKernelError::Arithmetic)?;
            return write_bool(output, same == equal);
        }
        let schema = kernel
            .snapshot_output()
            .ok_or(ResidentKernelError::InvalidOutput)?
            .schema;
        let repr = kernel
            .snapshot_schemas()
            .and_then(|s| s.get(schema))
            .and_then(|s| representation(s.body()))
            .ok_or(ResidentKernelError::InvalidOutput)?;
        let result = match self {
            Self::Binary(op) => {
                x.represented_binary(op, &read(inputs, 1)?, repr, scale_inputs(inputs, 2)?)
            }
            Self::Convert => x.represented_scale(repr, scale_inputs(inputs, 1)?),
            Self::Component(op) => op.apply(&x),
            Self::Equal(_) => unreachable!(),
        }
        .map_err(|_| ResidentKernelError::Arithmetic)?;
        let data =
            crate::numeric_storage::data(&result).ok_or(ResidentKernelError::InvalidOutput)?;
        match data {
            ValueDataDraft::F64(bits) => {
                let lane = f64_output(output)?;
                if lane.len() != 1 {
                    return Err(ResidentKernelError::InvalidShape);
                }
                Ok(replace_f64(lane, |_| bits.to_f64()))
            }
            other => write_snapshot_data_with_work_budget(kernel, output, other, Some(0)),
        }
    }
}

// The bound function, not a runtime opcode argument, selects each primitive.
macro_rules! binder {
    ($name:ident, $op:expr) => {
        pub(in crate::resident::numeric) fn $name(
            request: &ResidentKernelBindRequest<'_>,
        ) -> Result<BoundResidentKernel, ResidentKernelBindError> {
            $op.bind(request, |k, i, o| $op.execute(k, i, o))
        }
    };
}
binder!(add, Primitive::Binary("+"));
binder!(subtract, Primitive::Binary("-"));
binder!(product, Primitive::Binary("*"));
binder!(ratio, Primitive::Binary("/"));
binder!(convert, Primitive::Convert);
binder!(equal, Primitive::Equal(true));
binder!(not_equal, Primitive::Equal(false));
binder!(real, Primitive::Component(Component::Real));
binder!(imag, Primitive::Component(Component::Imag));
binder!(conj, Primitive::Component(Component::Conj));
binder!(abs2, Primitive::Component(Component::Abs2));
