//! Checked exact component operations. The compiler has already fixed the
//! representation of each operand, the operation and its remaining scale.
//! No unit names, syntax or specialization records reach these kernels.
use super::*;
use crate::numeric_storage::Component;
use mech_core::type_system::quantity::Repr;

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

#[derive(Clone, Copy)]
enum Primitive {
    Binary(&'static str),
    Convert,
    Equal(bool),
    Key,
    Power,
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
            Self::Convert | Self::Key | Self::Power => 3,
            _ => 1,
        };
        validate_full_write(
            request,
            arity,
            ShapeRule::Declared,
            ChangeDetectionPolicy::KernelReported,
        )?;
        if request.inputs.len() != arity
            || (arity > 1 && !matches!(self, Self::Power) && !scale_ports(request, arity - 2))
        {
            return Err(unsupported);
        }
        let repr = |port: &mech_core::ResidentPortLayout| {
            let r = representation(lanes::element(request, port)?)?;
            match (r, port.kind) {
                (Repr::F64, ResidentValueKind::F64) => Some(r),
                (Repr::F64, _) if !lanes::snapshot_matrix(request, port) => None,
                (_, ResidentValueKind::Snapshot) => Some(r),
                _ => None,
            }
        };
        let first = repr(&request.inputs[0]).ok_or(ResidentKernelBindError::UnsupportedLayout)?;
        let target = repr(&request.output);
        let valid = match self {
            Self::Power => {
                request.inputs[1..]
                    .iter()
                    .all(|port| !lanes::snapshot_matrix(request, port))
                    && repr(&request.inputs[1]).is_some_and(Repr::is_integer)
                    && repr(&request.inputs[2]) == Some(Repr::I32)
                    && (target == Some(first) || first.is_integer() && target == Some(Repr::R64))
            }
            Self::Key => {
                !lanes::snapshot_matrix(request, &request.inputs[0])
                    && !lanes::snapshot_matrix(request, &request.output)
                    && (target.is_some()
                        || (request.output.kind == ResidentValueKind::Snapshot
                            && lanes::element(request, &request.output)
                                == Some(&crate::numeric_storage::quantity_key_schema())))
            }
            Self::Equal(_) => {
                (request.output.kind == ResidentValueKind::Bool
                    || lanes::snapshot_matrix(request, &request.output))
                    && matches!(
                        lanes::element(request, &request.output),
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
        lanes::bind(request, self.operands(), executor)
    }

    fn operands(self) -> usize {
        match self {
            Self::Binary(_) | Self::Equal(_) => 2,
            _ => 1,
        }
    }

    fn execute(
        self,
        kernel: &BoundResidentKernel,
        inputs: &dyn ResidentKernelInputs,
        output: ResidentValueMut<'_>,
    ) -> Result<bool, ResidentKernelError> {
        // Scratch is reused for each lane. A binary64 primitive operates on
        // at most 2,150 denominator bits before the next rounding point.
        // Reserve scratch before constructing any exact intermediates.
        let key = matches!(self, Self::Key);
        let mut scratch = 32 * 1024usize;
        let mut work = 512usize;
        let mut exponent = None;
        if matches!(self, Self::Power) {
            let ValueDataDraft::I32(n) = lanes::scalar(inputs, 2)? else {
                return Err(ResidentKernelError::InvalidInput);
            };
            // Bound exact growth before allocating a numerator or denominator.
            // A represented real takes at most 1,075 bits. Account for eight
            // temporaries of that size after exponentiation. Matrix lanes
            // share scratch but are charged separately for compute work.
            let bits = (n.unsigned_abs() as usize)
                .checked_mul(1075)
                .ok_or(ResidentKernelError::InvalidInput)?;
            scratch = scratch.max(bits);
            work = work
                .checked_add(bits.div_ceil(64))
                .ok_or(ResidentKernelError::InvalidInput)?;
            exponent = Some(n);
        }
        PreparedKernel::new(
            (),
            budget::resident_cost! {
                compute_work: work, comparison_work: 2, output_elements: if key { 12 } else { 2 },
                output_bytes: if key { 1024 } else { 256 },
                retained_nodes: if key { 15 } else { 3 }, temporary_bytes: scratch,
                ..budget::KernelCostEstimate::default()
            },
        )
        .admit()?
        .into_plan();
        let scale = if let Some(n) = exponent {
            let actual = crate::numeric_storage::number(&lanes::scalar(inputs, 1)?)
                .map_err(|_| ResidentKernelError::InvalidInput)?;
            if actual.as_i64() != Some(i64::from(n)) {
                return Err(ResidentKernelError::InvalidInput);
            }
            (1, 1)
        } else if matches!(self, Self::Component(_)) {
            (1, 1)
        } else {
            scale_inputs(inputs, self.operands())?
        };
        let schema = kernel
            .snapshot_output()
            .ok_or(ResidentKernelError::InvalidOutput)?
            .schema;
        let repr = kernel
            .snapshot_schemas()
            .and_then(|s| s.get(schema))
            .and_then(|s| representation(comparison_element_body(s.body())));
        let compute = |left, right: Option<ValueDataDraft>| {
            let number = |data: &ValueDataDraft| {
                crate::numeric_storage::number(data).map_err(|_| ResidentKernelError::Arithmetic)
            };
            let x = number(&left)?;
            let y = || number(right.as_ref().ok_or(ResidentKernelError::InvalidInput)?);
            if let Self::Equal(equal) = self {
                let same = x
                    .represented_equal(&y()?, scale)
                    .ok_or(ResidentKernelError::Arithmetic)?;
                return Ok(ValueDataDraft::Bool(same == equal));
            }
            if key && repr.is_none() {
                return crate::numeric_storage::quantity_key(&x, scale)
                    .ok_or(ResidentKernelError::Arithmetic);
            }
            let repr = repr.ok_or(ResidentKernelError::InvalidOutput)?;
            let result = match self {
                Self::Power => {
                    x.represented_power(exponent.ok_or(ResidentKernelError::InvalidInput)?, repr)
                }
                Self::Binary(op) => x.represented_binary(op, &y()?, repr, scale),
                Self::Key => {
                    // For a map with one declared storage unit the only
                    // possible hit is an exactly representable query. A
                    // rounded neighbour is a miss, never a substitute.
                    let candidate = x
                        .represented_scale(repr, scale)
                        .map_err(|_| ResidentKernelError::InvalidInput)?;
                    if x.represented_equal(&candidate, scale) != Some(true) {
                        return Err(ResidentKernelError::InvalidInput);
                    }
                    Ok(candidate)
                }
                Self::Convert => x.represented_scale(repr, scale),
                Self::Component(op) => op.apply(&x),
                Self::Equal(_) => unreachable!(),
            }
            .map_err(|_| ResidentKernelError::Arithmetic)?;
            crate::numeric_storage::data(&result).ok_or(ResidentKernelError::InvalidOutput)
        };
        if !kernel.parameters().is_empty() {
            return lanes::matrix(kernel, inputs, output, work, 2, compute);
        }
        let left = lanes::scalar(inputs, 0)?;
        let right = (self.operands() == 2)
            .then(|| lanes::scalar(inputs, 1))
            .transpose()?;
        match compute(left, right)? {
            ValueDataDraft::Bool(value) => write_bool(output, value),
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
binder!(key, Primitive::Key);
binder!(power, Primitive::Power);
binder!(equal, Primitive::Equal(true));
binder!(not_equal, Primitive::Equal(false));
binder!(real, Primitive::Component(Component::Real));
binder!(imag, Primitive::Component(Component::Imag));
binder!(conj, Primitive::Component(Component::Conj));
binder!(abs2, Primitive::Component(Component::Abs2));
