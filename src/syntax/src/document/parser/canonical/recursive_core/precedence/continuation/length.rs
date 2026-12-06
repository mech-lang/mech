//! Adjacent length projection after a complete factor, including delimited
//! seeds. Keep the usual lexical identifier boundary and streaming behavior.
use super::{
    Attempt, Continuation, FormulaSeed, Frame, Marker, Parser, ParserCheckpoint, SyntaxKind,
    TextSize, rules,
};

pub(super) enum Owner {
    Factor(Marker),
    Seed(FormulaSeed),
}

pub(super) struct Probe {
    owner: Owner,
    committed: bool,
    marker: Marker,
    checkpoint: ParserCheckpoint,
    start: TextSize,
    reading_name: bool,
}

impl Continuation {
    pub(super) fn length_postfix(
        &mut self,
        parser: &mut Parser<'_>,
        owner: Owner,
        committed: bool,
    ) {
        if !parser.is_halted() && parser.cursor().byte() == Some(b'_') {
            let checkpoint = parser.checkpoint();
            let marker = parser.start();
            self.push(Frame::Length(Box::new(Probe {
                owner,
                committed,
                marker,
                checkpoint,
                start: parser.offset(),
                reading_name: false,
            })));
            self.base(rules::UNDERSCORE);
        } else {
            self.finish_length_owner(parser, owner, committed);
        }
    }

    pub(super) fn length_frame(&mut self, parser: &mut Parser<'_>, mut probe: Box<Probe>) {
        if !probe.reading_name && self.result == Attempt::Matched && !parser.is_halted() {
            probe.reading_name = true;
            self.push(Frame::Length(probe));
            self.base(rules::IDENTIFIER);
            return;
        }
        const SPELLING: &[u8] = b"_length";
        if parser.is_halted() {
            super::super::super::finish_provisional_marker(
                parser,
                probe.marker,
                SyntaxKind::LengthProjection,
            );
        } else if probe.reading_name
            && self.result == Attempt::Matched
            && parser.offset() == probe.start + TextSize(SPELLING.len() as u32)
            && SPELLING.iter().enumerate().all(|(i, &byte)| {
                parser.source().byte_at(probe.start + TextSize(i as u32)) == Some(byte)
            })
        {
            probe.marker.complete(parser, SyntaxKind::LengthProjection);
        } else {
            probe.marker.abandon(parser);
            parser.rewind(probe.checkpoint);
        }
        self.finish_length_owner(parser, probe.owner, probe.committed);
    }

    fn finish_length_owner(&mut self, parser: &mut Parser<'_>, owner: Owner, committed: bool) {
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
