//! Validate integer scale changes and intervals before replacing storage.
//! The two endpoints have the destination schema. No r64 intermediate is
//! necessary, including at the limits of the unsigned integer domain.
use super::*;

pub(in crate::resident::numeric) fn bind_integer(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    if !scale_ports(request, 3)
        || request.output.kind != ResidentValueKind::Snapshot
        || !matches!(
            lanes::element(request, &request.output),
            Some(
                SchemaBody::SignedInteger(_)
                    | SchemaBody::UnsignedInteger(_)
                    | SchemaBody::IntegerInterval(_)
            )
        )
        || !compare::numeric_inputs(request, 1)
        || request.inputs[1..3].iter().any(|p| {
            request.schemas.get(p.schema_id).map(|s| s.body())
                != lanes::element(request, &request.output)
                || p.kind != ResidentValueKind::Snapshot
        })
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    validate_full_write(
        request,
        5,
        ShapeRule::Declared,
        ChangeDetectionPolicy::KernelReported,
    )?;
    lanes::bind(request, 1, integer)
}

fn integer(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let lo = scalar_input(inputs, 1)?;
    let hi = scalar_input(inputs, 2)?;
    let (n, d) = scale_inputs(inputs, 3)?;
    let convert = |x, _| {
        let x = compare::Magnitude::read(x)?;
        let negative = x.negative;
        let (m, denominator) = ratio::reduce(
            [x.numerator, u128::from(n)],
            [u128::from(x.denominator), u128::from(d)],
            x.exponent,
        )
        .ok_or(ResidentKernelError::Arithmetic)?;
        if denominator != 1 {
            return Err(ResidentKernelError::Arithmetic);
        }
        let signed = || {
            if negative && m == 1 << 127 {
                Ok(i128::MIN)
            } else {
                let x = i128::try_from(m).map_err(|_| ResidentKernelError::Arithmetic)?;
                Ok(if negative { -x } else { x })
            }
        };
        let unsigned = || {
            if negative && m != 0 {
                Err(ResidentKernelError::Arithmetic)
            } else {
                Ok(m)
            }
        };
        macro_rules! checked {
            ($($tag:ident: $source:ident),+ $(,)?) => {
                match (lo.data(), hi.data()) {
                    $((ValueData::$tag(a), ValueData::$tag(b)) => {
                        let value = $source()?;
                        if value < (*a).into() || value > (*b).into() {
                            return Err(ResidentKernelError::Arithmetic);
                        }
                        ValueDataDraft::$tag(value as _)
                    }),+
                    _ => return Err(ResidentKernelError::InvalidInput),
                }
            }
        }
        let data = checked!(
            U8: unsigned, U16: unsigned, U32: unsigned, U64: unsigned, U128: unsigned,
            I8: signed, I16: signed, I32: signed, I64: signed, I128: signed,
        );
        Ok(data)
    };
    if !kernel.parameters().is_empty() {
        return lanes::matrix(kernel, inputs, output, 1, 0, convert);
    }
    preflight_scaled::<5>(kernel, inputs, &output, 1)?;
    let data = convert(lanes::scalar(inputs, 0)?, None)?;
    write_snapshot_data_with_work_budget(kernel, output, data, Some(0))
}
