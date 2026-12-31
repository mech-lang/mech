//! Storage-blind semantic type-system authorities.

pub mod builtin;
mod callback;
pub use callback::callback_accepts;
pub mod context_path;
pub mod temporal;
pub mod conversion;
pub mod diagnostic;
#[cfg(feature = "quantity-arithmetic")]
pub mod quantity;
pub mod resolved;
pub mod resolved_value;
pub mod scheme;
pub mod solver;

pub use self::builtin::*;
pub use self::conversion::*;
pub use self::diagnostic::*;
pub use self::resolved::*;
pub use self::resolved_value::*;
pub use self::scheme::*;
pub use self::solver::*;

#[cfg(all(feature = "semantic-compiler", any(feature = "std", not(feature = "no_std"))))]
pub mod kind;
#[cfg(all(feature = "semantic-compiler", any(feature = "std", not(feature = "no_std"))))]
pub mod turn;
