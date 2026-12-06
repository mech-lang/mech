//! Bounded predictions derived from the same base and operator specifications
//! that drive the resumable parser. Summaries retain the original logical work,
//! fuel and peak requirements while eliding failed transactional execution.
//! Input outside the admitted ASCII window follows the ordinary continuation.
use super::super::Parser;
use super::super::rule::rules;
use super::operators::spec::{Spec, specification};
use super::operators::{EXPRESSION_OPERATOR_RULES, OperatorAtom, OperatorGuard};
use super::{base, statements};
use crate::document::RuleId;
use crate::document::TextSize;
use crate::document::parser::literal_scan::{LiteralProgress, LiteralScan};
const OPERATOR_COUNT: usize = EXPRESSION_OPERATOR_RULES.len();
pub(super) const MIN_ANALYSIS_ALLOWANCE: u64 = 4096;
const MAX_WHITESPACE_PREFIX: u64 = 128;
const ASCII_HEADS: u128 = ((1_u128 << 127) - 1) ^ ((1_u128 << 32) - 1);
#[derive(Clone, Copy)]
pub(super) struct Plan {
    mask: u128,
    work: u64,
    rewinds: u64,
    marker_depth: usize,
    rule_depth: usize,
    whitespace_visits: u64,
    literal_scans: u64,
}
impl Plan {
    const fn none() -> Self {
        Self {
            mask: 0,
            work: 0,
            rewinds: 0,
            marker_depth: 0,
            rule_depth: 0,
            whitespace_visits: 0,
            literal_scans: 0,
        }
    }
    const fn sequence(
        parts: &[Self],
        own_work: u64,
        own_rewinds: u64,
        own_markers: usize,
        own_depth: usize,
    ) -> Self {
        let mut result = Self {
            mask: ASCII_HEADS,
            work: own_work,
            rewinds: own_rewinds,
            marker_depth: own_markers,
            rule_depth: own_depth,
            whitespace_visits: 0,
            literal_scans: 0,
        };
        let mut index = 0;
        while index < parts.len() {
            let part = &parts[index];
            result.mask &= part.mask;
            result.work += part.work;
            result.rewinds += part.rewinds;
            result.marker_depth = peak(result.marker_depth, own_markers + part.marker_depth);
            result.rule_depth = peak(result.rule_depth, own_depth + part.rule_depth);
            result.whitespace_visits += part.whitespace_visits;
            result.literal_scans += part.literal_scans;
            index += 1;
        }
        result
    }
}

const fn peak(left: usize, right: usize) -> usize {
    if left > right { left } else { right }
}

// Rule summaries describe only the immutable canonical grammar. Input-specific
// recognition and work ledgers stay with each parser.
static BASE_PLANS: [Plan; base::NON_FIXED_RULES.len()] = {
    let mut plans = [Plan::none(); base::NON_FIXED_RULES.len()];
    let mut index = 0;
    while index < plans.len() {
        plans[index] = base_plan(base::NON_FIXED_RULES[index]);
        index += 1;
    }
    plans
};

static OPERATOR_PLANS: [Plan; OPERATOR_COUNT * 2] = {
    let mut plans = [Plan::none(); OPERATOR_COUNT * 2];
    let mut index = 0;
    while index < OPERATOR_COUNT {
        let rule = EXPRESSION_OPERATOR_RULES[index];
        plans[index] = operator(rule, 0, false);
        plans[index + OPERATOR_COUNT] = operator(rule, 0, true);
        index += 1;
    }
    plans
};

#[derive(Default)]
pub(super) struct OperatorCache {
    tokens: Option<Option<[(u64, u64); 2]>>,
}

