//! Physical plan for a single unsigned generator, one scalar predicate and
//! an optional checked product. Selection runs after binding, including on
//! decoded plans. Neither source spelling nor an operation ID is a proof.
use super::*;
use crate::resident::{
    filter_reservation::{self, FilterStats},
    native_semantics::{self, NativeScalarOp as Op},
};
use crate::{
    CollectionPattern, ComprehensionDeclaration, ComprehensionKind, ComprehensionStep as Step,
    ComprehensionValue as V,
};
use mech_core::{
    IntegerWidth as Width, Schema, ValueData,
    snapshot::{SequenceView, UnsignedMatrixBuffer as Buffer},
};

#[derive(Clone, Copy, Debug)]
enum Predicate {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl Predicate {
    fn select(op: Op) -> Option<Self> {
        use Op::*;
        Some(match op {
            #[cfg(feature = "convert")]
            U8Eq | U16Eq | U32Eq => Self::Eq,
            #[cfg(feature = "convert")]
            U8Ne | U16Ne | U32Ne => Self::Ne,
            #[cfg(feature = "convert")]
            U8Lt | U16Lt | U32Lt => Self::Lt,
            #[cfg(feature = "convert")]
            U8Le | U16Le | U32Le => Self::Le,
            #[cfg(feature = "convert")]
            U8Gt | U16Gt | U32Gt => Self::Gt,
            #[cfg(feature = "convert")]
            U8Ge | U16Ge | U32Ge => Self::Ge,
            U64Eq => Self::Eq,
            U64Ne => Self::Ne,
            U64Lt => Self::Lt,
            U64Le => Self::Le,
            U64Gt => Self::Gt,
            U64Ge => Self::Ge,
            _ => return None,
        })
    }

