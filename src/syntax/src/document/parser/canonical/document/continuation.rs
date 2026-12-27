//! Owned phases for the canonical document grammar combinators. Recognition and
//! recovery still use Attempt; scheduling yields without unwinding these phases.
use super::definition_replay::{Position as DefinitionPosition, Recording as DefinitionRecording};
use super::*;
use crate::document::parser::checkpoint::ParserCheckpoint;
use crate::document::parser::delimiter_scan::{DelimiterProgress, DelimiterScan};
use crate::document::parser::event::Event;
use crate::document::parser::grapheme_scan::ScanSource;
use crate::document::parser::literal_scan::{LiteralProgress, LiteralScan};
use crate::document::parser::marker::{CompletedMarker, Marker};
use crate::document::{TextRange, TextSize, TokenFlags};
use alloc::{boxed::Box, string::String, vec::Vec};

#[derive(Clone, Copy)]
struct Sequence<'g> {
    items: &'g [GrammarExpression],
    index: usize,
    checkpoint: ParserCheckpoint,
    initial: GrammarState,
    committed: bool,
    distinctive: bool,
    inline: bool,
}
#[derive(Clone, Copy)]
struct Choice<'g> {
    items: &'g [GrammarExpression],
    index: usize,
    checkpoint: ParserCheckpoint,
    initial: GrammarState,
}
#[derive(Clone, Copy)]
struct Repetition<'g> {
    item: &'g GrammarExpression,
    require_one: bool,
    count: usize,
    committed: bool,
    checkpoint: ParserCheckpoint,
    initial: GrammarState,
}
// Only the plain subtitle arm begins with this alphabetic lookahead.
fn skip_plain_subtitle(
    parser: &Parser<'_>,
    item: &GrammarExpression,
    final_input: bool,
) -> bool {
    if !matches!(item, GrammarExpression::Peek(GrammarExpression::Sequence(
        [GrammarExpression::Rule(rules::ALPHA_TOKEN), ..]
    ))) || parser.current_rule() != Some(rules::UL_SUBTITLE)
    {
        return false;
    }
    let view = parser.cursor().context_view();
    !view.is_line_start()
        || match view.following_line_first_byte() {
            Some(byte) => byte != b'-',
            None => final_input,
        }
}

// An invariant's exclamation must occur on the same physical line as its
// identifier. The call frame covers this bounded prefix check. Visit retained
// chunks so edited documents and contiguous input use the same parser work.
fn sealed_prefix_excludes_invariant(parser: &Parser<'_>) -> bool {
    const MAX_PREFIX_BYTES: u32 = 64;
    let cursor = parser.cursor();
    let mut offset = cursor.offset();
    let consume_end = cursor.end();
    let probe_end = offset + TextSize(consume_end.0.saturating_sub(offset.0).min(MAX_PREFIX_BYTES));
    while offset < probe_end {
        let Some(chunk) = parser.source().chunk_at(offset) else {
            return false;
        };
        let end = chunk.range.end.min(probe_end);
        let start_in_chunk = (offset - chunk.range.start).to_usize();
        let end_in_chunk = (end - chunk.range.start).to_usize();
        for &byte in &chunk.text.as_bytes()[start_in_chunk..end_in_chunk] {
            match byte {
                b'!' => return false,
                b'\n' | b'\r' => return true,
                _ => {}
            }
        }
        offset = end;
    }
    probe_end == consume_end
}

struct FunctionMatchPeriod {
    end: ParserCheckpoint,
    statement_start: TextSize,
    committed: bool,
}

// An expression can already own the period required by the named function.
fn ends_with_period(parser: &Parser<'_>, start: TextSize) -> bool {
    let end = parser.offset();
    end > start
        && parser.source().byte_at(end - TextSize(1)) == Some(b'.')
        && (0..parser.state.events.len()).rev().find_map(|index| {
            match parser.state.events.get(index)? {
                Event::Token { kind, range, .. } => {
                    Some(*kind == SyntaxKind::Period && range.end == end)
                }
                Event::Finish | Event::Tombstone => None,
                _ => Some(false),
            }
        }) == Some(true)
}

fn dedented_after_match(parser: &Parser<'_>, period: &FunctionMatchPeriod) -> bool {
    let lines = parser.source().line_index();
    let body_line = lines.line_of(period.statement_start);
    let next = parser.offset();
    let next_line = lines.line_of(next);
    let Some(body_start) = lines.line_start(body_line) else {
        return false;
    };
    let Some(next_start) = lines.line_start(next_line) else {
        return false;
    };
    // A match can also be an intermediate statement. On subsequent indented
    // lines, keep looking for an explicit terminator.
    next_line > body_line
        && next - next_start < period.statement_start - body_start
        && parser
            .source()
            .text(TextRange::new(body_start, period.statement_start))
            .is_ok_and(|prefix| prefix.chars().all(super::super::super::terminal::is_horizontal_space))
}

struct Separated<'g> {
    separator: &'g GrammarExpression,
    item: &'g GrammarExpression,
    committed: bool,
    checkpoint: ParserCheckpoint,
    initial: GrammarState,
    statement_start: TextSize,
    function_period: Option<Box<FunctionMatchPeriod>>,
}

struct RuleExit<'g> {
    specification: &'g DocumentRule,
    checkpoint: ParserCheckpoint,
    marker: Option<Marker>,
    outer: GrammarState,
}

#[derive(Clone, Copy)]
struct Mika<'g> {
    triples: &'g [(&'g str, &'g str, &'g str)],
    index: usize,
    part: usize,
    checkpoint: ParserCheckpoint,
}
struct Fence<'g> {
    scan: DelimiterScan,
    safe_end: TextSize,
    sealed: bool,
    child: Box<Continuation<'g>>,
}

