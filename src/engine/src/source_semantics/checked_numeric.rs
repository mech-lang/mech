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
