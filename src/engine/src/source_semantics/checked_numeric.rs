//! Checked numeric occurrences belong to the semantic compiler. Syntax
//! chooses an operator. Only the core planner resolves its two operands.
#[cfg(feature = "no_std")]
use alloc::string::String;
use mech_core::type_system::quantity::{BinaryError, Number, NumericKind, ResolvedBinary};
use mech_syntax::document::CanonicalOperator as Op;

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CheckedOperation {
    Arithmetic(Op, ResolvedBinary<Number>),
    Comparison(Op, ResolvedBinary<Option<bool>>),
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    DirectComparison(Op),
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    WholeEquality(Op, Box<crate::draft16::CheckedCall>),
    #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
    Concatenate,
}

// Source aliases map to one canonical operator. The reverse mapping is
// used only at the core quantity API, which is independent of syntax.
macro_rules! numeric_operators {
    ($($family:ident($variant:ident, $resolve:path) {
        $($op:ident => $text:literal $(| $alias:literal)*),+ $(,)?
    })+) => {
        impl CheckedOperation {
            $(
                #[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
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
                ieee_intermediates: bool,
            ) -> Option<Result<Self, BinaryError>> {
                match operator {
                    $($(Op::$op => Some($resolve(left, $text, right, expected, ieee_intermediates)
                        .map(|plan| Self::$variant(operator, plan))),)+)+
                    _ => None,
                }
            }
        }
    };
}

impl CheckedOperation {
    /// The core error retains the failed domains in operand order. Look up
    /// the offending occurrence only on failure, never by comparing values
    /// (different variables can have the same value or graph edge).
    pub(crate) fn diagnostic(
        error: BinaryError,
        operand: impl FnOnce(usize) -> Option<String>,
    ) -> String {
        let BinaryError::NoPromotion { left, right } = error else {
            return error.into();
        };
        let (index, source, target) = match (left, right) {
            (a, b) if a.is_integer() && b.is_float() => (0, a, b),
            (a, b) if a.is_float() && b.is_integer() => (1, b, a),
            _ => return error.into(),
        };
        let source = source.name();
        let target = target.name();
        let name = operand(index)
            .filter(|text| {
                !text.is_empty() && text.len() <= 64 && !text.contains(char::is_whitespace)
            })
            .unwrap_or_else(|| format!("the {source} operand"));
        format!(
            "{error}. Some {source} values lose precision in {target}. Convert {name} explicitly if rounding is intended."
        )
    }
}

fn comparison(
    left: &Number,
    op: &str,
    right: &Number,
    _: Option<&NumericKind>,
    _: bool,
) -> Result<ResolvedBinary<Option<bool>>, BinaryError> {
    left.resolve_comparison(op, right)
}

numeric_operators! {
    arithmetic(Arithmetic, Number::resolve_binary_with_intermediates) {
        Add => "+", Subtract => "-", Multiply => "*", Divide => "/", Modulus => "%", Power => "^",
    }
    comparison(Comparison, comparison) {
        EqualTo => "==" | "=", NotEqual => "!=" | "≠",
        LessThan => "<", LessThanEqual => "<=" | "≤",
        GreaterThan => ">", GreaterThanEqual => ">=" | "≥",
    }
}

#[cfg(all(feature = "semantic-compiler", not(feature = "no_std")))]
impl CheckedOperation {
    pub(crate) fn equality(op: &str) -> Option<Op> {
        Self::comparison(op).filter(|op| matches!(op, Op::EqualTo | Op::NotEqual))
    }

    pub(crate) fn inputs(&self) -> Option<[&Number; 2]> {
        match self {
            Self::Arithmetic(_, p) => Some([&p.left, &p.right]),
            Self::Comparison(_, p) => Some([&p.left, &p.right]),
            Self::DirectComparison(_) | Self::WholeEquality(..) | Self::Concatenate => None,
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
