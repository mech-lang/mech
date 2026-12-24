pub(crate) mod base;
pub(crate) mod combinator;
pub(crate) mod control_operators;
pub(crate) mod declarations;
pub(crate) mod document;
pub(crate) mod document_grammar;
pub(crate) mod found;
pub(crate) mod grammar;
pub(crate) mod imports;
pub(crate) mod kinds;
pub(crate) mod literals;
pub(crate) mod mechdown;
pub(crate) mod operators;
pub(crate) mod paths;
pub(crate) mod pattern_primitives;
#[cfg(test)]
mod ports;
pub(super) mod prediction;
mod primitives;
pub(crate) mod prose;
pub(crate) mod recursive_core;
pub(crate) mod roots;
pub(crate) mod source_imports;
pub(crate) mod statements;
pub(crate) mod strings;
pub(crate) mod structure_shell;
pub(crate) mod subscript_primitives;
pub mod terminal_spec;
#[cfg(test)]
mod test_support;

#[cfg(test)]
use mechdown::{CanonicalMechdownRuleSnapshot, parse_canonical_mechdown_rule_for_test};
#[cfg(test)]
use ports::{
    CanonicalRuleSnapshot, canonical_base_rule_supported, parse_canonical_base_rule_for_test,
    parse_canonical_tag_for_test,
};
pub use terminal_spec::{
    FIXED_TERMINAL_COUNT, FIXED_TERMINALS, FixedTerminalSpec, TerminalSpacing, fixed_terminal_spec,
};
#[cfg(test)]
use test_support::{
    CanonicalRuleOutcome, CanonicalSourceRuleSnapshot, parse_canonical_declaration_rule_for_test,
    parse_canonical_document_rule_for_test, parse_canonical_executable_rule_for_test,
    parse_canonical_expression_rule_for_test, parse_canonical_literal_path_kind_rule_for_test,
    parse_canonical_module_import_rule_for_test, parse_canonical_primitive_rule_for_test,
    parse_canonical_structure_rule_for_test,
};

#[cfg(test)]
mod continuation_test_support;

#[cfg(all(test, any(feature = "std", not(feature = "no_std"))))]
#[path = "../../../../tests/canonical_rules/mod.rs"]
mod tests;
