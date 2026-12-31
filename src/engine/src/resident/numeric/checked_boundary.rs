//! Compiler-emitted, portable numeric checks. These are ordinary pure
//! resident factories. A failing candidate never reaches the caller's slot.
use super::*;
#[path = "checked_lanes.rs"]
mod lanes;
use crate::resident::budget::{self, PreparedKernel, ResidentBudgetMeter};
use mech_core::type_system::conversion::ratio;
use mech_core::{Value, snapshot::UnsignedMatrixBuffer};

fn bind(
    request: &ResidentKernelBindRequest<'_>,
    arity: usize,
    executor: mech_core::ResidentKernelExecutor,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate_full_write(
        request,
        arity,
        ShapeRule::SameAsInput { input: 0 },
        ChangeDetectionPolicy::KernelReported,
    )?;
    let first = &request.inputs[0];
    if first.schema_id != request.output.schema_id
        || first.kind != request.output.kind
        || first.shape != request.output.shape
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let kernel = bound(executor, Vec::<u64>::new())?;
    Ok(if first.kind == ResidentValueKind::Snapshot {
        kernel
            .with_snapshot_schemas(request.schemas.clone())
            .with_snapshot_output(snapshot_output_metadata(request))
    } else {
        kernel
    })
}

/// Implicit stores must prove integrality before the general conversion
/// primitive can discard a fractional component. Preserve the source bits.
pub(super) fn bind_whole(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let schema = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    if !matches!(
        crate::numeric_store::leaf(schema.body()),
        SchemaBody::Rational64 | SchemaBody::FloatingPoint(_) | SchemaBody::Complex(_)
    ) || !matches!(
        request.output.kind,
        ResidentValueKind::Snapshot | ResidentValueKind::F64
    ) {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let kernel = bind(request, 1, whole)?;
    Ok(crate::resident::native_semantics::certify(
        request,
        kernel,
        crate::resident::native_semantics::NativeScalarOp::F64RequireWhole,
    ))
}

fn whole(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    check_lanes(
        kernel,
        inputs,
        output,
        |x| x.fract() == 0.0,
        |v| match v {
            ValueData::F32(n) => n.to_f32().fract() == 0.0,
            ValueData::F64(n) => n.to_f64().fract() == 0.0,
            ValueData::Complex32(n) => {
                n.imaginary().to_f32() == 0.0 && n.real().to_f32().fract() == 0.0
            }
            ValueData::Complex64(n) => {
                n.imaginary().to_f64() == 0.0 && n.real().to_f64().fract() == 0.0
            }
            ValueData::Rational64(n) => n.denominator() == 1,
            _ => false,
        },
    )
}

pub(super) fn bind_finite(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    let schema = request
        .schemas
        .get(request.output.schema_id)
        .ok_or(ResidentKernelBindError::UnsupportedLayout)?;
    if !matches!(
        comparison_element_body(schema.body()),
        SchemaBody::FloatingPoint(_) | SchemaBody::Complex(_)
    ) || !matches!(
        request.output.kind,
        ResidentValueKind::F64 | ResidentValueKind::Snapshot
    ) {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let kernel = bind(request, 1, finite)?;
    // Only the dense scalar layout can seal this native instruction.
    Ok(crate::resident::native_semantics::certify(
        request,
        kernel,
        crate::resident::native_semantics::NativeScalarOp::F64RequireFinite,
    ))
}

fn finite(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    check_lanes(
        kernel,
        inputs,
        output,
        f64::is_finite,
        ValueData::has_finite_components,
    )
}

fn check_lanes(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
    dense: impl Fn(f64) -> bool,
    scalar: impl Fn(&ValueData) -> bool,
) -> Result<bool, ResidentKernelError> {
    fn check_value(
        v: &ValueData,
        scalar: &impl Fn(&ValueData) -> bool,
        meter: &mut ResidentBudgetMeter,
    ) -> Result<bool, ResidentKernelError> {
        match v {
            ValueData::Option(None) => Ok(true),
            ValueData::Option(Some(inner)) => {
                meter.charge_compute_work(1)?;
                check_value(inner, scalar, meter)
            }
            ValueData::Set(set) => {
                meter.charge_compute_work(budget::checked_u64(set.elements().len())?)?;
                for key in set.elements() {
                    if !check_value(key.data(), scalar, meter)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            ValueData::Matrix(matrix) => {
                let cells = matrix.elements();
                meter.charge_compute_work(budget::checked_u64(cells.len())?)?;
                for i in 0..cells.len() {
                    let cell = cells.value_at(i).ok_or(ResidentKernelError::InvalidInput)?;
                    if !check_value(&cell, scalar, meter)? {
                        return Ok(false);
                    }
                }
                Ok(true)
            }
            x => Ok(scalar(x)),
        }
    }
    let mut meter = ResidentBudgetMeter::default();
    let valid = match input(inputs, 0)? {
        ResidentValueRef::F64(xs) => {
            meter.charge_compute_work(budget::checked_u64(xs.len())?)?;
            xs.iter().copied().all(dense)
        }
        ResidentValueRef::Snapshot([Some(v)]) => {
            if !matches!(v.data(), ValueData::Matrix(_)) {
                meter.charge_compute_work(1)?;
            }
            check_value(v.data(), &scalar, &mut meter)?
        }
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    if !valid {
        return Err(ResidentKernelError::Arithmetic);
    }
    hold_state(kernel, inputs, output)
}

pub(super) fn bind_scale(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    if request.output.kind != ResidentValueKind::Snapshot
        || !matches!(request.schemas.get(request.output.schema_id).map(|s|s.body()),
            Some(SchemaBody::Matrix {element,..}) if **element == SchemaBody::UnsignedInteger(IntegerWidth::W16))
        || !scale_ports(request, 1)
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    bind(request, 3, rescale)
}

fn rescale(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let (n, d) = scale_inputs(inputs, 1)?;
    let source = scalar_input(inputs, 0)?;
    let ValueData::Matrix(row) = source.data() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    let ResidentValueMut::Snapshot([target]) = output else {
        return Err(ResidentKernelError::InvalidOutput);
    };
    let schemas = kernel
        .shared_snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let metadata = kernel
        .snapshot_output()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let cells = row.elements();
    let count = cells.len();
    let mut meter = ResidentBudgetMeter::default();
    let src = budget::measure_canonical_value_footprint(&mut meter, source, schemas)?;
    let prior = target
        .as_ref()
        .map(|v| budget::published_canonical_footprint(&mut meter, v, schemas))
        .transpose()?
        .unwrap_or_else(ValueFootprint::zero);
    let live = budget::checked_cost_sum(&[src.retained_bytes, prior.retained_bytes])?;
    let measured = meter.estimate();
    PreparedKernel::new((),budget::resident_cost!{
        compute_work: budget::checked_cost_sum(&[measured.compute_work(),live,src.retained_bytes])?,
        comparison_work: budget::checked_cost_sum(&[measured.comparison_work(),live])?,
        output_elements: count, output_bytes: src.retained_bytes,
        temporary_bytes: live, retained_nodes: budget::checked_cost_sum(&[src.node_count,src.node_count,prior.node_count])?,
        ..budget::KernelCostEstimate::default()
    }).admit()?.into_plan();
    let mut magnitudes = Vec::new();
    magnitudes
        .try_reserve_exact(count)
        .map_err(|_| ResidentKernelError::InvalidShape)?;
    for i in 0..count {
        let Some(ValueData::U16(x)) = cells.value_at(i) else {
            return Err(ResidentKernelError::InvalidInput);
        };
        // A u16 times a u64 fits in 80 bits. Never round or truncate.
        let scaled = u128::from(x) * u128::from(n);
        let divisor = u128::from(d);
        if scaled % divisor != 0 {
            return Err(ResidentKernelError::Arithmetic);
        }
        magnitudes
            .push(u16::try_from(scaled / divisor).map_err(|_| ResidentKernelError::Arithmetic)?);
    }
    let next = Value::from_unsigned_matrix_buffer(
        metadata.schema,
        source.shape().clone(),
        UnsignedMatrixBuffer::U16(magnitudes),
        Arc::clone(schemas),
    )
    .map_err(|_| ResidentKernelError::InvalidOutput)?;
    let changed = target
        .as_ref()
        .map(|v| v.snapshot_eq(schemas, &next, schemas))
        .transpose()
        .map_err(|_| ResidentKernelError::InvalidOutput)?
        != Some(true);
    *target = Some(next);
    Ok(changed)
}

/// A dependent axis belongs to the current operand, not its allocation
/// capacity. Dense layouts are fixed at activation. A snapshot carries
/// its own shape, including the other extent if either dimension is zero.
pub(super) fn bind_matrix_extent(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    validate_full_write(
        request,
        2,
        ShapeRule::Declared,
        ChangeDetectionPolicy::KernelReported,
    )?;
    let [matrix, axis] = request.inputs else {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    };
    let scalar = |port: &mech_core::ResidentPortLayout| {
        port.kind == ResidentValueKind::Snapshot
            && port.shape == ResidentShape::SCALAR
            && matches!(
                request.schemas.get(port.schema_id).map(|s| s.body()),
                Some(SchemaBody::UnsignedInteger(IntegerWidth::W64))
            )
    };
    let Some(SchemaBody::Matrix {
        element,
        dimensions,
    }) = request.schemas.get(matrix.schema_id).map(|s| s.body())
    else {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    };
    if dimensions.len() != 2 || !scalar(axis) || !scalar(&request.output) {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let fixed = if matrix.kind == ResidentValueKind::Snapshot {
        if matrix.shape != ResidentShape::SCALAR {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        Vec::new()
    } else {
        if !dense_kind_matches_schema_body(matrix.kind, element) {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        let (h, w) = declared_matrix_dimensions(request, matrix)?;
        if (h, w) != (matrix.shape.rows as usize, matrix.shape.columns as usize) {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        vec![h as u64, w as u64]
    };
    Ok(bound(matrix_extent, fixed)?
        .with_snapshot_schemas(request.schemas.clone())
        .with_snapshot_output(snapshot_output_metadata(request)))
}

fn matrix_extent(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let ordinal = scalar_input(inputs, 1)?;
    let ValueData::U64(axis @ (1 | 2)) = ordinal.data() else {
        return Err(ResidentKernelError::InvalidInput);
    };
    // Only the ordinal and shape are read. No matrix data is materialized.
    preflight_snapshot_arithmetic(kernel, schemas, &[ordinal], &output, 1, 1, 2)?;
    let axes = match kernel.parameters() {
        [h, w] => [*h, *w],
        [] => {
            let matrix = scalar_input(inputs, 0)?;
            let schema = schemas
                .get(matrix.schema())
                .ok_or(ResidentKernelError::InvalidInput)?;
            let (h, w) = snapshot_matrix_dimensions(matrix, schema.body())?;
            [h as u64, w as u64]
        }
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    write_snapshot_data_with_work_budget(
        kernel,
        output,
        ValueDataDraft::U64(axes[*axis as usize - 1]),
        Some(0),
    )
}

fn scale_ports(request: &ResidentKernelBindRequest<'_>, start: usize) -> bool {
    request.inputs.len() == start + 2
        && request.inputs[start..].iter().all(|p| {
            p.kind == ResidentValueKind::Snapshot
                && matches!(
                    request.schemas.get(p.schema_id).map(|s| s.body()),
                    Some(SchemaBody::UnsignedInteger(IntegerWidth::W64))
                )
        })
}

pub(super) fn bind_float_scale(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    if !scale_ports(request, 1)
        || !matches!(
            request.output.kind,
            ResidentValueKind::F64 | ResidentValueKind::Snapshot
        )
        || !matches!(
            request
                .schemas
                .get(request.output.schema_id)
                .map(|s| comparison_element_body(s.body())),
            Some(SchemaBody::FloatingPoint(mech_core::FloatWidth::W64))
        )
    {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    if request.inputs[0].kind == ResidentValueKind::Snapshot
        || request.output.kind == ResidentValueKind::Snapshot
    {
        // Iteration and comprehension results own snapshots even at a
        // statically fixed width. The receiver may have a dense arena.
        // Require identical semantic ports, not identical physical storage.
        validate_full_write(
            request,
            3,
            ShapeRule::SameAsInput { input: 0 },
            ChangeDetectionPolicy::KernelReported,
        )?;
        if request.inputs[0].schema_id != request.output.schema_id {
            return Err(ResidentKernelBindError::UnsupportedLayout);
        }
        return lanes::bind(request, 1, rescale_float);
    }
    let kernel = bind(request, 3, rescale_float)?
        .with_work_accounting(ResidentKernelWorkAccounting::RuntimeMetered);
    Ok(crate::resident::native_semantics::certify(
        request,
        kernel,
        crate::resident::native_semantics::NativeScalarOp::F64Rescale,
    ))
}

fn scalar_input(
    inputs: &dyn ResidentKernelInputs,
    index: usize,
) -> Result<&Value, ResidentKernelError> {
    match input(inputs, index)? {
        ResidentValueRef::Snapshot([Some(v)]) => Ok(v),
        _ => Err(ResidentKernelError::InvalidInput),
    }
}

fn scale_inputs(
    inputs: &dyn ResidentKernelInputs,
    start: usize,
) -> Result<(u64, u64), ResidentKernelError> {
    let (ValueData::U64(n), ValueData::U64(d)) = (
        scalar_input(inputs, start)?.data(),
        scalar_input(inputs, start + 1)?.data(),
    ) else {
        return Err(ResidentKernelError::InvalidInput);
    };
    if *n == 0 || *d == 0 {
        return Err(ResidentKernelError::Arithmetic);
    }
    Ok((*n, *d))
}

fn rescale_float(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: ResidentValueMut<'_>,
) -> Result<bool, ResidentKernelError> {
    let (n, d) = scale_inputs(inputs, 1)?;
    if !kernel.parameters().is_empty() {
        return lanes::matrix(kernel, inputs, output, 1, 0, |x, _| {
            let ValueDataDraft::F64(x) = x else {
                return Err(ResidentKernelError::InvalidInput);
            };
            Ok(ValueDataDraft::F64(F64Bits::from_f64(scale_f64(
                x.to_f64(),
                n,
                d,
            )?)))
        });
    }
    if matches!(output, ResidentValueMut::Snapshot(_)) {
        preflight_scaled::<3>(kernel, inputs, &output, 1)?;
        let ValueDataDraft::F64(x) = lanes::scalar(inputs, 0)? else {
            return Err(ResidentKernelError::InvalidInput);
        };
        let scaled = scale_f64(x.to_f64(), n, d)?;
        return write_snapshot_data_with_work_budget(
            kernel,
            output,
            ValueDataDraft::F64(F64Bits::from_f64(scaled)),
            Some(0),
        );
    }
    let single;
    let xs = match input(inputs, 0)? {
        ResidentValueRef::F64(xs) => xs,
        ResidentValueRef::Snapshot([Some(v)]) => {
            let ValueData::F64(x) = v.data() else {
                return Err(ResidentKernelError::InvalidInput);
            };
            single = [x.to_f64()];
            &single[..]
        }
        _ => return Err(ResidentKernelError::InvalidInput),
    };
    let output = f64_output(output)?;
    if output.len() != xs.len() {
        return Err(ResidentKernelError::InvalidShape);
    }
    PreparedKernel::new(
        (),
        budget::resident_cost! {
            compute_work: budget::checked_u64(xs.len())?, ..budget::KernelCostEstimate::default()
        },
    )
    .admit()?
    .into_plan();
    // This is candidate storage. A failed lane aborts the operation and
    // cannot expose a partially scaled matrix to the next graph node.
    let mut changed = false;
    for (&x, dst) in xs.iter().zip(output) {
        let scaled = scale_f64(x, n, d)?;
        changed |= dst.to_bits() != scaled.to_bits();
        *dst = scaled;
    }
    Ok(changed)
}

// Round (significand * n / d) * 2^exp exactly once. The product has at
// most 117 bits. Aligning either side for a 53-bit quotient also needs
// at most 117 bits. Subnormals stop at the fixed 2^-1074 spacing.
fn scale_f64(x: f64, n: u64, d: u64) -> Result<f64, ResidentKernelError> {
    if !x.is_finite() || n == 0 || d == 0 {
        return Err(ResidentKernelError::Arithmetic);
    }
    if x == 0.0 || n == d {
        return Ok(x);
    }
    let bits = x.to_bits();
    let sign = bits & (1 << 63);
    let exponent = ((bits >> 52) & 2047) as i32;
    let mantissa = (bits & ((1 << 52) - 1)) | (u64::from(exponent != 0) << 52);
    let exp = exponent.max(1) - 1075;
    let mut a = u128::from(mantissa) * u128::from(n);
    let mut b = u128::from(d);
    let mut top = a.ilog2() as i32 - b.ilog2() as i32;
    if (a << (-top).max(0)) < (b << top.max(0)) {
        top -= 1;
    }
    let shift = (52 - top).min(exp + 1074);
    a <<= shift.max(0);
    b <<= (-shift).max(0);
    let q = a / b;
    let twice = (a % b) * 2;
    let rounded = q + u128::from(twice > b || (twice == b && q % 2 == 1));
    let field = exp - shift + 1074;
    if field >= 2046 {
        return Err(ResidentKernelError::Arithmetic);
    }
    // Addition includes the implicit leading bit and any carry from rounding.
    let value = f64::from_bits(sign | (((field as u64) << 52) + rounded as u64));
    value
        .is_finite()
        .then_some(value)
        .ok_or(ResidentKernelError::Arithmetic)
}

#[path = "quantity_integer.rs"]
mod integer;
pub(super) use integer::bind_integer;

#[path = "quantity_compare.rs"]
mod compare;
pub(super) use compare::bind_compare;

#[cfg(feature = "quantity-arithmetic")]
#[path = "complex.rs"]
pub(super) mod complex;

pub(super) fn bind_quantity_ratio(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_scaled::<false>(request)
}

pub(super) fn bind_quantity_product(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    bind_scaled::<true>(request)
}

fn bind_scaled<const PRODUCT: bool>(
    request: &ResidentKernelBindRequest<'_>,
) -> Result<BoundResidentKernel, ResidentKernelBindError> {
    use mech_core::FloatWidth;
    if !scale_ports(request, 2) || !compare::numeric_inputs(request, 2) {
        return Err(ResidentKernelBindError::UnsupportedLayout);
    }
    let schema = |port: &mech_core::ResidentPortLayout| lanes::element(request, port);
    let executor: mech_core::ResidentKernelExecutor =
        match (request.output.kind, schema(&request.output)) {
            (ResidentValueKind::Snapshot, Some(SchemaBody::Rational64)) => {
                quantity_ratio::<PRODUCT>
            }
            (ResidentValueKind::Snapshot, Some(SchemaBody::FloatingPoint(FloatWidth::W32))) => {
                compare::quantity_float::<PRODUCT, true>
            }
            (_, Some(SchemaBody::FloatingPoint(FloatWidth::W64)))
                if request.output.kind == ResidentValueKind::F64
                    || lanes::snapshot_matrix(request, &request.output) =>
            {
                compare::quantity_float::<PRODUCT, false>
            }
            _ => return Err(ResidentKernelBindError::UnsupportedLayout),
        };
    validate_full_write(
        request,
        4,
        ShapeRule::Declared,
        ChangeDetectionPolicy::KernelReported,
    )?;
    // All three executors admit the selected precision's work before
    // arithmetic. A comprehension needs only its own dispatch charge.
    lanes::bind(request, 2, executor)
}

fn ratio_parts(data: &ValueDataDraft) -> Result<(bool, u128, u64), ResidentKernelError> {
    let signed = |n: i128| (n < 0, n.unsigned_abs(), 1);
    Ok(match data {
        ValueDataDraft::U8(x) => (false, (*x).into(), 1),
        ValueDataDraft::U16(x) => (false, (*x).into(), 1),
        ValueDataDraft::U32(x) => (false, (*x).into(), 1),
        ValueDataDraft::U64(x) => (false, (*x).into(), 1),
        ValueDataDraft::U128(x) => (false, *x, 1),
        ValueDataDraft::I8(x) => signed((*x).into()),
        ValueDataDraft::I16(x) => signed((*x).into()),
        ValueDataDraft::I32(x) => signed((*x).into()),
        ValueDataDraft::I64(x) => signed((*x).into()),
        ValueDataDraft::I128(x) => signed(*x),
        ValueDataDraft::Rational64 {
            numerator,
            denominator,
        } => (
            *numerator < 0,
            numerator.unsigned_abs().into(),
            *denominator,
        ),
        _ => return Err(ResidentKernelError::InvalidInput),
    })
}

// Every scaled operation ends in two snapshot scale operands. Dense
// f64 ports count toward input work but do not add a snapshot footprint.
fn preflight_scaled<const N: usize>(
    kernel: &BoundResidentKernel,
    inputs: &dyn ResidentKernelInputs,
    output: &ResidentValueMut<'_>,
    work: usize,
) -> Result<(), ResidentKernelError> {
    let schemas = kernel
        .snapshot_schemas()
        .ok_or(ResidentKernelError::InvalidOutput)?;
    let mut snapshots = [scalar_input(inputs, N - 1)?; N];
    let mut count = 0;
    for i in 0..N {
        match input(inputs, i)? {
            ResidentValueRef::F64([_]) => {}
            ResidentValueRef::Snapshot([Some(value)]) => {
                snapshots[count] = value;
                count += 1;
            }
            _ => return Err(ResidentKernelError::InvalidInput),
        }
    }
    preflight_snapshot_arithmetic(kernel, schemas, &snapshots[..count], output, N, 1, work)
}

// Cancel across both magnitudes and the residual unit scale before
// checking either reduced component. Neither input has to fit r64.
fn quantity_ratio<'a, const PRODUCT: bool>(
    kernel: &BoundResidentKernel,
    inputs: &'a dyn ResidentKernelInputs,
    output: ResidentValueMut<'a>,
) -> Result<bool, ResidentKernelError> {
    let (n, d) = scale_inputs(inputs, 2)?;
    let calculate = |left, right| {
        let (a, b) = compare::Magnitude::pair(left, right)?;
        let (top, bottom, exponent) = if PRODUCT {
            (b.numerator, u128::from(b.denominator), b.exponent)
        } else {
            (u128::from(b.denominator), b.numerator, -b.exponent)
        };
        let (numerator, denominator) = ratio::rational64(
            a.negative != b.negative,
            [a.numerator, top, u128::from(n)],
            [u128::from(a.denominator), bottom, u128::from(d)],
            a.exponent + exponent,
        )
        .ok_or(ResidentKernelError::Arithmetic)?;
        Ok(ValueDataDraft::Rational64 {
            numerator,
            denominator,
        })
    };
    if !kernel.parameters().is_empty() {
        return lanes::matrix(kernel, inputs, output, 1, 0, calculate);
    }
    preflight_scaled::<4>(kernel, inputs, &output, 1)?;
    let data = calculate(lanes::scalar(inputs, 0)?, Some(lanes::scalar(inputs, 1)?))?;
    write_snapshot_data_with_work_budget(kernel, output, data, Some(0))
}

#[cfg(all(test, feature = "compiler", not(feature = "no_std")))]
#[test]
fn resident_scale_agrees_with_exact_conversion_at_float_boundaries() {
    use mech_core::type_system::quantity::{Destination, Number, NumericKind, Repr, Unit};
    let unit = Unit::base("length");
    let dest = NumericKind::new(Repr::F64, unit.clone()).unwrap();
    let mut samples = vec![
        0,
        1,
        3,
        f64::MIN_POSITIVE.to_bits(),
        f64::MAX.to_bits(),
        1.3f64.to_bits(),
        7f64.to_bits(),
        0x7f84_7ae1_47ae_147a,
        0x7f84_7ae1_47ae_147b,
    ];
    samples.extend(
        (0u64..2047)
            .step_by(79)
            .map(|e| (e << 52) | 0x0008_0000_0000_0001),
    );
    for (n, d) in [(1, 2), (100, 1), (381, 1250), (u64::MAX, 1), (1, u64::MAX)] {
        let src = NumericKind::new(Repr::F64, unit.scaled(&format!("{n}/{d}")).unwrap()).unwrap();
        for &bits in &samples {
            for sign in [0, 1u64 << 63] {
                let x = f64::from_bits(bits | sign);
                let expected = Number::from_float_lane(src.clone(), x)
                    .unwrap()
                    .convert(&dest, Destination::Assignment)
                    .ok()
                    .and_then(|n| n.as_f64())
                    .map(f64::to_bits);
                assert_eq!(
                    scale_f64(x, n, d).ok().map(f64::to_bits),
                    expected,
                    "{x} * {n}/{d}"
                );
            }
        }
    }
    for x in [f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        assert!(scale_f64(x, 1, 1).is_err());
    }
}
