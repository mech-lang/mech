use alloc::vec::Vec;

use crate::document::{ParserContextId, RuleId};

pub use super::canonical_rules::rules;
pub use super::canonical_rules::{CANONICAL_RULE_COUNT, CANONICAL_RULES};

const fn stable_hash(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut hash = 0x811c_9dc5_u32;
    let mut index = 0;
    while index < bytes.len() {
        hash ^= bytes[index] as u32;
        hash = hash.wrapping_mul(0x0100_0193);
        index += 1;
    }
    hash
}

pub const fn parser_context_id(name: &str) -> ParserContextId {
    ParserContextId(stable_hash(name))
}

pub fn canonical_rule_id(name: &str) -> Option<RuleId> {
    CANONICAL_RULES
        .binary_search_by_key(&name, |(candidate, _)| *candidate)
        .ok()
        .map(|index| CANONICAL_RULES[index].1)
}

pub fn canonical_rule_name(rule: RuleId) -> Option<&'static str> {
    CANONICAL_RULES
        .iter()
        .find_map(|(name, candidate)| (*candidate == rule).then_some(*name))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct RuleFrame {
    context: Option<ParserContextId>,
    canonical: Option<RuleId>,
}

#[derive(Clone, Debug, Default)]
pub struct RuleStack {
    rules: Vec<RuleFrame>,
    peak_depth: usize,
}

impl RuleStack {
    pub fn push(&mut self, context: ParserContextId, canonical: Option<RuleId>) {
        if let Some(rule) = canonical {
            self.push_canonical(rule);
        } else {
            self.push_context(context);
        }
    }

    pub fn push_context(&mut self, context: ParserContextId) {
        self.rules.push(RuleFrame {
            context: Some(context),
            canonical: None,
        });
        self.peak_depth = self.peak_depth.max(self.rules.len());
    }

    pub fn push_canonical(&mut self, rule: RuleId) {
        self.rules.push(RuleFrame {
            context: None,
            canonical: Some(rule),
        });
        self.peak_depth = self.peak_depth.max(self.rules.len());
    }

    pub fn current_rule(&self) -> Option<RuleId> {
        self.rules.last().and_then(|frame| frame.canonical)
    }

    pub(crate) fn inside(&self, rule: RuleId) -> bool {
        self.rules
            .iter()
            .rev()
            .any(|frame| frame.canonical == Some(rule))
    }

    pub fn current_context(&self) -> Option<ParserContextId> {
        self.rules.last().and_then(|frame| frame.context)
    }

    pub(crate) fn note_peak(&mut self, depth: usize) {
        self.peak_depth = self.peak_depth.max(depth);
    }

    pub(crate) fn peak_depth(&self) -> usize {
        self.peak_depth
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn truncate(&mut self, len: usize) {
        self.rules.truncate(len);
    }
}

#[cfg(test)]
mod tests {
    use alloc::collections::{BTreeMap, BTreeSet};

    use super::*;

    #[test]
    fn generated_canonical_inventory_is_exact_and_collision_free() {
        assert_eq!(CANONICAL_RULE_COUNT, 543);
        assert_eq!(CANONICAL_RULES.len(), 543);

        let mut names = BTreeSet::new();
        let mut hashes = BTreeMap::new();
        for (name, id) in CANONICAL_RULES {
            assert!(names.insert(*name), "duplicate canonical rule {name}");
            if let Some(previous) = hashes.insert(*id, *name) {
                panic!("RuleId collision between {previous} and {name}: {id}");
            }
            assert_eq!(canonical_rule_id(name), Some(*id));
            assert_eq!(canonical_rule_name(*id), Some(*name));
        }
    }

    #[test]
    fn internal_contexts_are_not_canonical_rules() {
        let context = parser_context_id("internal-additive-context");
        assert!(canonical_rule_id("internal-additive-context").is_none());
        assert_ne!(context.0, 0);
    }

    #[test]
    fn canonical_and_internal_context_frames_have_disjoint_attribution() {
        let mut stack = RuleStack::default();
        let context = parser_context_id("internal-test");
        let canonical = rules::GRAMMAR;

        stack.push_context(context);
        assert_eq!(stack.current_context(), Some(context));
        assert_eq!(stack.current_rule(), None);

        stack.push_canonical(canonical);
        assert_eq!(stack.current_context(), None);
        assert_eq!(stack.current_rule(), Some(canonical));

        stack.truncate(1);
        assert_eq!(stack.current_context(), Some(context));
        assert_eq!(stack.current_rule(), None);
    }
}