    fn test(self, x: u64, y: u64) -> bool {
        match self {
            Self::Eq => x == y,
            Self::Ne => x != y,
            Self::Lt => x < y,
            Self::Le => x <= y,
            Self::Gt => x > y,
            Self::Ge => x >= y,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct PackedFilter {
    pub(super) source: ResidentReadLocation,
    pub(super) width: Width,
    predicate: Predicate,
    limit: u64,
    reversed: bool,
    factor: Option<u64>,
}

pub(super) fn select(
    control: &ComprehensionDeclaration,
    artifact: &ProgramArtifact,
    instructions: &[ActivatedCollectionStep],
    steps: &[ActivatedTurnStep],
) -> Option<PackedFilter> {
    let [
        Step::Generator {
            source: V::Input(_),
            pattern:
                CollectionPattern::Bind {
                    local: item,
                    schema,
                },
        },
        Step::Operation(compare),
        Step::Filter(V::Local(guard)),
        tail @ ..,
    ] = control.steps.as_ref()
    else {
        return None;
    };
    let ActivatedCollectionStep::Generator {
        source,
        source_schema,
        ..
    } = instructions.first()?
    else {
        return None;
    };
    let schemas = artifact.schemas();
    let SchemaBody::UnsignedInteger(width) = schemas.get(*schema)?.body() else {
        return None;
    };
    if control.kind != ComprehensionKind::Matrix
        || compare.local != *guard
        || schemas.get(compare.schema)?.body() != &SchemaBody::Bool
        || !matches!(schemas.get(*source_schema)?.body(), SchemaBody::Matrix{element,dimensions}
            if **element == SchemaBody::UnsignedInteger(*width)
            && matches!(dimensions.as_ref(), [DimensionExpr::Constant(1), _]))
    {
        return None;
    }
    let scalar = |at| {
        let ActivatedCollectionStep::Operation { node, .. } = instructions.get(at)? else {
            return None;
        };
        let ActivatedTurnStep::Kernel(kernel) = steps.get(node.get() as usize)? else {
            return None;
        };
        Some(native_semantics::validated_scalar(&kernel.kernel)?.op())
    };
    let operand = |args: &[V]| {
        let (id, reversed) = match args {
            [V::Local(i), V::Constant(id)] if i == item => (*id, false),
            [V::Constant(id), V::Local(i)] if i == item => (*id, true),
            _ => return None,
        };
        let n = match (width, artifact.constants().get(id)?.data()) {
            (Width::W8, ValueData::U8(x)) => u64::from(*x),
            (Width::W16, ValueData::U16(x)) => u64::from(*x),
            (Width::W32, ValueData::U32(x)) => u64::from(*x),
            (Width::W64, ValueData::U64(x)) => *x,
            _ => return None,
        };
        Some((n, reversed))
    };
    let predicate = Predicate::select(scalar(1)?)?;
    let (limit, reversed) = operand(&compare.inputs)?;
    let factor = match tail {
        [] if control.yield_value == V::Local(*item) => None,
        [Step::Operation(product)]
            if control.yield_value == V::Local(product.local) && product.schema == *schema =>
        {
            match scalar(3)? {
                #[cfg(feature = "convert")]
                Op::U16Mul | Op::U32Mul => (),
                Op::U64Mul => (),
                _ => return None,
            }
            Some(operand(&product.inputs)?.0)
        }
        _ => return None,
    };
    Some(PackedFilter {
        source: *source,
        width: *width,
        predicate,
        limit,
        reversed,
        factor,
    })
}

impl PackedFilter {
    /// Never use a capacity bound to satisfy a fixed or refined result size.
    pub(super) fn input<'a>(self, value: &'a Value, output: &Schema) -> Option<SequenceView<'a>> {
        use DimensionExpr as D;
        if !matches!((output.body(),output.dimension_parameters()),
            (SchemaBody::Matrix{element,dimensions},[n])
            if **element == SchemaBody::UnsignedInteger(self.width)
            && matches!(dimensions.as_ref(), [D::Constant(1),D::Parameter(id)] if id.get()==0)
            && n.lower_bound()==&D::Constant(0) && n.upper_bound().is_none())
        {
            return None;
        }
        let ValueData::Matrix(row) = value.data() else {
            return None;
        };
        let xs = row.elements();
        match (self.width, xs) {
            (Width::W8, SequenceView::U8(_))
            | (Width::W16, SequenceView::U16(_))
            | (Width::W32, SequenceView::U32(_))
            | (Width::W64, SequenceView::U64(_)) => Some(xs),
            _ => None,
        }
    }

    pub(super) fn run(self, xs: SequenceView<'_>) -> Result<Buffer, ResidentKernelError> {
        let mut stats = FilterStats {
            packed_filters: 1,
            ..Default::default()
        };
        let reserve = filter_reservation::policy().unwrap_or(true);
        let result = match xs {
            SequenceView::U8(row) => self.filter(row, reserve, &mut stats).map(Buffer::U8),
            SequenceView::U16(row) => self.filter(row, reserve, &mut stats).map(Buffer::U16),
            SequenceView::U32(row) => self.filter(row, reserve, &mut stats).map(Buffer::U32),
            SequenceView::U64(row) => self.filter(row, reserve, &mut stats).map(Buffer::U64),
            _ => return Err(ResidentKernelError::InvalidInput),
        };
        filter_reservation::record(stats);
        result
    }

    fn filter<T: Copy + Into<u64> + TryFrom<u64>>(
        self,
        xs: &[T],
        reserve: bool,
        stats: &mut FilterStats,
    ) -> Result<Vec<T>, ResidentKernelError> {
        let mut out = Vec::new();
        if reserve && !xs.is_empty() {
            out.try_reserve_exact(xs.len())
                .map_err(|_| ResidentKernelError::InvalidShape)?;
            stats.reservations = 1;
            stats.reserved_elements = xs.len() as u64;
        }
        for &item in xs {
            stats.visited += 1;
            let x = item.into();
            let (lhs, rhs) = if self.reversed {
                (self.limit, x)
            } else {
                (x, self.limit)
            };
            if !self.predicate.test(lhs, rhs) {
                continue;
            }
            // A failing operation on a rejected element is never evaluated.
            let next = match self.factor {
                Some(factor) => x
                    .checked_mul(factor)
                    .and_then(|v| T::try_from(v).ok())
                    .ok_or(ResidentKernelError::Arithmetic)?,
                None => item,
            };
            if out.len() == out.capacity() {
                let target = out.len().saturating_mul(2).max(4).min(xs.len());
                out.try_reserve_exact(target - out.len())
                    .map_err(|_| ResidentKernelError::InvalidShape)?;
                stats.growths += 1;
                stats.growth_slots += out.len() as u64;
            }
            out.push(next);
            stats.emitted += 1;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plan(op: Op, reversed: bool) -> PackedFilter {
        PackedFilter {
            source: ResidentReadLocation::Input(ResidentRegion {
                kind: ResidentValueKind::Snapshot,
                offset: 0,
                len: 1,
                shape: ResidentShape::SCALAR,
            }),
            width: Width::W64,
            predicate: Predicate::select(op).unwrap(),
            limit: 2,
            reversed,
            factor: None,
        }
    }

    #[test]
    fn packed_filter_preserves_order_and_operand_position() {
        // Keep duplicates, non-monotonic order and the complete u64 domain.
        let xs = [3u64, 2, 0, 2, u64::MAX];
        for (op, direct, reversed) in [
            (Op::U64Lt, vec![0], vec![3, u64::MAX]),
            (Op::U64Le, vec![2, 0, 2], vec![3, 2, 2, u64::MAX]),
            (Op::U64Eq, vec![2, 2], vec![2, 2]),
            (Op::U64Ne, vec![3, 0, u64::MAX], vec![3, 0, u64::MAX]),
            (Op::U64Ge, vec![3, 2, 2, u64::MAX], vec![2, 0, 2]),
            (Op::U64Gt, vec![3, u64::MAX], vec![0]),
        ] {
            for (swap, expected) in [(false, direct), (true, reversed)] {
                for reserve in [false, true] {
                    let mut stats = FilterStats::default();
                    let got = plan(op, swap).filter(&xs, reserve, &mut stats).unwrap();
                    assert_eq!(got, expected);
                    assert_eq!(stats.visited, 5);
                    assert_eq!(stats.emitted, expected.len() as u64);
                    if reserve {
                        assert_eq!((stats.reservations, stats.growths), (1, 0));
                    }
                }
            }
        }
        assert!(Predicate::select(Op::U64Mul).is_none());
    }

    #[test]
    fn packed_filter_checks_products_after_the_predicate_at_each_width() {
        let mut filter = plan(Op::U64Le, false);
        filter.factor = Some(2);
        macro_rules! check {
            ($word:ty) => {{
                let xs: &[$word] = &[2, <$word>::MAX, 0];
                filter.limit = 2;
                assert_eq!(
                    filter
                        .filter(xs, true, &mut FilterStats::default())
                        .unwrap(),
                    [4, 0]
                );
                filter.limit = u64::MAX;
                let mut stats = FilterStats::default();
                assert!(matches!(
                    filter.filter(xs, false, &mut stats),
                    Err(ResidentKernelError::Arithmetic)
                ));
                assert_eq!((stats.visited, stats.emitted), (2, 1));
            }};
        }
        check!(u16);
        check!(u32);
        check!(u64);
    }
}
