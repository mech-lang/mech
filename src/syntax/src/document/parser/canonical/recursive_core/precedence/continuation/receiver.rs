//! Receiver suffixes belong to values, never to identifier tokens.
use super::{
    Attempt, Continuation, FormulaSeed, Frame, Marker, Parser, Progress, SyntaxKind, rules,
};
use crate::document::{ExpectedSyntax, parser::recovery::MissingContinuation};
use alloc::{boxed::Box, string::String};

pub(super) enum Owner {
    Factor(Marker),
    Seed(FormulaSeed),
}

pub(super) enum Phase {
    Punctuation(Owner, bool, Marker),
    Name(Owner, bool, Marker),
    Tail(Owner, bool, Marker),
    Arguments(Owner, bool, Marker),
    Select(Owner, bool),
    Selected(Owner, bool),
}

impl Continuation {
    fn member_phase(&mut self, phase: Phase) {
        self.push(Frame::Receiver(Box::new(phase)));
    }

    // Most factors have no receiver suffix. Keep the lookahead in an
    // inline frame and allocate a member phase only once an underscore starts.
    pub(super) fn receiver_next(
        &mut self,
        parser: &mut Parser<'_>,
        owner: Owner,
        committed: bool,
        final_input: bool,
    ) -> Option<Progress> {
        if parser.is_halted() {
            self.finish_receiver_owner(parser, owner, true);
        } else if parser.is_eof() && !final_input {
            self.push(Frame::ReceiverNext(owner, committed));
            return Some(Progress::NeedInput);
        } else if parser.cursor().byte() == Some(b'_') {
            let marker = parser.start();
            self.member_phase(Phase::Punctuation(owner, committed, marker));
            self.base(rules::UNDERSCORE);
        } else {
            self.finish_receiver_owner(parser, owner, committed);
        }
        None
    }

    pub(super) fn receiver_frame(
        &mut self,
        parser: &mut Parser<'_>,
        phase: Box<Phase>,
        final_input: bool,
    ) -> Option<Progress> {
        match *phase {
            Phase::Punctuation(owner, committed, marker) => {
                if parser.is_halted() {
                    super::super::super::finish_provisional_marker(
                        parser,
                        marker,
                        SyntaxKind::ReceiverMember,
                    );
                    self.finish_receiver_owner(parser, owner, true);
                } else {
                    self.member_phase(Phase::Name(owner, committed, marker));
                    self.base(rules::IDENTIFIER);
                }
            }
            Phase::Name(owner, committed, marker) => {
                if parser.is_halted() {
                    super::super::super::finish_provisional_marker(
                        parser,
                        marker,
                        SyntaxKind::ReceiverMember,
                    );
                    self.finish_receiver_owner(parser, owner, true);
                } else if self.result == Attempt::NoMatch {
                    self.member_phase(Phase::Arguments(owner, true, marker));
                    self.push(Frame::Missing(Box::new(MissingContinuation::new(
                        "syntax/missing-receiver-member",
                        "missing receiver member name after underscore",
                        ExpectedSyntax::Production(String::from("identifier")),
                        None,
                    ))));
                } else {
                    self.member_phase(Phase::Tail(owner, committed, marker));
                }
            }
            Phase::Tail(owner, committed, marker) => {
                if parser.is_eof() && !final_input {
                    self.member_phase(Phase::Tail(owner, committed, marker));
                    return Some(Progress::NeedInput);
                }
                self.member_phase(Phase::Arguments(owner, committed, marker));
                if parser.cursor().byte() == Some(b'(') {
                    self.push(Frame::Call(rules::ARGUMENT_LIST));
                }
            }
            Phase::Arguments(owner, committed, marker) => {
                if parser.is_halted() {
                    super::super::super::finish_provisional_marker(
                        parser,
                        marker,
                        SyntaxKind::ReceiverMember,
                    );
                    self.finish_receiver_owner(parser, owner, true);
                } else {
                    marker.complete(parser, SyntaxKind::ReceiverMember);
                    self.member_phase(Phase::Select(
                        owner,
                        committed || self.result == Attempt::Committed,
                    ));
                }
            }
            Phase::Select(owner, committed) => {
                let cursor = parser.cursor();
                if !final_input
                    && (parser.is_eof()
                        || (cursor.byte() == Some(b'.') && cursor.byte_at(1).is_none()))
                {
                    self.member_phase(Phase::Select(owner, committed));
                    return Some(Progress::NeedInput);
                }
                let selector = (cursor.starts_with(".")
                    && !cursor.starts_with("..")
                    && cursor
                        .byte_at(1)
                        .is_some_and(|next| !next.is_ascii_whitespace()))
                    || cursor.starts_with("[")
                    || cursor.starts_with("{");
                if selector {
                    self.member_phase(Phase::Selected(owner, committed));
                    self.push(Frame::Call(rules::SUBSCRIPT));
                } else {
                    self.push(Frame::ReceiverNext(owner, committed));
                }
            }
            Phase::Selected(owner, committed) => {
                self.push(Frame::ReceiverNext(
                    owner,
                    committed || self.result == Attempt::Committed,
                ));
            }
        }
        None
    }

    fn finish_receiver_owner(&mut self, parser: &mut Parser<'_>, owner: Owner, committed: bool) {
        match owner {
            Owner::Factor(node) => {
                node.complete(parser, SyntaxKind::Factor);
                self.result = if committed || parser.is_halted() {
                    Attempt::Committed
                } else {
                    Attempt::Matched
                };
            }
            Owner::Seed(seed) if parser.is_halted() => {
                self.result = seed.commit(parser);
            }
            Owner::Seed(seed) => {
                seed.factor.complete(parser, SyntaxKind::Factor);
                self.push(Frame::SeedLevel(seed, 6, committed));
            }
        }
    }
}