fn token_costs() -> Option<[(u64, u64); 2]> {
    Some([whitespace_token(b' ')?, whitespace_token(b'\t')?])
}
pub(super) fn predict_operator(p: &mut Parser<'_>, rule: RuleId, allowance: u64) -> Option<u64> {
    #[cfg(test)]
    if p.state.disable_rejections_for_test {
        return None;
    }
    if allowance < MIN_ANALYSIS_ALLOWANCE || p.is_halted() {
        return None;
    }
    let at = p.offset();
    let first = p.cursor().byte()?;
    let has_prefix = matches!(first, b' ' | b'\t');
    if !has_prefix && !(b'!'..=b'~').contains(&first) {
        return None;
    }
    if at.0 > 0 && !p.source.byte_at(TextSize(at.0 - 1))?.is_ascii() {
        return None;
    }
    let index = EXPRESSION_OPERATOR_RULES
        .iter()
        .position(|candidate| *candidate == rule)?
        + OPERATOR_COUNT * usize::from(has_prefix);
    let plan = &OPERATOR_PLANS[index];
    let costs = if has_prefix {
        let cache = p
            .state
            .operator_storage
            .prediction
            .get_or_insert_with(|| alloc::boxed::Box::new(OperatorCache::default()));
        *cache.tokens.get_or_insert_with(token_costs)
    } else {
        Some([(0, 0); 2])
    };
    if plan.mask == 0 {
        return None;
    }
    let mut head = at;
    let mut spaces = 0_u64;
    let mut tabs = 0_u64;
    if has_prefix {
        let min_token_work = costs?.iter().map(|(work, _)| *work).min()?;
        let max = allowance
            .checked_div(min_token_work)?
            .min(MAX_WHITESPACE_PREFIX);
        loop {
            if head >= p.cursor().end() {
                return None;
            }
            match p.source.byte_at(head)? {
                b' ' => spaces += 1,
                b'\t' => tabs += 1,
                _ => break,
            }
            if spaces + tabs > max {
                return None;
            }
            head = TextSize(head.0.checked_add(1)?);
        }
    }
    let next = TextSize(head.0.checked_add(1)?);
    if next >= p.cursor().context_end() || next > p.cursor().end() {
        return None;
    }
    let byte = p.source.byte_at(head)?;
    if !(b'!'..=b'~').contains(&byte) || !p.source.byte_at(next)?.is_ascii() {
        return None;
    }
    if plan.mask & (1_u128 << byte) == 0 {
        return None;
    }
    let tokens = spaces + tabs;
    let [(space_work, space_rewinds), (tab_work, tab_rewinds)] = costs?;
    let work = plan.work + plan.whitespace_visits * (spaces * space_work + tabs * tab_work);
    let charges = plan.whitespace_visits * tokens;
    if work > allowance || charges > p.state.fuel {
        return None;
    }
    // The ordinary path may have emitted temporary whitespace tokens and
    // markers before its rejection. Preserve its fuel charges and ensure every
    // reserved marker finish and resource envelope would have fit.
    let reserve = p
        .state
        .events
        .len()
        .checked_add(p.state.open_markers.len())?
        .checked_add(tokens as usize)?
        .checked_add(plan.marker_depth.checked_mul(2)?)?
        .checked_add(3)?;
    if reserve > p.state.config.limits.max_events as usize {
        return None;
    }
    p.state
        .rules
        .note_peak(p.state.rules.len() + plan.rule_depth);
    p.state.peak_events = p
        .state
        .peak_events
        .max(p.state.events.len() + tokens as usize + plan.marker_depth);
    p.state.peak_open_markers = p
        .state
        .peak_open_markers
        .max(p.state.open_markers.len() + plan.marker_depth);
    p.state.rewinds +=
        plan.rewinds + plan.whitespace_visits * (spaces * space_rewinds + tabs * tab_rewinds);
    p.state.rewound_bytes += charges;
    p.state.fuel -= charges;
    p.state.stats.parser_steps = p.state.stats.parser_steps.saturating_add(charges);
    Some(work)
}
// Include failed earlier alternatives and the successful one-byte token. The
// repeat/choice and rule phases are the same for every admitted prefix byte.
// A changed spelling that is not one byte declines this prediction.
fn whitespace_token(byte: u8) -> Option<(u64, u64)> {
    let mut work = 4;
    let mut rewinds = 0;
    let base::Spec::Choice(choices) = base::specification(rules::SPACE_TAB)? else {
        return None;
    };
    for rule in choices {
        let spec = super::terminal_spec::fixed_terminal_spec(*rule)?;
        if spec.spacing != super::terminal_spec::TerminalSpacing::Exact {
            return None;
        }
        if spec.literal.as_bytes()[0] == byte {
            if spec.literal.len() != 1 {
                return None;
            }
            work += matched_literal_work(spec.literal)? + 5;
            return Some((work, rewinds));
        }
        work += literal(spec.literal).work + 5;
        rewinds += 1;
    }
    None
}