// A comment's double dash is also a valid pair of unary operators. Probe only
// complete expression arms before letting pattern recovery claim that prefix.
const FSM_EXPRESSION_ARMS: GrammarExpression = GrammarExpression::Choice(&[
    GrammarExpression::Rule(rules::FSM_GUARD_ARM),
    GrammarExpression::Rule(rules::FSM_TRANSITION),
]);
const FSM_COMMENT_ARM: GrammarExpression = GrammarExpression::Sequence(&[
    GrammarExpression::Rule(rules::FSM_COMMENT_ARM),
    GrammarExpression::Rule(rules::WHITESPACE0),
]);
enum Frame<'g> {
    RootResult,
    RootComplete(Marker, usize),
    Header(Sequence<'g>, TextSize, TextSize, String),

    NestingResult(&'g DocumentRule, Option<Marker>, usize),
    NestingComplete(&'g DocumentRule, Option<Marker>, usize),
    RuleComplete(RuleExit<'g>),
    FenceComplete(Marker),

    MikaStart(&'g [(&'g str, &'g str, &'g str)], usize),
    MikaPart(Mika<'g>),
    MikaToken(Mika<'g>, Marker, usize, Option<TextSize>),
    CallRule(RuleId),
    RuleExit(RuleExit<'g>),
    NamedRuleResult(RuleId, TextSize),
    LeadingComment,
    CommentProbe(&'g GrammarExpression, ParserCheckpoint),
    CommentExpression(&'g GrammarExpression, ParserCheckpoint, bool),
    CommentRecoveryCheck(&'g GrammarExpression, ParserCheckpoint, usize, bool),
    CommentTerminal(&'g GrammarExpression, ParserCheckpoint, bool),
    FsmCommentProbe(&'g GrammarExpression, ParserCheckpoint),
    FsmCommentExpression(&'g GrammarExpression, ParserCheckpoint, GrammarState, bool),
    Builtin(&'g str),
    Expression(&'g GrammarExpression),
    LiteralResult(Option<TextSize>),
    FenceBody,
    FenceScan(Box<Fence<'g>>),
    FenceAdvance(Box<Fence<'g>>, TextRange),
    FenceChild(Box<Fence<'g>>),
    FenceResult,
    FenceFallback(Marker),
    Sequence(Sequence<'g>),
    Choice(Choice<'g>),
    BestChoice(
        Choice<'g>,
        Option<(usize, u32)>,
        Option<Box<DefinitionRecording>>,
    ),
    Optional(ParserCheckpoint, GrammarState),
    Lookahead(ParserCheckpoint, GrammarState, bool, bool),
    Repetition(Repetition<'g>),
    FirstSeparated(&'g GrammarExpression, &'g GrammarExpression, TextSize),
    Separator(Separated<'g>),
    SeparatedItem(Separated<'g>, bool),
}

// At most one delegated continuation is active at a time. Poll it in place,
// leaving the combinator stack sized for its own phases.
enum Child<'g> {
    Missing(recovery::MissingContinuation<'static>),
    Abandon(recovery::AbandonContinuation<'static>),
    Nesting(recovery::NestingContinuation),
    MikaScan(Mika<'g>, Marker, usize, LiteralScan<'g>),
    Base(base::continuation::Continuation),
    String(strings::Continuation),
    Comment(statements::Continuation),
    Prose(prose::Continuation),
    Operator(operators::Continuation),
    Path(paths::Continuation),
    Kind(kinds::Continuation),
    Mechdown(mechdown::Continuation),
    Number(literals::Continuation),
    Primitive(primitives::Continuation),
    Structure(structure_shell::Continuation),
    Declaration(declarations::Continuation),
    SourceImport(source_imports::Continuation),
    ModuleImport(imports::Continuation),
    Precedence(recursive_core::Continuation),
    Literal(LiteralScan<'g>),
}

pub(crate) enum Progress {
    Complete(Attempt),
    NeedsProcessing,
    NeedInput,
    Limited,
}

pub(crate) struct Continuation<'g> {
    frames: Vec<Frame<'g>>,
    child: Option<Child<'g>>,
    result: Attempt,
    pub(super) state: GrammarState,
    pub steps: u64,
    pub child_work: u64,
    pub peak_frames: usize,
    definition_poll: u64,
    function_period: Option<Box<FunctionMatchPeriod>>,
}

impl<'g> Continuation<'g> {
    pub(super) fn new(expression: &'g GrammarExpression, state: GrammarState) -> Self {
        Self {
            frames: alloc::vec![Frame::Expression(expression)],
            child: None,
            result: Attempt::NoMatch,
            state,
            steps: 0,
            child_work: 0,
            peak_frames: 1,
            definition_poll: 0,
            function_period: None,
        }
    }
    pub fn for_rule(specification: &'g DocumentRule) -> Self {
        let mut continuation = Self::new(&specification.expression, GrammarState::default());
        continuation.frames[0] = Frame::CallRule(specification.rule);
        continuation
    }

    pub fn document_root() -> Self {
        let mut continuation = Self::for_rule(document_rule(rules::PARSE).expect("document root"));
        continuation.frames.insert(0, Frame::RootResult);
        continuation
    }

    fn enter_rule(
        &mut self,
        parser: &mut Parser<'_>,
        specification: &'g DocumentRule,
        final_input: bool,
    ) {
        if !document_rule_enabled(specification)
            || specification.rule == rules::INVARIANT_DEFINE
                && final_input
                && sealed_prefix_excludes_invariant(parser)
        {
            self.result = Attempt::NoMatch;
            return;
        }
        let checkpoint = parser.checkpoint();
        if !parser.push_nesting() {
            let depth = parser.state.rules.len();
            parser.state.rules.push_canonical(specification.rule);
            let marker = specification.root.then(|| parser.start());
            self.push(Frame::NestingResult(specification, marker, depth));
            self.delegate(Child::Nesting(recovery::NestingContinuation::new()));
            return;
        }
        parser.state.rules.push_canonical(specification.rule);
        if specification.rule == rules::EVAL_INLINE_MECH_CODE && parser.cursor().starts_with("{{") {
            parser.state.rules.truncate(checkpoint.rule_depth);
            parser.pop_nesting();
            parser.rewind(checkpoint);
            self.result = Attempt::NoMatch;
            return;
        }
        let marker = specification.kind.map(|_| parser.start());
        let outer = core::mem::take(&mut self.state);
        self.push(Frame::RuleExit(RuleExit {
            specification,
            checkpoint,
            marker,
            outer,
        }));
        if specification.rule == rules::MECH_CODE_ALT {
            self.push(Frame::CommentProbe(
                &specification.expression,
                parser.checkpoint(),
            ));
            self.push(Frame::CallRule(rules::WHITESPACE0));
        } else if specification.rule == rules::FSM_ARM {
            self.push(Frame::FsmCommentProbe(
                &specification.expression,
                parser.checkpoint(),
            ));
        } else {
            self.push(Frame::Expression(super::platform::expression(
                specification,
            )));
        }
    }

    fn comment_selected(
        &mut self,
        parser: &mut Parser<'_>,
        expression: &'g GrammarExpression,
        checkpoint: ParserCheckpoint,
        comment: bool,
    ) {
        parser.rewind(checkpoint);
        if comment {
            self.push(Frame::LeadingComment);
            self.push(Frame::CallRule(rules::WHITESPACE0));
        } else {
            self.push(Frame::Expression(expression));
        }
    }
    fn push(&mut self, frame: Frame<'g>) {
        self.frames.push(frame);
        self.peak_frames = self.peak_frames.max(self.frames.len());
    }
    fn delegate(&mut self, child: Child<'g>) {
        debug_assert!(self.child.is_none());
        self.child = Some(child);
        self.peak_frames = self.peak_frames.max(self.frames.len() + 1);
    }

    fn has_phase(&self) -> bool {
        self.child.is_some() || !self.frames.is_empty()
    }

    fn sequence(&mut self, parser: &mut Parser<'_>, frame: Sequence<'g>) {
        let header = frame.index == 6
            && frame.items.len() == 9
            && matches!(frame.items.first(), Some(GrammarExpression::Rule(rule)) if *rule == rules::CODEBLOCK_SIGIL);
        if header {
            self.push(Frame::Header(
                frame,
                frame.checkpoint.cursor.offset + TextSize(3),
                parser.offset(),
                String::new(),
            ));
        } else {
            self.push(Frame::Sequence(frame));
            self.push(Frame::Expression(&frame.items[frame.index]));
        }
    }
    fn repeat(&mut self, parser: &Parser<'_>, mut frame: Repetition<'g>) {
        frame.checkpoint = parser.checkpoint();
        frame.initial = self.state;
        self.push(Frame::Repetition(frame));
        self.push(Frame::Expression(frame.item));
    }
    fn separated(&mut self, parser: &Parser<'_>, mut frame: Separated<'g>) {
        frame.checkpoint = parser.checkpoint();
        frame.initial = self.state;
        if parser.current_rule() == Some(rules::FUNCTION_DEFINE_STATEMENTS)
            && ends_with_period(parser, frame.statement_start)
        {
            frame.function_period = Some(Box::new(FunctionMatchPeriod {
                end: frame.checkpoint,
                statement_start: frame.statement_start,
                committed: frame.committed,
            }));
        }
        let separator = frame.separator;
        self.push(Frame::Separator(frame));
        self.push(Frame::Expression(separator));
    }

    fn finish_separated(&mut self, frame: Separated<'g>) {
        self.function_period = frame.function_period;
        self.result = Self::aggregate(frame.committed);
    }
    fn aggregate(committed: bool) -> Attempt {
        if committed {
            Attempt::Committed
        } else {
            Attempt::Matched
        }
    }

    fn definition_position(&self, input_final: bool, allowance: u64) -> DefinitionPosition {
        DefinitionPosition {
            poll: self.definition_poll,
            steps: self.steps,
            child_work: self.child_work,
            allowance,
            input_final,
            delimiter: self.state.codeblock_delimiter,
        }
    }

    fn record_structural_choice(
        &self,
        parser: &mut Parser<'_>,
        expression: &GrammarExpression,
        input_final: bool,
        allowance: u64,
    ) -> Option<Box<DefinitionRecording>> {
        let GrammarExpression::Rule(rule) = expression else {
            return None;
        };
        let kind = match *rule {
            rules::VARIABLE_DEFINE if parser.current_rule() == Some(rules::STATEMENT) => {
                SyntaxKind::VariableDefine
            }
            rules::FUNCTION_DEFINE if parser.current_rule() == Some(rules::MECH_CODE_ALT) => {
                SyntaxKind::FunctionDefine
            }
            rules::STATEMENT if parser.current_rule() == Some(rules::MECH_CODE_ALT) => {
                SyntaxKind::Statement
            }
            _ => return None,
        };
        DefinitionRecording::begin(
            parser,
            self.definition_position(input_final, allowance),
            kind,
        )
    }

    /// The allowance counts grammar-frame transitions. Ordinary rule/recovery
    /// calls still use their existing hard parser limits; converting their own
    /// suspendable phases is required before this becomes the stream API.
    fn advance_child(
        &mut self,
        parser: &mut Parser<'_>,
        final_input: bool,
        allowance: &mut u64,
    ) -> Option<Progress> {
        use base::continuation as lexical;
        use recovery::NestingProgress;

        enum Step<'g> {
            Complete(Attempt),
            Resume(Frame<'g>),
            Pause(Progress),
        }

        macro_rules! poll {
            ($progress:expr, $module:ident::$kind:ident, $complete:expr) => {
                match $progress {
                    $module::$kind::Complete(value) => Step::Complete(($complete)(value)),
                    $module::$kind::NeedsProcessing => Step::Pause(Progress::NeedsProcessing),
                    $module::$kind::NeedInput => Step::Pause(Progress::NeedInput),
                    $module::$kind::Limited => Step::Pause(Progress::Limited),
                }
            };
        }

        let before = *allowance;
        let step = match self.child.as_mut().expect("active delegated phase") {
            Child::Missing(child) => poll!(
                child.advance(parser, final_input, allowance),
                recovery::MissingProgress,
                |_| Attempt::Committed
            ),
            Child::Abandon(child) => {
                let progress =
                    child.advance(parser, final_input, allowance, |_, _, _, allowance| {
                        if *allowance == 0 {
                            return recovery::BoundaryProgress::NeedsProcessing;
                        }
                        *allowance -= 1;
                        recovery::BoundaryProgress::Complete(false)
                    });
                poll!(progress, recovery::AbandonProgress, |marker: Option<
                    CompletedMarker,
                >| {
                    debug_assert!(marker.is_none_or(|node| node.kind == SyntaxKind::Error));
                    Attempt::Committed
                })
            }
            Child::Nesting(child) => match child.advance(parser, final_input, allowance) {
                NestingProgress::Complete => Step::Complete(Attempt::Committed),
                NestingProgress::NeedsProcessing => Step::Pause(Progress::NeedsProcessing),
                NestingProgress::NeedInput => Step::Pause(Progress::NeedInput),
                NestingProgress::Limited => Step::Pause(Progress::Limited),
            },
            Child::MikaScan(mika, marker, depth, scan) => {
                match scan.advance(
                    parser.source(),
                    parser.cursor().end(),
                    parser.cursor().context_end(),
                    final_input,
                    allowance,
                ) {
                    LiteralProgress::Complete(end) => {
                        Step::Resume(Frame::MikaToken(*mika, *marker, *depth, end))
                    }
                    LiteralProgress::NeedInput => Step::Pause(Progress::NeedInput),
                    LiteralProgress::NeedsProcessing => Step::Pause(Progress::NeedsProcessing),
                    LiteralProgress::InvalidSource => {
                        Step::Resume(Frame::MikaToken(*mika, *marker, *depth, None))
                    }
                }
            }
            Child::Literal(scan) => {
                match scan.advance(
                    parser.source(),
                    parser.cursor().end(),
                    parser.cursor().context_end(),
                    final_input,
                    allowance,
                ) {
                    LiteralProgress::Complete(end) => Step::Resume(Frame::LiteralResult(end)),
                    LiteralProgress::NeedsProcessing => Step::Pause(Progress::NeedsProcessing),
                    LiteralProgress::NeedInput => Step::Pause(Progress::NeedInput),
                    LiteralProgress::InvalidSource => Step::Resume(Frame::LiteralResult(None)),
                }
            }
            Child::Base(child) => poll!(
                child.advance(parser, final_input, allowance),
                lexical::Progress,
                |matched| if matched {
                    Attempt::Matched
                } else {
                    Attempt::NoMatch
                }
            ),
            Child::String(child) => poll!(
                child.advance(parser, final_input, allowance),
                strings::Progress,
                core::convert::identity
            ),
            Child::Comment(child) => poll!(
                child.advance(parser, final_input, allowance),
                statements::Progress,
                core::convert::identity
            ),
            Child::Prose(child) => poll!(
                child.advance(parser, final_input, allowance),
                prose::Progress,
                core::convert::identity
            ),
            Child::Path(child) => poll!(
                child.advance(parser, final_input, allowance),
                paths::Progress,
                core::convert::identity
            ),
            Child::Mechdown(child) => poll!(
                child.advance(parser, final_input, allowance),
                mechdown::Progress,
                core::convert::identity
            ),
            Child::Number(child) => poll!(
                child.advance(parser, final_input, allowance),
                literals::Progress,
                core::convert::identity
            ),
            Child::Primitive(child) => poll!(
                child.advance(parser, final_input, allowance),
                primitives::Progress,
                core::convert::identity
            ),
            Child::Structure(child) => poll!(
                child.advance(parser, final_input, allowance),
                structure_shell::Progress,
                core::convert::identity
            ),
            Child::Precedence(child) => poll!(
                child.advance(parser, final_input, allowance),
                recursive_core::Progress,
                core::convert::identity
            ),
            Child::ModuleImport(child) => poll!(
                child.advance(parser, final_input, allowance),
                imports::Progress,
                core::convert::identity
            ),
            Child::SourceImport(child) => poll!(
                child.advance(parser, final_input, allowance),
                source_imports::Progress,
                core::convert::identity
            ),
            Child::Declaration(child) => poll!(
                child.advance(parser, final_input, allowance),
                declarations::Progress,
                core::convert::identity
            ),
            Child::Kind(child) => poll!(
                child.advance(parser, final_input, allowance),
                kinds::Progress,
                core::convert::identity
            ),
            Child::Operator(child) => poll!(
                child.advance(parser, final_input, allowance),
                operators::Progress,
                core::convert::identity
            ),
        };
        self.child_work += before - *allowance;
        match step {
            Step::Complete(result) => {
                self.child = None;
                self.result = result;
            }
            Step::Resume(frame) => {
                self.child = None;
                self.push(frame);
            }
            Step::Pause(progress) => return Some(progress),
        }
        None
    }

    pub fn advance(
        &mut self,
        parser: &mut Parser<'_>,
        input_final: bool,
        allowance: &mut u64,
    ) -> Progress {
        self.definition_poll = self.definition_poll.saturating_add(1);
        while self.has_phase()
            || parser.state.resource_found.is_some()
            || parser.state.tree_cache.pending()
        {
            if input_final && parser.state.resource_found.is_some() {
                let before = *allowance;
                let complete = parser.advance_resource_found(allowance);
                self.child_work += before - *allowance;
                if !complete {
                    return Progress::NeedsProcessing;
                }
                if !self.has_phase() {
                    break;
                }
            }
            if !input_final && parser.is_halted() {
                return Progress::Limited;
            }
            if parser.state.tree_cache.pending() {
                let before = *allowance;
                let complete = parser.advance_tree_cache(allowance);
                self.child_work += before - *allowance;
                if !complete {
                    return Progress::NeedsProcessing;
                }
                if !self.has_phase() {
                    break;
                }
            }
            let final_input = input_final || !parser.state.cursor_frontier;
            if *allowance == 0 {
                return Progress::NeedsProcessing;
            }
            if self.child.is_some() {
                if let Some(progress) = self.advance_child(parser, final_input, allowance) {
                    return progress;
                }
                continue;
            }
            if !matches!(
                self.frames.last(),
                Some(Frame::FenceScan(..) | Frame::FenceChild(_))
            ) {
                *allowance -= 1;
                self.steps += 1;
            }
            match self.frames.pop().expect("pending grammar phase") {
                Frame::RootResult => {
                    if !self.result.accepted() && !parser.is_halted() {
                        let marker = parser.start();
                        let depth = parser.state.rules.len();
                        parser.state.rules.push_canonical(rules::PARSE);
                        self.push(Frame::RootComplete(marker, depth));
                        self.delegate(Child::Abandon(recovery::AbandonContinuation::new(
                            rules::PARSE,
                            "syntax/invalid-document",
                            "source does not form a canonical document",
                        )));
                    }
                }
                Frame::RootComplete(marker, depth) => {
                    parser.state.rules.truncate(depth);
                    marker.complete_with_flags(
                        parser,
                        SyntaxKind::Document,
                        NodeFlags::REPARSE_ROOT,
                    );
                }
                Frame::Header(frame, at, end, mut prefix) => {
                    let prefixes = crate::document::CodeFenceInfo::MECH_PREFIXES;
                    let matched = prefixes
                        .iter()
                        .any(|candidate| prefix.starts_with(candidate));
                    let impossible = !prefixes
                        .iter()
                        .any(|candidate| candidate.starts_with(prefix.as_str()));
                    if matched || impossible || at >= end {
                        self.push(Frame::Sequence(frame));
                        self.push(if matched {
                            Frame::FenceBody
                        } else {
                            Frame::Expression(&frame.items[frame.index])
                        });
                    } else {
                        let scalar = parser
                            .source()
                            .scalar_at(at.to_usize())
                            .expect("header scalar");
                        let next = at + TextSize(scalar.len() as u32);
                        if scalar == "{" {
                            self.push(Frame::Sequence(frame));
                            self.push(Frame::Expression(&frame.items[frame.index]));
                        } else {
                            if !prefix.is_empty()
                                || !scalar.chars().next().expect("scalar").is_whitespace()
                            {
                                prefix.push_str(scalar);
                            }
                            self.push(Frame::Header(frame, next, end, prefix));
                        }
                    }
                }
                Frame::NestingResult(specification, marker, depth) => {
                    let abandon = marker.is_some() && !parser.is_eof() && !parser.is_halted();
                    self.push(Frame::NestingComplete(specification, marker, depth));
                    if abandon {
                        self.delegate(Child::Abandon(recovery::AbandonContinuation::new(
                            specification.rule,
                            "syntax/unexpected-document-source",
                            "source exceeds the canonical document nesting limit",
                        )));
                    }
                }
                Frame::NestingComplete(specification, marker, depth) => {
                    if let Some(marker) = marker {
                        marker.complete_with_flags(
                            parser,
                            specification.kind.expect("root node kind"),
                            NodeFlags::REPARSE_ROOT,
                        );
                    }
                    parser.state.rules.truncate(depth);
                    self.result = Attempt::Committed;
                }
                Frame::MikaStart(triples, index) => {
                    if index < triples.len() {
                        self.push(Frame::MikaPart(Mika {
                            triples,
                            index,
                            part: 0,
                            checkpoint: parser.checkpoint(),
                        }));
                    } else {
                        self.result = Attempt::NoMatch;
                    }
                }
                Frame::MikaPart(mika) => {
                    let (left, nose, right) = mika.triples[mika.index];
                    let (rule, literal) = [
                        (rules::MIKA_EYE_LEFT, left),
                        (rules::MIKA_NOSE, nose),
                        (rules::MIKA_EYE_RIGHT, right),
                    ][mika.part];
                    let depth = parser.state.rules.len();
                    parser.state.rules.push_canonical(rule);
                    let node = parser.start();
                    if let Some(scan) = LiteralScan::new(
                        literal,
                        parser.offset(),
                        (!parser.state.context_frontier).then_some(parser.cursor().context_end()),
                    ) {
                        self.delegate(Child::MikaScan(mika, node, depth, scan));
                    } else {
                        self.push(Frame::MikaToken(mika, node, depth, None));
                    }
                }
                Frame::MikaToken(mut mika, node, depth, end) => {
                    let matched = end
                        .and_then(|end| {
                            parser.bump_bytes_token((end - parser.offset()).0, SyntaxKind::Text)
                        })
                        .is_some();
                    if matched {
                        node.complete(
                            parser,
                            [
                                SyntaxKind::MikaEyeLeft,
                                SyntaxKind::MikaNose,
                                SyntaxKind::MikaEyeRight,
                            ][mika.part],
                        );
                    } else if !parser.state.resource_finalizing {
                        node.abandon(parser);
                    }
                    parser.state.rules.truncate(depth);
                    if matched {
                        mika.part += 1;
                        if mika.part == 3 {
                            self.result = Attempt::Matched;
                        } else {
                            self.push(Frame::MikaPart(mika));
                        }
                    } else {
                        parser.rewind(mika.checkpoint);
                        self.push(Frame::MikaStart(mika.triples, mika.index + 1));
                    }
                }
                Frame::LiteralResult(end) => {
                    self.result = end
                        .and_then(|end| {
                            parser.bump_bytes_token((end - parser.offset()).0, SyntaxKind::Text)
                        })
                        .map_or(Attempt::NoMatch, |_| Attempt::Matched);
                    if parser.is_halted() {
                        self.result = Attempt::Committed;
                    }
                }
                Frame::CallRule(rule) => {
                    if let Some(specification) = document_rule(rule) {
                        if specification.rule == rules::EVAL_INLINE_MECH_CODE
                            && !final_input
                            && parser.cursor().starts_with("{")
                            && parser.cursor().byte_at(1).is_none()
                        {
                            self.push(Frame::CallRule(rule));
                            return Progress::NeedInput;
                        }
                        self.enter_rule(parser, specification, final_input);
                    } else if recursive_core::continuation_supports(rule) {
                        self.delegate(Child::Precedence(recursive_core::Continuation::new(rule)));
                    } else if imports::supports(rule) {
                        self.delegate(Child::ModuleImport(imports::Continuation::new(rule)));
                    } else if source_imports::supports(rule) {
                        self.delegate(Child::SourceImport(source_imports::Continuation::new(rule)));
                    } else if declarations::supports(rule) {
                        self.delegate(Child::Declaration(declarations::Continuation::new(rule)));
                    } else if structure_shell::supports(rule) {
                        self.delegate(Child::Structure(structure_shell::Continuation::new(rule)));
                    } else if primitives::supports(rule) {
                        self.delegate(Child::Primitive(primitives::Continuation::new(rule)));
                    } else if literals::supports(rule) {
                        self.delegate(Child::Number(literals::Continuation::new(rule)));
                    } else if mechdown::supports(rule) {
                        self.delegate(Child::Mechdown(mechdown::Continuation::new(rule)));
                    } else if paths::supports(rule) {
                        self.delegate(Child::Path(paths::Continuation::new(rule)));
                    } else if kinds::supports(rule) {
                        self.delegate(Child::Kind(kinds::Continuation::new(rule)));
                    } else if operators::supports(rule) {
                        self.delegate(Child::Operator(operators::Continuation::new(rule)));
                    } else if rule == rules::PARAGRAPH_TEXT {
                        self.delegate(Child::Prose(prose::Continuation::new(rule)));
                    } else if statements::supports(rule) {
                        self.delegate(Child::Comment(statements::Continuation::new(rule)));
                    } else if strings::supports(rule) {
                        self.delegate(Child::String(strings::Continuation::new(rule)));
                    } else {
                        self.delegate(Child::Base(base::continuation::Continuation::new(rule)));
                    }
                }
                Frame::RuleExit(frame) => {
                    if parser.is_halted() {
                        self.result = Attempt::Committed;
                    }
                    let abandon = frame.specification.rule == rules::PARSE
                        && self.result.accepted()
                        && !parser.is_eof();
                    self.push(Frame::RuleComplete(frame));
                    if abandon {
                        self.delegate(Child::Abandon(recovery::AbandonContinuation::new(
                            rules::PARSE,
                            "syntax/unexpected-document-source",
                            "unexpected source after the canonical document",
                        )));
                    }
                }
                Frame::RuleComplete(frame) => {
                    if let Some(marker) = frame.marker {
                        if self.result == Attempt::NoMatch {
                            marker.abandon(parser);
                        } else {
                            let flags = if frame.specification.root {
                                NodeFlags::REPARSE_ROOT
                            } else {
                                NodeFlags::NONE
                            };
                            marker.complete_with_flags(
                                parser,
                                frame.specification.kind.expect("document rule node kind"),
                                flags,
                            );
                        }
                    }
                    parser.state.rules.truncate(frame.checkpoint.rule_depth);
                    parser.pop_nesting();
                    if self.result == Attempt::NoMatch {
                        parser.rewind(frame.checkpoint);
                    }
                    self.state = frame.outer;
                }
                Frame::NamedRuleResult(rule, start) => {
                    if parser.is_halted() {
                        self.result = Attempt::Committed;
                    }
                    if rule == rules::CODEBLOCK_SIGIL && self.result.accepted() {
                        self.state.codeblock_delimiter = parser
                            .source()
                            .text(crate::document::TextRange::new(start, parser.offset()))
                            .ok()
                            .and_then(|text| match text.as_str() {
                                "```" => Some(rules::GRAVE_CODEBLOCK_SIGIL),
                                "~~~" => Some(rules::TILDE_CODEBLOCK_SIGIL),
                                _ => None,
                            });
                    }
                }
                Frame::CommentProbe(expression, checkpoint) => {
                    if !parser.cursor().starts_with("--") {
                        if !final_input
                            && parser.cursor().starts_with("-")
                            && parser.cursor().byte_at(1).is_none()
                        {
                            self.push(Frame::CommentProbe(expression, checkpoint));
                            return Progress::NeedInput;
                        }
                        self.comment_selected(parser, expression, checkpoint, false);
                    } else {
                        match parser.cursor().byte_at(2) {
                            None if !final_input => {
                                self.push(Frame::CommentProbe(expression, checkpoint));
                                return Progress::NeedInput;
                            }
                            None | Some(b' ' | b'\t' | b'\r' | b'\n') => {
                                self.comment_selected(parser, expression, checkpoint, true)
                            }
                            _ => {
                                let previous = parser.replace_consuming_recovery(false);
                                self.push(Frame::CommentExpression(
                                    expression, checkpoint, previous,
                                ));
                                self.push(Frame::CallRule(rules::EXPRESSION));
                            }
                        }
                    }
                }
                Frame::CommentExpression(expression, checkpoint, previous) => {
                    if self.result == Attempt::Committed {
                        self.push(Frame::CommentRecoveryCheck(
                            expression,
                            checkpoint,
                            checkpoint.events(),
                            previous,
                        ));
                    } else if self.result == Attempt::Matched {
                        self.push(Frame::CommentTerminal(expression, checkpoint, previous));
                        self.push(Frame::CallRule(rules::CODE_TERMINAL));
                    } else {
                        parser.replace_consuming_recovery(previous);
                        self.comment_selected(parser, expression, checkpoint, true);
                    }
                }
                Frame::CommentRecoveryCheck(expression, checkpoint, index, previous) => {
                    // One retained event per metered transition; a suspended probe
                    // keeps source-consuming recovery disabled until selection.
                    if let Some(event) = parser.state.events.get(index) {
                        if matches!(event, Event::Token { range, flags, .. }
                            if !range.is_empty() && flags.contains(TokenFlags::ERROR))
                        {
                            parser.replace_consuming_recovery(previous);
                            self.comment_selected(parser, expression, checkpoint, true);
                        } else {
                            self.push(Frame::CommentRecoveryCheck(
                                expression,
                                checkpoint,
                                index + 1,
                                previous,
                            ));
                        }
                    } else {
                        self.push(Frame::CommentTerminal(expression, checkpoint, previous));
                        self.push(Frame::CallRule(rules::CODE_TERMINAL));
                    }
                }
                Frame::CommentTerminal(expression, checkpoint, previous) => {
                    parser.replace_consuming_recovery(previous);
                    self.comment_selected(
                        parser,
                        expression,
                        checkpoint,
                        self.result != Attempt::Matched,
                    )
                }
                Frame::LeadingComment => {
                    if self.result.accepted() {
                        self.push(Frame::CallRule(rules::COMMENT));
                    }
                }
                Frame::FsmCommentProbe(expression, checkpoint) => {
                    if !final_input
                        && (parser.cursor().byte_at(0).is_none()
                            || (parser.cursor().starts_with("-")
                                && parser.cursor().byte_at(1).is_none())
                            || (parser.cursor().starts_with("--")
                                && parser.cursor().byte_at(2).is_none()))
                    {
                        self.push(Frame::FsmCommentProbe(expression, checkpoint));
                        return Progress::NeedInput;
                    }
                    if !parser.cursor().starts_with("--") {
                        self.push(Frame::Expression(expression));
                    } else {
                        let previous = parser.replace_consuming_recovery(false);
                        self.push(Frame::FsmCommentExpression(
                            expression, checkpoint, self.state, previous,
                        ));
                        self.push(Frame::Expression(&FSM_EXPRESSION_ARMS));
                    }
                }
                Frame::FsmCommentExpression(expression, checkpoint, initial, previous) => {
                    let clean_expression = self.result == Attempt::Matched
                        && parser.state.diagnostics.len() == checkpoint.diagnostics();
                    parser.replace_consuming_recovery(previous);
                    parser.rewind(checkpoint);
                    self.state = initial;
                    self.push(Frame::Expression(if clean_expression {
                        expression
                    } else {
                        &FSM_COMMENT_ARM
                    }));
                }
                Frame::Expression(expression) => {
                    self.expression(parser, expression, input_final, *allowance)
                }
                Frame::Builtin(name) => match name {
                    "eof" if parser.is_eof() && !final_input => {
                        self.push(Frame::Builtin(name));
                        return Progress::NeedInput;
                    }
                    "eof" => {
                        self.result = if parser.is_eof() {
                            Attempt::Matched
                        } else {
                            Attempt::NoMatch
                        }
                    }
                    "matching-codeblock-sigil" => {
                        if let Some(rule) = self.state.codeblock_delimiter {
                            self.push(Frame::CallRule(rule));
                        } else {
                            self.result = Attempt::NoMatch;
                        }
                    }
                    _ => self.result = Attempt::NoMatch,
                },
                Frame::FenceBody => {
                    let delimiter = match self.state.codeblock_delimiter {
                        Some(rule) if rule == rules::GRAVE_CODEBLOCK_SIGIL => "```",
                        Some(rule) if rule == rules::TILDE_CODEBLOCK_SIGIL => "~~~",
                        _ => unreachable!("fence body requires an opening delimiter"),
                    };
                    let scanner = DelimiterScan::new(
                        delimiter,
                        parser.offset(),
                        (!parser.state.cursor_frontier).then_some(parser.cursor().end()),
                    )
                    .expect("fence delimiter");
                    let mut child =
                        Self::for_rule(document_rule(rules::MECH_CODE).expect("Mech body rule"));
                    child.frames.insert(0, Frame::FenceResult);
                    self.push(Frame::FenceScan(Box::new(Fence {
                        scan: scanner,
                        safe_end: parser.offset(),
                        sealed: false,
                        child: Box::new(child),
                    })));
                }
                Frame::FenceScan(mut fence) => {
                    if parser.is_halted() {
                        fence.sealed = true;
                        fence.safe_end = fence.safe_end.max(parser.offset());
                        self.push(Frame::FenceChild(fence));
                        continue;
                    }
                    let before = *allowance;
                    let progress = fence.scan.advance(
                        parser.source(),
                        parser.cursor().end(),
                        final_input,
                        allowance,
                    );
                    self.child_work += before - *allowance;
                    match progress {
                        DelimiterProgress::Grapheme(range) => {
                            self.push(Frame::FenceAdvance(fence, range))
                        }
                        DelimiterProgress::Found(end) | DelimiterProgress::End(end) => {
                            fence.safe_end = end;
                            fence.sealed = true;
                            self.push(Frame::FenceChild(fence));
                        }
                        DelimiterProgress::NeedsProcessing => {
                            self.push(Frame::FenceScan(fence));
                            return Progress::NeedsProcessing;
                        }
                        DelimiterProgress::NeedInput => {
                            self.push(Frame::FenceScan(fence));
                            return Progress::NeedInput;
                        }
                        DelimiterProgress::InvalidSource => unreachable!("valid fence scan input"),
                    }
                }
                Frame::FenceAdvance(mut fence, range) => {
                    let _ = parser.charge();
                    fence.safe_end = range.end;
                    self.push(Frame::FenceChild(fence));
                }
                Frame::FenceChild(mut fence) => {
                    if parser.is_halted() && input_final {
                        fence.sealed = true;
                    }
                    let outer = parser.enter_cursor_scope(fence.safe_end);
                    // This scope is restored before every yield. Its known-safe
                    // body frontier can grow; only the delimiter declares EOF.
                    parser.state.cursor_frontier = !fence.sealed;
                    parser.state.context_frontier = !fence.sealed;
                    let before = *allowance;
                    let progress = fence.child.advance(parser, fence.sealed, allowance);
                    self.child_work += before - *allowance;
                    parser.leave_cursor_scope(outer);
                    match progress {
                        Progress::Complete(result) => self.result = result,
                        Progress::NeedInput => {
                            self.push(Frame::FenceScan(fence));
                        }
                        Progress::NeedsProcessing => {
                            self.push(Frame::FenceChild(fence));
                            return Progress::NeedsProcessing;
                        }
                        Progress::Limited => {
                            self.push(Frame::FenceChild(fence));
                            if !input_final {
                                return Progress::Limited;
                            }
                        }
                    }
                }
                Frame::FenceResult => {
                    if !final_input && parser.is_eof() && !parser.is_halted() {
                        self.push(Frame::FenceResult);
                        return Progress::NeedInput;
                    }
                    if parser.is_halted() {
                        self.result = Attempt::Committed;
                    } else if self.result == Attempt::NoMatch {
                        let body = parser.start();
                        self.push(Frame::FenceFallback(body));
                        self.push(Frame::CallRule(rules::WHITESPACE0));
                    } else if !parser.is_eof() {
                        self.delegate(Child::Abandon(recovery::AbandonContinuation::new(
                            rules::MECH_CODE,
                            "syntax/unexpected-fenced-mech-source",
                            "unexpected source after executable fence code",
                        )));
                    }
                }
                Frame::FenceFallback(body) => {
                    if !final_input && parser.is_eof() && !parser.is_halted() {
                        self.push(Frame::FenceFallback(body));
                        return Progress::NeedInput;
                    }
                    self.push(Frame::FenceComplete(body));
                    if parser.is_eof() {
                        self.result = Attempt::Matched;
                    } else {
                        self.delegate(Child::Abandon(recovery::AbandonContinuation::new(
                            rules::MECH_CODE,
                            "syntax/invalid-fenced-mech",
                            "expected canonical Mech code in the executable fence",
                        )));
                    }
                }
                Frame::FenceComplete(body) => {
                    body.complete(parser, SyntaxKind::MechCode);
                }
                Frame::Sequence(mut frame) => {
                    if self.function_period.is_some()
                        && parser.current_rule() == Some(rules::FUNCTION_DEFINE_STATEMENTS)
                        && matches!(frame.items[frame.index], GrammarExpression::Rule(rules::PERIOD))
                    {
                        let period = self.function_period.take().expect("shared function period");
                        if self.result == Attempt::NoMatch && !parser.is_halted() {
                            parser.rewind(period.end);
                            self.result = Self::aggregate(period.committed);
                            continue;
                        }
                    }
                    let item = &frame.items[frame.index];
                    match self.result {
                        Attempt::Matched => {
                            if matches!(item, GrammarExpression::Rule(rule) if *rule == rules::CODEBLOCK_SIGIL || *rule == rules::MIKA_SECTION_OPEN)
                                || frame.inline && frame.index == 1
                            {
                                frame.distinctive = true;
                            }
                        }
                        Attempt::Committed => frame.committed = true,
                        Attempt::NoMatch
                            if matches!(
                                item,
                                GrammarExpression::Builtin("matching-codeblock-sigil")
                            ) && self.state.codeblock_delimiter.is_some() =>
                        {
                            let token = match self.state.codeblock_delimiter {
                                Some(rule) if rule == rules::GRAVE_CODEBLOCK_SIGIL => {
                                    SyntaxKind::GraveCodeBlockSigil
                                }
                                Some(rule) if rule == rules::TILDE_CODEBLOCK_SIGIL => {
                                    SyntaxKind::TildeCodeBlockSigil
                                }
                                _ => unreachable!("closed codeblock delimiter state"),
                            };
                            self.push(Frame::Sequence(frame));
                            self.delegate(Child::Missing(recovery::MissingContinuation::new(
                                "syntax/missing-codeblock-sigil",
                                "expected a closing codeblock delimiter matching the opener",
                                ExpectedSyntax::Token(token),
                                Some(token),
                            )));
                            continue;
                        }
                        Attempt::NoMatch
                            if frame.distinctive && required_sequence_item(item).is_some() =>
                        {
                            self.push(Frame::Sequence(frame));
                            self.delegate(Child::Missing(
                                required_sequence_item(item).expect("required item"),
                            ));
                            continue;
                        }
                        Attempt::NoMatch if frame.committed || frame.distinctive => {
                            self.result = Attempt::Committed;
                            continue;
                        }
                        Attempt::NoMatch => {
                            parser.rewind(frame.checkpoint);
                            self.state = frame.initial;
                            continue;
                        }
                    }
                    frame.index += 1;
                    if frame.index == frame.items.len() {
                        self.result = Self::aggregate(frame.committed);
                    } else {
                        self.sequence(parser, frame);
                    }
                }
                Frame::Choice(mut frame) => {
                    if parser.is_halted() {
                        self.result = Attempt::Committed;
                    } else if !self.result.accepted() {
                        parser.rewind(frame.checkpoint);
                        self.state = frame.initial;
                        frame.index += 1;
                        if let Some(item) = frame.items.get(frame.index) {
                            self.push(Frame::Choice(frame));
                            self.push(Frame::Expression(item));
                        }
                    }
                }
                Frame::BestChoice(mut frame, mut selected, mut definition) => {
                    let halted = parser.is_halted();
                    let stop = self.result == Attempt::Committed && selected.is_none();
                    let mut winner = false;
                    if !halted && self.result == Attempt::Matched {
                        let consumed = (parser.offset() - frame.checkpoint.cursor.offset).0;
                        if selected.is_none_or(|(_, old)| consumed > old) {
                            selected = Some((frame.index, consumed));
                            winner = true;
                        }
                    }
                    if let Some(recording) = definition.take() {
                        definition = recording.observe(
                            parser,
                            self.definition_position(input_final, *allowance),
                            winner,
                        );
                    }
                    if halted {
                        self.result = Attempt::Committed;
                        continue;
                    }
                    if stop {
                        continue;
                    }
                    frame.index += 1;
                    parser.rewind(frame.checkpoint);
                    self.state = frame.initial;
                    if let Some(item) = frame.items.get(frame.index) {
                        if definition.is_none() {
                            definition = self.record_structural_choice(
                                parser,
                                item,
                                input_final,
                                *allowance,
                            );
                        }
                        self.push(Frame::BestChoice(frame, selected, definition));
                        self.push(Frame::Expression(item));
                    } else if let Some((index, _)) = selected {
                        if let Some((steps, child_work)) = definition.and_then(|recording| {
                            recording
                                .apply(parser, self.definition_position(input_final, *allowance))
                        }) {
                            *allowance -= steps + child_work;
                            self.steps += steps;
                            self.child_work += child_work;
                            self.result = Attempt::Matched;
                        } else {
                            self.push(Frame::Expression(&frame.items[index]));
                        }
                    } else {
                        self.result = Attempt::NoMatch;
                    }
                }
                Frame::Optional(checkpoint, initial) => {
                    if self.result == Attempt::NoMatch {
                        parser.rewind(checkpoint);
                        self.state = initial;
                        self.result = Attempt::Matched;
                    }
                }
                Frame::Lookahead(checkpoint, initial, negate, previous) => {
                    parser.replace_consuming_recovery(previous);
                    parser.rewind(checkpoint);
                    self.state = initial;
                    self.result = if (self.result == Attempt::Matched) != negate {
                        Attempt::Matched
                    } else {
                        Attempt::NoMatch
                    };
                }
                Frame::Repetition(mut frame) => {
                    let no_progress = parser.offset() == frame.checkpoint.cursor.offset;
                    if !self.result.accepted()
                        || no_progress && (!frame.require_one || frame.count > 0)
                    {
                        parser.rewind(frame.checkpoint);
                        self.state = frame.initial;
                        self.result = if frame.require_one && frame.count == 0 {
                            Attempt::NoMatch
                        } else {
                            Self::aggregate(frame.committed)
                        };
                    } else {
                        frame.count = frame.count.saturating_add(1);
                        frame.committed |= self.result == Attempt::Committed;
                        if no_progress || parser.is_halted() {
                            self.result = Self::aggregate(frame.committed);
                        } else {
                            self.repeat(parser, frame);
                        }
                    }
                }
                Frame::FirstSeparated(separator, item, statement_start) => {
                    if self.result.accepted() {
                        self.separated(
                            parser,
                            Separated {
                                separator,
                                item,
                                committed: self.result == Attempt::Committed,
                                checkpoint: parser.checkpoint(),
                                initial: self.state,
                                statement_start,
                                function_period: None,
                            },
                        );
                    } else {
                        self.result = Attempt::NoMatch;
                    }
                }
                Frame::Separator(mut frame) => {
                    if self.result.accepted()
                        && !frame.function_period.as_ref().is_some_and(|period| {
                            period.end == frame.checkpoint && dedented_after_match(parser, period)
                        })
                    {
                        frame.statement_start = parser.offset();
                        let item = frame.item;
                        self.push(Frame::SeparatedItem(
                            frame,
                            self.result == Attempt::Committed,
                        ));
                        self.push(Frame::Expression(item));
                    } else {
                        parser.rewind(frame.checkpoint);
                        self.state = frame.initial;
                        self.finish_separated(frame);
                    }
                }
                Frame::SeparatedItem(mut frame, separator_committed) => {
                    if !self.result.accepted() {
                        parser.rewind(frame.checkpoint);
                        self.state = frame.initial;
                        self.finish_separated(frame);
                    } else {
                        frame.committed |= separator_committed || self.result == Attempt::Committed;
                        if parser.offset() == frame.checkpoint.cursor.offset || parser.is_halted() {
                            self.finish_separated(frame);
                        } else {
                            self.separated(parser, frame);
                        }
                    }
                }
            }
        }
        Progress::Complete(self.result)
    }

    fn expression(
        &mut self,
        parser: &mut Parser<'_>,
        expression: &'g GrammarExpression,
        input_final: bool,
        allowance: u64,
    ) {
        if parser.is_halted() {
            self.result = Attempt::Committed;
            return;
        }
        match expression {
            GrammarExpression::Rule(rule) => {
                if *rule == rules::MIKA_SECTION_CLOSE && !cfg!(feature = "mika") {
                    self.result = Attempt::NoMatch;
                    return;
                }
                self.push(Frame::NamedRuleResult(*rule, parser.offset()));
                self.push(Frame::CallRule(*rule));
            }

            GrammarExpression::Builtin(name) => self.push(Frame::Builtin(name)),
            GrammarExpression::Literal(literal) => {
                if let Some(scan) = LiteralScan::new(
                    literal,
                    parser.offset(),
                    (!parser.state.context_frontier).then_some(parser.cursor().context_end()),
                ) {
                    self.delegate(Child::Literal(scan));
                } else {
                    self.result = Attempt::NoMatch;
                }
            }
            GrammarExpression::MikaExpressionTriples(triples) => {
                self.push(Frame::MikaStart(triples, 0))
            }
            GrammarExpression::Empty => self.result = Attempt::Matched,
            GrammarExpression::Sequence(items) => {
                if items.is_empty() {
                    self.result = Attempt::Matched;
                    return;
                }
                let inline = matches!((items.first(), items.get(1)), (Some(GrammarExpression::Rule(left)), Some(GrammarExpression::Rule(right)))
                    if *left == rules::LEFT_BRACE && *right == rules::LEFT_BRACE);
                self.sequence(
                    parser,
                    Sequence {
                        items,
                        index: 0,
                        checkpoint: parser.checkpoint(),
                        initial: self.state,
                        committed: false,
                        distinctive: false,
                        inline,
                    },
                );
            }
            GrammarExpression::Choice(items) | GrammarExpression::BestChoice(items) => {
                let best = matches!(expression, GrammarExpression::BestChoice(_));
                let items = match items {
                    [_, _, plain]
                        if !best
                            && skip_plain_subtitle(
                                parser,
                                plain,
                                input_final || !parser.state.cursor_frontier,
                            ) =>
                    {
                        &items[..2]
                    }
                    _ => items,
                };
                if items.is_empty() {
                    self.result = Attempt::NoMatch;
                    return;
                }
                let frame = Choice {
                    items,
                    index: 0,
                    checkpoint: parser.checkpoint(),
                    initial: self.state,
                };
                if best {
                    parser.rewind(frame.checkpoint);
                    let definition =
                        self.record_structural_choice(parser, &items[0], input_final, allowance);
                    self.push(Frame::BestChoice(frame, None, definition));
                } else {
                    self.push(Frame::Choice(frame));
                }
                self.push(Frame::Expression(&items[0]));
            }
            GrammarExpression::Optional(item) => {
                self.push(Frame::Optional(parser.checkpoint(), self.state));
                self.push(Frame::Expression(item));
            }
            GrammarExpression::Peek(item) | GrammarExpression::Not(item) => {
                // Predicates select an owner from clean syntax. Recovery inside
                // a rejected probe must not consume source or its recovery budget.
                let previous = parser.replace_consuming_recovery(false);
                self.push(Frame::Lookahead(
                    parser.checkpoint(),
                    self.state,
                    matches!(expression, GrammarExpression::Not(_)),
                    previous,
                ));
                self.push(Frame::Expression(item));
            }
            GrammarExpression::ZeroOrMore(item) | GrammarExpression::OneOrMore(item) => {
                self.repeat(
                    parser,
                    Repetition {
                        item,
                        require_one: matches!(expression, GrammarExpression::OneOrMore(_)),
                        count: 0,
                        committed: false,
                        checkpoint: parser.checkpoint(),
                        initial: self.state,
                    },
                );
            }
            GrammarExpression::Separated { separator, item } => {
                self.push(Frame::FirstSeparated(separator, item, parser.offset()));
                self.push(Frame::Expression(item));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::document::parser::LexicalMode;
    use crate::document::{DocumentId, IdGenerator, ParseConfig, Revision, TextSize, TextSnapshot};

    #[cfg(any(feature = "base", feature = "full"))]
    use crate::document::parser::canonical::continuation_test_support::assert_partitions;
    use crate::document::parser::canonical::continuation_test_support::{
        TestContinuation, TestProgress,
    };
    impl TestContinuation for Continuation<'static> {
        fn new(rule: RuleId) -> Self {
            Self::for_rule(
                DOCUMENT_RULES
                    .iter()
                    .find(|spec| spec.rule == rule)
                    .unwrap(),
            )
        }
        fn work(&self) -> u64 {
            self.steps + self.child_work
        }
        fn advance(
            &mut self,
            parser: &mut Parser<'_>,
            final_input: bool,
            allowance: &mut u64,
        ) -> TestProgress {
            match self.advance(parser, final_input, allowance) {
                Progress::Complete(result) => TestProgress::Complete(result),
                Progress::NeedInput => TestProgress::NeedInput,
                Progress::NeedsProcessing => TestProgress::NeedsProcessing,
                Progress::Limited => TestProgress::Limited,
            }
        }
    }
    #[test]
    #[cfg(any(feature = "base", feature = "full"))]
    fn document_rules_preserve_all_open_input_cuts() {
        assert_partitions::<Continuation>(&[
            (rules::PARSE, "hello world\n"),
            (rules::PARSE, "x := [1,2]\ny := x + 3\n"),
            (rules::PARSE, "```mech\nx := 1\n```\n"),
            (rules::PARSE, "~~~text\nhello\n~~~\n"),
            (rules::PARSE, "Heading\n=======\ntext {x + 1}\n"),
            (rules::PARSE, "```mech\nx := [1,\n"),
            (rules::MECH_CODE_ALT, "-- comment\n"),
            (rules::MECH_CODE_ALT, "--x + 2\n"),
            (rules::EVAL_INLINE_MECH_CODE, "{x + 1}"),
            (rules::EVAL_INLINE_MECH_CODE, "{x +}"),
            (rules::PARSE, "╭◉╮\n(◉ ◯ ◉)\n"),
        ]);
    }

    #[test]
    fn fsm_comment_selection_preserves_unicode_cuts_and_resource_limits() {
        crate::document::parser::canonical::continuation_test_support::assert_partitions::<
            Continuation,
        >(&[
            (rules::FSM_ARM, "-- comment\n"),
            (rules::FSM_ARM, "--é💡 comment\r\n"),
            (rules::FSM_ARM, "--n -> :Done(n)\n"),
            (rules::FSM_ARM, "-- n -> :Done(n)\n"),
            (rules::FSM_ARM, "--n | true -> :Done(n)\r\n"),
        ]);
    }

    fn run(
        expression: &GrammarExpression,
        text: &str,
        fuel: u64,
        step: bool,
    ) -> (
        Attempt,
        TextSize,
        alloc::string::String,
        alloc::string::String,
        crate::document::ParseStats,
    ) {
        let source = TextSnapshot::new(DocumentId(826), Revision(0), text).unwrap();
        let mut ids = IdGenerator::new();
        let mut config = ParseConfig::default();
        config.limits.fuel = fuel;
        let mut parser = Parser::new(
            &source,
            LexicalMode::CanonicalSourceFragment,
            config,
            &mut ids,
        );
        let root = parser.start();
        let mut continuation = Continuation::new(expression, GrammarState::default());
        let result = loop {
            let before = continuation.steps + continuation.child_work;
            let mut allowance = if step { 1 } else { u64::MAX };
            let result = continuation.advance(&mut parser, true, &mut allowance);
            if step {
                assert!(continuation.steps + continuation.child_work - before <= 1);
            }
            assert!(
                continuation.steps < 10_000,
                "continuation did not make bounded progress"
            );
            match result {
                Progress::Complete(result) => break result,
                Progress::NeedInput | Progress::Limited => {
                    panic!("finite document input must drain")
                }
                Progress::NeedsProcessing => {
                    let state = parser.suspend();
                    parser = Parser::resume(&source, state, &mut ids);
                }
            }
        };
        let consumed = parser.offset();
        root.complete(&mut parser, SyntaxKind::Document);
        let output = parser.finish();
        assert!(continuation.peak_frames < 32);
        (
            result,
            consumed,
            alloc::format!("{:?}", output.events),
            alloc::format!(
                "{:?}",
                output
                    .diagnostics
                    .iter()
                    .map(|pending| &pending.diagnostic)
                    .collect::<Vec<_>>()
            ),
            output.stats,
        )
    }

    #[test]
    #[cfg(any(feature = "base", feature = "full"))]
    fn all_document_rule_phases_survive_one_transition_resumes() {
        let table = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../docs/design/grammar-audit/document-certification.tsv"
        ));
        let mut count = 0;
        for row in table.lines().skip(1) {
            let fields: Vec<_> = row.split('\t').collect();
            let text: alloc::string::String = serde_json::from_str(fields[1]).unwrap();
            let rule = crate::document::parser::canonical_rule_id(fields[0]).unwrap();
            let specification = DOCUMENT_RULES
                .iter()
                .find(|spec| spec.rule == rule)
                .unwrap();
            let mut baseline = None;
            for step in [false, true] {
                let source =
                    TextSnapshot::new(DocumentId(826), Revision(0), text.as_str()).unwrap();
                let mut ids = IdGenerator::new();
                let mut parser = Parser::new(
                    &source,
                    LexicalMode::CanonicalSourceFragment,
                    ParseConfig::default(),
                    &mut ids,
                );
                let wrapper = parser.start();
                let mut continuation = Continuation::for_rule(specification);
                let result = loop {
                    let before = continuation.steps + continuation.child_work;
                    let mut allowance = if step { 1 } else { u64::MAX };
                    let result = continuation.advance(&mut parser, true, &mut allowance);
                    if step {
                        assert!(continuation.steps + continuation.child_work - before <= 1);
                    }
                    assert!(
                        continuation.steps < 100_000,
                        "{} failed to progress",
                        fields[0]
                    );
                    match result {
                        Progress::Complete(result) => break result,
                        Progress::NeedInput | Progress::Limited => {
                            panic!("finite document input must drain")
                        }
                        Progress::NeedsProcessing => {
                            let state = parser.suspend();
                            parser = Parser::resume(&source, state, &mut ids);
                        }
                    }
                };
                assert_eq!(result, Attempt::Matched, "{}", fields[0]);
                assert_eq!(parser.offset(), source.byte_len(), "{}", fields[0]);
                assert_eq!(parser.state.rules.len(), 0);
                wrapper.complete(&mut parser, SyntaxKind::Document);
                let output = parser.finish();
                let observed = (alloc::format!("{:?}", output.events), output.stats);
                assert!(output.diagnostics.is_empty(), "{}", fields[0]);
                if let Some(baseline) = &baseline {
                    assert_eq!(&observed, baseline, "{}", fields[0]);
                } else {
                    baseline = Some(observed);
                }
            }
            count += 1;
        }
        assert_eq!(count, 113);
    }

    #[test]
    fn scheduling_yields_preserve_alternatives_repetition_and_resource_recovery() {
        const A: GrammarExpression = GrammarExpression::Literal("a");
        const AB: GrammarExpression = GrammarExpression::Literal("ab");
        const COMMA: GrammarExpression = GrammarExpression::Literal(",");
        const EMPTY: GrammarExpression = GrammarExpression::Empty;
        let cases = [
            (
                GrammarExpression::Sequence(&[
                    GrammarExpression::Peek(&AB),
                    GrammarExpression::Not(&COMMA),
                    AB,
                ]),
                "ab",
                Attempt::Matched,
                2,
            ),
            (
                GrammarExpression::Sequence(&[
                    GrammarExpression::Optional(&AB),
                    GrammarExpression::OneOrMore(&A),
                ]),
                "aaa",
                Attempt::Matched,
                3,
            ),
            (
                GrammarExpression::Choice(&[AB, A]),
                "a!",
                Attempt::Matched,
                1,
            ),
            (
                GrammarExpression::BestChoice(&[A, AB]),
                "ab!",
                Attempt::Matched,
                2,
            ),
            (
                GrammarExpression::Separated {
                    separator: &COMMA,
                    item: &A,
                },
                "a,a,a!",
                Attempt::Matched,
                5,
            ),
            (
                GrammarExpression::Separated {
                    separator: &COMMA,
                    item: &A,
                },
                "a,",
                Attempt::Matched,
                1,
            ),
            (
                GrammarExpression::ZeroOrMore(&EMPTY),
                "",
                Attempt::Matched,
                0,
            ),
            (
                GrammarExpression::OneOrMore(&EMPTY),
                "",
                Attempt::Matched,
                0,
            ),
            (
                GrammarExpression::Sequence(&[A, AB]),
                "ax",
                Attempt::NoMatch,
                0,
            ),
        ];
        for (expression, source, expected, consumed) in cases {
            let full = run(&expression, source, 4_000_000, false);
            assert_eq!(
                (full.0, full.1),
                (expected, TextSize(consumed)),
                "{source:?}"
            );
            assert_eq!(full, run(&expression, source, 4_000_000, true));
            for fuel in [0, 1, 2, 4, 8, 16] {
                assert_eq!(
                    run(&expression, source, fuel, false),
                    run(&expression, source, fuel, true),
                    "fuel={fuel}, source={source:?}"
                );
            }
        }
    }
}
