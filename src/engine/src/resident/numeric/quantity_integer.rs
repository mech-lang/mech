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
            request
                .schemas
                .get(request.output.schema_id)
                .map(|s| s.body()),
            Some(
                SchemaBody::SignedInteger(_)
                    | SchemaBody::UnsignedInteger(_)
                    | SchemaBody::IntegerInterval(_)
            )
        )
        || request.inputs[0].kind != ResidentValueKind::Snapshot
        || !matches!(
            request
                .schemas
                .get(request.inputs[0].schema_id)
                .map(|s| s.body()),
            Some(
                SchemaBody::SignedInteger(_)
                    | SchemaBody::UnsignedInteger(_)
                    | SchemaBody::IntegerInterval(_)
                    | SchemaBody::Rational64
            )
        )
        || request.inputs[1..3].iter().any(|p| {
            p.schema_id != request.output.schema_id || p.kind != ResidentValueKind::Snapshot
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
    Ok(bound(integer, Vec::<u64>::new())?
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(snapshot_output_metadata(request)))
}

fn integer(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let x = scalar_input(inputs, 0)?;
    let lo = scalar_input(inputs, 1)?;
    let hi = scalar_input(inputs, 2)?;
    let (n, d) = scale_inputs(inputs, 3)?;
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    preflight_snapshot_arithmetic(
        kernel,
        schemas,
        &[
            x,
            lo,
            hi,
            scalar_input(inputs, 3)?,
            scalar_input(inputs, 4)?,
        ],
        &output,
        5,
        1,
        1,
    )?;
    let (negative, mut magnitude, denominator) = ratio_parts(x.data())?;
    // Cancel first. A remaining denominator means a fraction, even if the
    // truncated integer would pass the endpoint check.
    let mut factor = u128::from(n);
    for mut divisor in [denominator, u128::from(d)] {
        if divisor == 0 {
            return Err(ResidentKernelError::Arithmetic);
        }
        for value in [&mut magnitude, &mut factor] {
            let g = rational_gcd(*value, divisor);
            *value /= g;
            divisor /= g;
        }
        if divisor != 1 {
            return Err(ResidentKernelError::Arithmetic);
        }
    }
    let m = magnitude
        .checked_mul(factor)
        .ok_or(ResidentKernelError::Arithmetic)?;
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
        ($($tag:ident:$source:ident),+ $(,)?) => {
            match (lo.data(),hi.data()) {
                $((ValueData::$tag(a),ValueData::$tag(b))=>{
                    let value=$source()?;
                    if value < (*a).into() || value > (*b).into() {return Err(ResidentKernelError::Arithmetic)}
                    ValueDataDraft::$tag(value as _)
                }),+
                _=>return Err(ResidentKernelError::InvalidInput),
            }
        }
    }
    let data = checked!(U8:unsigned,U16:unsigned,U32:unsigned,U64:unsigned,U128:unsigned,
        I8:signed,I16:signed,I32:signed,I64:signed,I128:signed);
    write_snapshot_data_with_work_budget(kernel, output, data, Some(0))
}