// Final-input literals reject a differing leading byte before either Unicode
// cursor runs. Keep prediction work equal to that actual one-read failure.
const fn literal(text: &'static str) -> Plan {
    let first = text.as_bytes()[0];
    Plan {
        mask: if first.is_ascii() {
            ASCII_HEADS & !(1_u128 << first)
        } else {
            ASCII_HEADS
        },
        work: 1,
        rewinds: 0,
        marker_depth: 0,
        rule_depth: 0,
        whitespace_visits: 0,
        literal_scans: 1,
    }
}

fn matched_literal_work(text: &'static str) -> Option<u64> {
    let source = alloc::format!("{text}x");
    let end = TextSize::checked_from_usize(text.len()).ok()?;
    let context_end = TextSize::checked_from_usize(source.len()).ok()?;
    let mut scan = LiteralScan::new(text, TextSize::ZERO, Some(context_end))?;
    let mut allowance = u64::MAX;
    match scan.advance(source.as_str(), end, context_end, true, &mut allowance) {
        LiteralProgress::Complete(Some(actual)) if actual == end => Some(u64::MAX - allowance),
        _ => None,
    }
}

const fn fixed(rule: RuleId) -> Plan {
    let Some(spec) = super::terminal_spec::fixed_terminal_spec(rule) else {
        return Plan::none();
    };
    let scan = literal(spec.literal);
    match spec.spacing {
        super::terminal_spec::TerminalSpacing::Exact => Plan::sequence(&[scan], 4, 1, 0, 1),
        super::terminal_spec::TerminalSpacing::Whitespace0Both => {
            Plan::sequence(&[whitespace(rules::WHITESPACE0), scan], 6, 1, 0, 1)
        }
    }
}

const fn whitespace(rule: RuleId) -> Plan {
    base_plan(rule)
}

