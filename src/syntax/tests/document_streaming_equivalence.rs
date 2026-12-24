use mech_syntax::document::*;
fn same(left: &GreenNode, right: &GreenNode) {
    assert_eq!(
        (left.kind, left.flags, left.text_len, left.structural_hash),
        (
            right.kind,
            right.flags,
            right.text_len,
            right.structural_hash
        )
    );
    assert_eq!(left.children.len(), right.children.len());
    for (left, right) in left.children.iter().zip(right.children.iter()) {
        match (left, right) {
            (GreenElement::Node(left), GreenElement::Node(right)) => same(left, right),
            (GreenElement::Token(left), GreenElement::Token(right)) => assert_eq!(
                (left.kind, left.flags, left.text_len, left.text_hash),
                (right.kind, right.flags, right.text_len, right.text_hash)
            ),
            _ => panic!("canonical child shape"),
        }
    }
}
fn drain(stream: &mut DocumentStream, progress: StreamProgress) {
    drain_with_allowance(stream, progress, 13);
}
fn drain_with_allowance(stream: &mut DocumentStream, mut progress: StreamProgress, allowance: u64) {
    let mut polls = 0;
    while progress == StreamProgress::NeedsProcessing {
        progress = stream.advance(allowance).progress;
        polls += 1;
        assert!(polls < 2_000_000);
    }
    assert_ne!(progress, StreamProgress::Limited);
}
#[test]
fn range_and_numbered_prose_ownership_survives_every_input_cut() {
    fn count(node: SyntaxNode, kind: SyntaxKind) -> usize {
        usize::from(node.kind() == kind)
            + node
                .children()
                .map(|child| count(child, kind))
                .sum::<usize>()
    }

    for (text, ranges, items) in [
        ("1..10\n", 1, 0),
        ("1..=10\n", 1, 0),
        ("1..2..9\n", 1, 0),
        ("1..2..=9\n", 1, 0),
        ("-3..=3\n", 1, 0),
        ("<display> := <u64:0..=9999>\n", 1, 0),
        ("9<u8:0..=9>>=1<u8:0..=9>\n", 2, 0),
        ("1.5..=3.5\r\n", 1, 0),
        ("1.first\n2.second\n", 0, 2),
        ("1. first\n", 0, 1),
        ("1. .prose\n", 0, 1),
    ] {
        let expected = parse_canonical_document(
            TextSnapshot::new(DocumentId(827), Revision(0), text).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            expected.is_strictly_clean(),
            "{text:?}: {:?}",
            expected.diagnostics
        );
        assert_eq!(
            count(expected.syntax(), SyntaxKind::RangeExpression),
            ranges,
            "{text:?}"
        );
        assert_eq!(
            count(expected.syntax(), SyntaxKind::OrderedListItem),
            items,
            "{text:?}"
        );
        for allowance in [1, 13] {
            for at in text
                .char_indices()
                .map(|(at, _)| at)
                .chain(core::iter::once(text.len()))
            {
                let mut stream = DocumentStream::new(DocumentId(827), ParseConfig::default());
                for chunk in [&text[..at], &text[at..]] {
                    let update = stream.append(chunk, allowance).unwrap();
                    drain_with_allowance(&mut stream, update.progress, allowance);
                }
                let progress = stream.finish(allowance).progress;
                drain_with_allowance(&mut stream, progress, allowance);
                let actual = stream.materialize().unwrap();
                same(&actual.root, &expected.root);
                validate_lossless(&actual.root, &actual.source).unwrap();
                assert_eq!(
                    reconstruct_source(&actual.root, &actual.source).unwrap(),
                    text
                );
                assert_eq!(
                    count(actual.syntax(), SyntaxKind::RangeExpression),
                    ranges,
                    "{text:?} cut {at}, allowance {allowance}"
                );
                assert_eq!(
                    count(actual.syntax(), SyntaxKind::OrderedListItem),
                    items,
                    "{text:?} cut {at}, allowance {allowance}"
                );
                assert_eq!(
                    normalize_diagnostics(&actual.diagnostics, actual.revision, &actual.nodes),
                    normalize_diagnostics(
                        &expected.diagnostics,
                        expected.revision,
                        &expected.nodes
                    ),
                    "{text:?} cut {at}, allowance {allowance}"
                );
            }
        }
    }
}
#[test]
fn finalized_streams_match_one_shot_at_every_scalar_cut() {
    for text in [
        "",
        "hello world\n",
        "Part 1\n------\n\nx := 1\n\nPart 2\n------\n\ny := x + 1\n",
        "Premier calcul\r\n------\r\n\r\nx := 1\r\n\r\nRésultat\r\n------\r\n\r\ny := x + 1\r\n",
        "(5.1.1) Predictor\n\nx := (1 + 2)\n(1) + 2\n",
        "identity(value<f32>) = result<f32> :=\n  result := value.\n\nanswer := identity(42f32)\n",
        "field(value<{x<f32>}>) = result<f32> :=\n  result := value.x.\n\nanswer := field({x: 42f32})\n",
        "x := [1,2]\ny := x + 3\n",
        "x := 1\nnon-empty! := x > 0\nΔείγμα! := x > 0\nvalue := x + 3\n",
        "x := \"á👩‍💻\"\n",
        "```mech\nx := 1\n```\n",
        "~~~text\na\r\nb\n~~~\n",
        "Title\n=====\ntext {x + 1}\n",
        "- One item.\n\n2. Next\n-------\n\nanswer := 42\n",
        "- One item.\r\n\r\n2. Next\r\n-------\r\n\r\nanswer := 42\r\n",
        "Report\n======\nsection: Examples\n+> math/*\n======\ncos(0)\n",
        "Report\r\n======\r\n+> wave := math/cos\r\nsection: Examples\r\n======\r\nwave(0)\r\n",
        "x := [1,+,2]\n",
        "```mech\nx := [1,\n",
        "╭◉╮\n(◉ ◯ ◉)\n",
        include_str!("fixtures/grammar/accepted/mixed-document.mec"),
        include_str!("fixtures/grammar/accepted/mechdown-inline.mec"),
        include_str!("fixtures/grammar/accepted/mechdown-unordered.mec"),
        include_str!("fixtures/grammar/accepted/mechdown-ordered.mec"),
        include_str!("fixtures/grammar/accepted/footnote.mec"),
        include_str!("fixtures/grammar/accepted/citation.mec"),
        include_str!("fixtures/grammar/accepted/figures.mec"),
        include_str!("fixtures/grammar/accepted/float.mec"),
        include_str!("fixtures/grammar/accepted/mechdown-prompt.mec"),
        include_str!("fixtures/grammar/accepted/mechdown-equation.mec"),
    ] {
        let expected = parse_canonical_document(
            TextSnapshot::new(DocumentId(826), Revision(0), text).unwrap(),
            ParseConfig::default(),
        );
        for at in text
            .char_indices()
            .map(|(at, _)| at)
            .chain(core::iter::once(text.len()))
        {
            let mut stream = DocumentStream::new(DocumentId(826), ParseConfig::default());
            for chunk in [&text[..at], &text[at..]] {
                let update = stream.append(chunk, 13).unwrap();
                drain(&mut stream, update.progress);
            }
            let progress = stream.finish(13).progress;
            drain(&mut stream, progress);
            let actual = stream.materialize().unwrap();
            same(&actual.root, &expected.root);
            assert_eq!(
                reconstruct_source(&actual.root, &actual.source).unwrap(),
                text
            );
            assert_eq!(
                normalize_diagnostics(&actual.diagnostics, actual.revision, &actual.nodes),
                normalize_diagnostics(&expected.diagnostics, expected.revision, &expected.nodes),
                "{text:?} cut {at}"
            );
        }
    }
}
