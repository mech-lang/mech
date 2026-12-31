//! Static context scopes, versioned evidence and history bounds.
mod evidence;
pub mod history;
pub use evidence::Evidence;
pub mod temporal;

pub use super::context_path::{is_valid_scope, path_covers, validate_path};

#[cfg(test)]
mod tests;
