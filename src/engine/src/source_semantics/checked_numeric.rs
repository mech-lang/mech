//! Checked numeric occurrences belong to the semantic compiler. Syntax
//! chooses an operator. Only the core planner resolves its two operands.
#[cfg(feature = "no_std")]
use alloc::string::String;
use mech_core::type_system::quantity::{Number, NumericKind, ResolvedBinary};
use mech_syntax::document::CanonicalOperator as Op;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CheckedOperation {
    Arithmetic(Op, ResolvedBinary<Number>),
    Comparison(Op, ResolvedBinary<Option<bool>>),
    #[cfg(all(feature = "compiler", not(feature = "no_std")))]
    Equality(Op),
}

// Source aliases map to one canonical operator. The reverse mapping is
// used only at the core quantity API, which is independent of syntax.
macro_rules! numeric_operators {
    ($($family:ident($variant:ident, $resolve:path) {
        $($op:ident => $text:literal $(| $alias:literal)*),+ $(,)?
    })+) => {
        impl CheckedOperation {
            $(
                #[cfg(all(feature = "compiler", not(feature = "no_std")))]
                pub(crate) fn $family(op: &str) -> Option<Op> {
                    match op {
                        $($text $(| $alias)* => Some(Op::$op),)+
                        _ => None,
                    }
                }
            )+

            pub(crate) fn resolve(
                operator: Op,
                left: &Number,
                right: &Number,
                expected: Option<&NumericKind>,
            ) -> Option<Result<Self, String>> {
                match operator {
                    $($(Op::$op => Some($resolve(left, $text, right, expected)
                        .map(|plan| Self::$variant(operator, plan))),)+)+
                    _ => None,
                }
            }
        }
    };
}

fn comparison(
    left: &Number,
    op: &str,
    right: &Number,
    _: Option<&NumericKind>,
) -> Result<ResolvedBinary<Option<bool>>, String> {
    left.resolve_comparison(op, right)
}

numeric_operators! {
    arithmetic(Arithmetic, Number::resolve_binary) {
        Add => "+", Subtract => "-", Multiply => "*", Divide => "/", Modulus => "%",
    }
    comparison(Comparison, comparison) {
        EqualTo => "==" | "=", NotEqual => "!=" | "≠",
        LessThan => "<", LessThanEqual => "<=" | "≤",
        GreaterThan => ">", GreaterThanEqual => ">=" | "≥",
    }
}

#[cfg(all(feature = "compiler", not(feature = "no_std")))]
impl CheckedOperation {
    pub(crate) fn inputs(&self) -> Option<[&Number; 2]> {
        match self {
            Self::Arithmetic(_, p) => Some([&p.left, &p.right]),
            Self::Comparison(_, p) => Some([&p.left, &p.right]),
            Self::Equality(_) => None,
        }
    }
}

/// Fixed geometry for elementwise operations. Singleton axes broadcast
/// independently. A scalar operand has no axes and needs no index.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct MatrixLanes {
    pub rows: u64,
    pub cols: u64,
}

impl MatrixLanes {
    /// A fixed nonsingleton extent determines the result on every successful
    /// path. A singleton paired with a live input yields that input's extent.
    /// Unknown operands still need a compatibility check at execution.
    pub fn broadcast_axis(
        left: Option<u64>,
        right: Option<u64>,
    ) -> Result<Option<u64>, &'static str> {
        match (left, right) {
            (Some(1), n) | (n, Some(1)) => Ok(n),
            (Some(a), Some(b)) if a != b => Err("different matrix shapes"),
            (a, b) => Ok(a.or(b)),
        }
    }

    pub fn broadcast(self, other: Self) -> Option<Self> {
        Some(Self {
            rows: Self::broadcast_axis(Some(self.rows), Some(other.rows)).ok()??,
            cols: Self::broadcast_axis(Some(self.cols), Some(other.cols)).ok()??,
        })
    }

    pub fn count(self) -> Option<usize> {
        self.rows
            .checked_mul(self.cols)
            .and_then(|v| usize::try_from(v).ok())
    }

    pub fn snapshot_offset(self, index: usize) -> usize {
        let rows = self.rows as usize;
        (index % rows) * self.cols as usize + index / rows
    }

    /// Called only for offsets strictly below the checked output count.
    pub fn offset(self, result: Self, index: usize) -> usize {
        let height = result.rows as usize;
        let row = if self.rows == 1 { 0 } else { index % height };
        let col = if self.cols == 1 { 0 } else { index / height };
        row + col * self.rows as usize
    }
}
