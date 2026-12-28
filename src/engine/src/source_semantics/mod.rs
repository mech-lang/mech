//! Engine-owned semantics for strictly valid canonical syntax.
//!
//! This frontend consumes typed red-tree views directly. It never constructs
//! or accepts the retiring aggregate parser tree.
//!
//! Tuples, records, maps, tables, and tuple structures emit the maintained
//! `core/composite-pack` operation with canonical children and one declared
//! output schema. Its bound canonical constructor validates child identities;
//! field labels and tuple tags never come from diagnostic text during execution.

#[cfg(feature = "semantic-compiler")]
mod checked_numeric;
#[cfg(feature = "semantic-compiler")]
pub(crate) use checked_numeric::{CheckedOperation, MatrixLanes};
mod arguments;
pub(crate) use arguments::ArgumentOrder;
mod disposition;
mod frontend;

pub use disposition::*;
pub use frontend::*;

/// A handler needs the complete input prefix, including the producers
/// of its last input. Only independent output equations can consume the
/// candidate state. Preserve their relative order and the source spans.
pub(crate) fn activation_entry<T>(
    preceding: &[T],
    reads: &std::collections::BTreeSet<String>,
    mut equation: impl FnMut(&T) -> Option<String>,
) -> usize {
    preceding
        .iter()
        .rposition(|item| equation(item).is_none_or(|name| reads.contains(&name)))
        .map_or(0, |i| i + 1)
}