const fn operator(rule: RuleId, nesting: usize, has_prefix: bool) -> Plan {
    if nesting >= EXPRESSION_OPERATOR_RULES.len() {
        return Plan::none();
    }
    match specification(rule) {
        Spec::Transpose if !has_prefix => Plan::sequence(&[fixed(rules::APOSTROPHE)], 3, 1, 0, 1),
        Spec::SpacedSubtract if !has_prefix => {
            Plan::sequence(&[whitespace(rules::WS1E)], 4, 1, 1, 1)
        }
        Spec::Aggregate { alternatives, .. } => {
            let mut out = Plan {
                mask: ASCII_HEADS,
                work: 2,
                rewinds: 1,
                marker_depth: 1,
                rule_depth: 1,
                whitespace_visits: 0,
                literal_scans: 0,
            };
            let mut index = 0;
            while index < alternatives.len() {
                let child = operator(alternatives[index], nesting + 1, has_prefix);
                out.mask &= child.mask;
                out.work += child.work + 1;
                out.rewinds += child.rewinds;
                out.literal_scans += child.literal_scans;
                out.whitespace_visits += child.whitespace_visits;
                out.marker_depth = peak(out.marker_depth, child.marker_depth + 1);
                out.rule_depth = peak(out.rule_depth, child.rule_depth + 1);
                index += 1;
            }
            out
        }
        Spec::Leaf {
            alternatives,
            guard,
            spacing,
            ..
        } => {
            if has_prefix && spacing.is_none() {
                return Plan::none();
            }
            let mut out = Plan {
                mask: ASCII_HEADS,
                work: 3,
                rewinds: 1,
                marker_depth: 1,
                rule_depth: 1,
                whitespace_visits: 0,
                literal_scans: 0,
            };
            if let Some(rule) = spacing {
                let child = whitespace(if has_prefix { rules::WS0E } else { rule });
                out.whitespace_visits = has_prefix as u64;
                out.mask &= child.mask;
                out.work += child.work + 1;
                out.rewinds += child.rewinds;
                out.literal_scans += child.literal_scans;
                out.rule_depth = peak(out.rule_depth, child.rule_depth + 1);
                if !has_prefix && matches!(rule, rules::WS1E | rules::SPACE_TAB1) {
                    return out;
                }
                if !matches!(
                    rule,
                    rules::WS0E | rules::SPACE_TAB0 | rules::WS1E | rules::SPACE_TAB1
                ) {
                    return Plan::none();
                }
            }
            let (child, extra) = match guard {
                OperatorGuard::None => (None, 2),
                OperatorGuard::NotCommentSigil => {
                    let [dash, slash] = statements::COMMENT_SIGIL_LITERALS;
                    let literal_scans = [literal(dash), literal(slash)];
                    (Some(Plan::sequence(&literal_scans, 4, 1, 0, 1)), 3)
                }
                OperatorGuard::NotMatrixMultiply => (
                    Some(operator(rules::MATRIX_MULTIPLY, nesting + 1, false)),
                    4,
                ),
                OperatorGuard::NotXor => (Some(operator(rules::XOR, nesting + 1, false)), 4),
                OperatorGuard::NotGeneratorArrow => (Some(fixed(rules::GENERATOR_ARROW)), 3),
            };
            out.work += extra;
            if let Some(child) = child {
                out.mask &= child.mask;
                out.work += child.work;
                out.rewinds += child.rewinds + 1;
                out.literal_scans += child.literal_scans;
                out.marker_depth = peak(out.marker_depth, child.marker_depth + 1);
                out.rule_depth = peak(out.rule_depth, child.rule_depth + 1);
            }
            out.work += 1;
            let mut index = 0;
            while index < alternatives.len() {
                let child = match &alternatives[index] {
                    OperatorAtom::CanonicalRule(rule) => fixed(*rule),
                    OperatorAtom::Text(text) => Plan::sequence(&[literal(text)], 3, 1, 0, 1),
                };
                out.mask &= child.mask;
                out.work += child.work + 2;
                out.rewinds += child.rewinds;
                out.literal_scans += child.literal_scans;
                out.rule_depth = peak(out.rule_depth, child.rule_depth + 1);
                index += 1;
            }
            out
        }
        _ => Plan::none(),
    }
}
pub(super) fn predict_base(
    p: &mut Parser<'_>,
    rule: RuleId,
    index: usize,
    allowance: u64,
) -> Option<(bool, u64)> {
    #[cfg(test)]
    if p.state.disable_rejections_for_test {
        return None;
    }
    if allowance < MIN_ANALYSIS_ALLOWANCE || p.is_halted() {
        return None;
    }
    let byte = p.cursor().byte()?;
    if !(b' '..=b'~').contains(&byte) {
        return None;
    }
    let plan = &BASE_PLANS[index];
    if plan.mask & (1_u128 << byte) == 0 || plan.work > allowance {
        return None;
    }
    if plan.literal_scans > 0 {
        let at = p.offset();
        let next = TextSize(at.0.checked_add(1)?);
        if next >= p.cursor().context_end()
            || next > p.cursor().end()
            || !p.source.byte_at(next)?.is_ascii()
        {
            return None;
        }
        if at.0 > 0 && !p.source.byte_at(TextSize(at.0 - 1))?.is_ascii() {
            return None;
        }
    }
    let reserve = p
        .state
        .events
        .len()
        .checked_add(p.state.open_markers.len())?
        .checked_add(plan.marker_depth.checked_mul(2)?)?
        .checked_add(3)?;
    if reserve > p.state.config.limits.max_events as usize {
        return None;
    }
    p.state
        .rules
        .note_peak(p.state.rules.len() + plan.rule_depth);
    p.state.peak_events = p
        .state
        .peak_events
        .max(p.state.events.len() + plan.marker_depth);
    p.state.peak_open_markers = p
        .state
        .peak_open_markers
        .max(p.state.open_markers.len() + plan.marker_depth);
    p.state.rewinds += plan.rewinds;
    Some((
        matches!(
            base::specification(rule),
            Some(base::Spec::Repeat {
                required: false,
                ..
            })
        ),
        plan.work,
    ))
}
const fn classified(class: base::CharacterClass) -> Plan {
    let mut mask = 0;
    let mut byte = b' ';
    while byte <= b'~' {
        if !class.accepts_ascii(byte) {
            mask |= 1_u128 << byte;
        }
        byte += 1;
    }
    Plan {
        mask,
        work: 3,
        rewinds: 1,
        marker_depth: 0,
        rule_depth: 1,
        whitespace_visits: 0,
        literal_scans: 0,
    }
}
const fn alternatives(
    rules: &[RuleId],
    work: u64,
    rewinds: u64,
    marker_depth: usize,
    rule_depth: usize,
) -> Plan {
    let mut out = Plan {
        mask: ASCII_HEADS,
        work,
        rewinds,
        marker_depth,
        rule_depth,
        whitespace_visits: 0,
        literal_scans: 0,
    };
    let mut index = 0;
    while index < rules.len() {
        let child = base_plan(rules[index]);
        out.mask &= child.mask;
        out.work += child.work + 1;
        out.rewinds += child.rewinds;
        out.marker_depth = peak(out.marker_depth, marker_depth + child.marker_depth);
        out.rule_depth = peak(out.rule_depth, rule_depth + child.rule_depth);
        out.literal_scans += child.literal_scans;
        index += 1;
    }
    out
}
const fn base_plan(rule: RuleId) -> Plan {
    if super::terminal_spec::fixed_terminal_spec(rule).is_some() {
        return fixed(rule);
    }
    let Some(spec) = base::specification(rule) else {
        return Plan::none();
    };
    match spec {
        base::Spec::Alias(child) => Plan::sequence(&[base_plan(child)], 2, 1, 0, 1),
        base::Spec::Classified(_, classify) => classified(classify),
        base::Spec::Choice(choices) => alternatives(choices, 2, 1, 0, 1),
        base::Spec::Repeat { required, choices } => Plan::sequence(
            &[alternatives(choices, 0, 0, 0, 0)],
            3,
            required as u64,
            0,
            1,
        ),
        base::Spec::RepeatedNode {
            first,
            single_first,
            ..
        } => {
            if single_first {
                Plan::sequence(&[base_plan(first[0])], 4, 1, 1, 1)
            } else {
                alternatives(first, 4, 1, 1, 1)
            }
        }
        base::Spec::Unless { excluded, rule } => Plan::sequence(
            &[alternatives(excluded, 0, 0, 0, 0), base_plan(rule)],
            3,
            2,
            0,
            1,
        ),
        base::Spec::Never => Plan {
            mask: ASCII_HEADS,
            work: 2,
            rewinds: 1,
            marker_depth: 0,
            rule_depth: 1,
            whitespace_visits: 0,
            literal_scans: 0,
        },
        _ => Plan::none(),
    }
}

#[cfg(test)]
#[path = "prediction_tests.rs"]
mod tests;
