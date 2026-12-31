//! Draft 16 uses the retained Platform grammar, including in editor streams.
#![cfg(all(feature = "compiler", not(feature = "no_std")))]

use mech_syntax::document::*;
use mech_syntax::draft16::{
    Body, Form, lower_document, parse_document, retained::number_parts, uses_extensions,
};
#[path = "support/document_stream.rs"]
mod support;

fn retained(text: &str) -> DocumentSyntax {
    let source = TextSnapshot::new(DocumentId(918), Revision(23), text).unwrap();
    let tree = parse_canonical_document(source, ParseConfig::default());
    assert!(tree.is_strictly_clean(), "{text}: {:?}", tree.diagnostics);
    assert_eq!(reconstruct_source(&tree.root, &tree.source).unwrap(), text);
    DocumentSyntax::cast(tree.syntax()).unwrap()
}

fn descendant(n: &SyntaxNode, kind: SyntaxKind) -> Option<SyntaxNode> {
    if n.kind() == kind {
        Some(n.clone())
    } else {
        n.children().find_map(|child| descendant(&child, kind))
    }
}

#[test]
fn retained_bindings_preserve_symbolic_identifiers() {
    let doc = retained("☉ := 7u64\n☿ := ☉");
    let statements = lower_document(&doc).unwrap();
    assert!(matches!(&statements[0].form, Form::Define { name, .. } if name == "☉"));
    assert!(matches!(&statements[1].form, Form::Define { name, .. } if name == "☿"));
}

#[test]
fn sensor_view_and_projection_use_canonical_nodes() {
    let doc = retained(
        r#"+> relay/{<limited>, log}
@feed := sensor://flight/events{:read(row<[u16]>), :write(line<string>)}
~current<[mm_u16]> := []
~> imu {}
~> gps {
  raw := @feed/row
  current = [r * 1<mm_u16> | r <- raw, r <= 30000u16]
  points = current_length
  status(@feed, "⟨gps⟩")
}
"#,
    );
    assert!(uses_extensions(&doc));
    let statements = lower_document(&doc).unwrap();
    let Form::Import(import) = &statements[0].form else {
        panic!()
    };
    assert_eq!(import.module().unwrap().syntax().text().unwrap(), "relay");
    let items = import.explicit_items().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].syntax().text().unwrap(), "<limited>");
    assert_eq!(items[1].syntax().text().unwrap(), "log");
    assert_eq!(items[1].syntax().source().revision(), Revision(23));
    assert!(
        matches!(&statements[1].form, Form::Context{view,..} if view=="{:read(row<[u16]>),:write(line<string>)}")
    );
    assert!(matches!(&statements[3].form, Form::Handler{statements,..} if statements.is_empty()));
    let Form::Handler { statements, .. } = &statements[4].form else {
        panic!()
    };
    assert_eq!(statements[1].line, 7);
    for (i, kind, text) in [
        (1, SyntaxKind::Generator, "r <- raw"),
        (2, SyntaxKind::ReceiverMember, "_length"),
        (3, SyntaxKind::FunctionCall, "status(@feed, \"⟨gps⟩\")"),
    ] {
        let node = descendant(&statements[i].node, kind).unwrap();
        assert_eq!(node.text().unwrap(), text);
        assert_eq!(node.source().revision(), Revision(23));
        assert_eq!(doc.syntax().source().text(node.range()).unwrap(), text);
    }
}

#[test]
fn canonical_names_guards_and_lambda_roles_are_preserved() {
    let doc = retained(
        r#"+> ⟨period⟩ := calendar/⟨month⟩
<strip(*T, n<u64>)> ::= <[T]:1,n>
<quiet> := <no-writes((logger, string) => string)>
fn<quiet> := (@dest<logger>, s<string>) => s
f(x<u8>) => <u8>
  ├ * if x == 0 => 2
  └ * => x.
answer := apply(y => y + 6, 3)
x := 1_000u64 |> next |3> next
"#,
    );
    let statements = lower_document(&doc).unwrap();
    let Form::Import(import) = &statements[0].form else {
        panic!()
    };
    assert_eq!(
        import.module().unwrap().syntax().text().unwrap(),
        "calendar"
    );
    assert_eq!(import.alias().unwrap().syntax().text().unwrap(), "⟨period⟩");
    assert_eq!(
        import.explicit_items().unwrap()[0].syntax().text().unwrap(),
        "⟨month⟩"
    );
    assert!(
        matches!(&statements[1].form, Form::Kind{name,nominal:true,..} if name=="<strip(*T, n<u64>)>")
    );
    let lambda = descendant(&statements[3].node, SyntaxKind::LambdaExpression).unwrap();
    assert!(lambda.text().unwrap().starts_with("(@dest"));
    let Form::Function(f) = &statements[4].form else {
        panic!()
    };
    assert!(
        matches!(&f.body, Body::Match(arms) if arms.len()==2 && arms[0].guard.is_some() && arms[1].guard.is_none())
    );
    let lambda = descendant(&statements[5].node, SyntaxKind::LambdaExpression).unwrap();
    assert_eq!(lambda.text().unwrap(), "y => y + 6");
    let pipe = descendant(&statements[6].node, SyntaxKind::ApplicationExpression).unwrap();
    assert_eq!(pipe.text().unwrap(), "1_000u64 |> next |3> next");
}

#[test]
fn declaration_discovery_keeps_operand_syntax_until_resolution() {
    for prefix in ["", "x<m_f64> := 1\n"] {
        let doc = retained(&format!("{prefix}y := [r | r := 3]"));
        let stmts = lower_document(&doc).unwrap();
        let Form::Define { value, .. } = &stmts.last().unwrap().form else {
            panic!()
        };
        assert_eq!(value.text().unwrap(), "[r | r := 3]");
    }
    assert!(lower_document(&retained("<bad_name> := <u8>")).is_err());
    let malformed = "x<[mm_u16]> := [1 2";
    let tree = parse_canonical_document(
        TextSnapshot::new(DocumentId(2), Revision(3), malformed).unwrap(),
        ParseConfig::default(),
    );
    assert!(!tree.is_strictly_clean());
    assert!(lower_document(&DocumentSyntax::cast(tree.syntax()).unwrap()).is_err());
    assert!(parse_document(malformed).is_err());
}

#[test]
fn streaming_edits_keep_the_same_typed_tree() {
    for text in [
        "+> relay/{<quiet>, log}\n",
        "+> ⟨period⟩ := cal/⟨month⟩\n",
        "<+ <period>\n",
        "x<*> := 1\n",
        "x<u64:lo..=hi> := 2\n",
        "x⟨u64:w..=9⟩ := 4\n",
        "pop(@q<queue>) => <u64> := @q/in.box/next.\n",
        "x⟨(m / s)_f64⟩ := 3\n",
        "@a := sensor://x/y{:read(row<[u16]>)}\n",
        "s := log(@a , \"x\")\n",
        "s := apply(x => x + 1,2)\n",
        "<quiet> := <writes-at-most((logger, string) => string, 0)>\n",
    ] {
        let expected = retained(text);
        let mut stream = DocumentStream::new(DocumentId(918), ParseConfig::default());
        for c in text.chars() {
            support::append(&mut stream, &c.to_string(), 17);
        }
        let streamed = support::finish(&mut stream, 17);
        support::equivalent(&streamed, text);
        let doc = DocumentSyntax::cast(streamed.syntax()).unwrap();
        assert_eq!(uses_extensions(&doc), uses_extensions(&expected), "{text}");
        assert!(lower_document(&doc).is_ok(), "{text}");
    }
}

#[test]
fn exponent_suffixes_follow_canonical_number_selection() {
    let doc = retained(
        "small<f64> := 5e-324\nlarge := 1E+24<f64>\nplain := 42u16\nimaginary := 2e38i<V>\ntiny := 2E-10i",
    );
    let stmts = lower_document(&doc).unwrap();
    for (stmt, expected, annotation) in [
        (&stmts[0], "5e-324", None),
        (&stmts[1], "1E+24", Some("<f64>")),
        (&stmts[2], "42", Some("<u16>")),
        (&stmts[3], "2e38i", Some("<V>")),
        (&stmts[4], "2E-10i", None),
    ] {
        let lit =
            LiteralSyntax::cast(descendant(&stmt.node, SyntaxKind::Literal).unwrap()).unwrap();
        let (raw, suffix) = number_parts(&lit).unwrap().unwrap();
        assert_eq!(raw, expected);
        assert_eq!(suffix.as_deref(), annotation);
    }
}

#[test]
fn underscore_diagnostic_selects_the_first_separator_on_the_failed_line() {
    let src = "n := 1_000\nab_cd := 3";
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(23), Revision(42), src).unwrap(),
        ParseConfig::default(),
    );
    let error = parsed.diagnostics.iter().next().unwrap();
    let range = error
        .primary
        .resolve(parsed.revision, &parsed.nodes)
        .unwrap();
    assert_eq!(parsed.source.text(range).unwrap(), "_");
    assert_eq!(range.start.0 as usize, src.find("_cd").unwrap());
    assert!(render_plain(error, &parsed.source, &parsed.nodes).contains("ab-cd"));
    assert!(parse_document("ab_cd := 3").unwrap_err().contains("ab-cd"));
}

#[test]
fn quantity_kirbies_select_checked_lowering_independently_of_imports() {
    for source in [
        "x<m_f64> := 1",
        "x<[m_f64]:1,3> := [1 2 3]",
        "x⟨[m_f64]:1,3⟩ := [1 2 3]",
        "x := 1<m_f64>",
        "x<unknown_f64> := 1",
        "row<[u8]:1,*> := [1 2]",
    ] {
        let doc = retained(source);
        assert!(uses_extensions(&doc), "{source}");
        assert!(!lower_document(&doc).unwrap().is_empty(), "{source}");
    }
    for source in [
        "x<f64> := 1",
        "x<[f64]:1,3> := [1 2 3]",
        "x := 1_000",
        "x := counts_keys",
        "x<*?> := signal<[f64]:1,2>",
        "x<|value<{missing<u8?>}>|:1> := signal",
        "x := \"<m_f64>\"",
    ] {
        assert!(!uses_extensions(&retained(source)), "{source}");
    }
}

#[test]
fn projection_quantity_and_context_have_distinct_retained_syntax() {
    use mech_syntax::draft16::kind::{Kind, Kinds};
    for prefix in ["", "+> map\n"] {
        let doc = retained(&format!(
            "{prefix}cell<m_f64> := 1\nkeys := counts_keys\nv := @browser/body/content/mech-sandbox/input/_value"
        ));
        for (kind, text) in [
            (SyntaxKind::ReceiverMember, "_keys"),
            (SyntaxKind::ExtendedKind, "m_f64"),
            (
                SyntaxKind::PrefixedContextPath,
                "@browser/body/content/mech-sandbox/input/_value",
            ),
        ] {
            let node = descendant(doc.syntax(), kind).unwrap_or_else(|| panic!("missing {kind:?}"));
            assert_eq!(node.text().unwrap(), text);
        }
    }
    let kinds = Kinds::new("test");
    let expected = kinds.resolve("<m_f64>").unwrap();
    for alias in [
        "<(m_f64) => f64>",
        "<(x<m_f64>) => f64>",
        "⟨(m_f64) => f64⟩",
        "⟨(x⟨m_f64⟩) => f64⟩",
    ] {
        let Kind::Function(signature) = kinds.resolve(alias).unwrap() else {
            panic!("{alias}")
        };
        assert_eq!(signature.inputs.len(), 1);
        assert_eq!(signature.inputs[0].kind, expected);
        assert_eq!(*signature.result, kinds.resolve("<f64>").unwrap());
    }
}

#[test]
fn underscore_declaration_diagnostics_cover_value_and_kind_names() {
    for (declaration, suggestion) in [
        ("ab_cd := 3", "ab-cd"),
        ("counts_keys := 7", "counts-keys"),
        ("<bad_name> := <u8>", "bad-name"),
        ("⟨bad_name⟩ := ⟨u8⟩", "bad-name"),
    ] {
        let source = format!("n := 1_000\n{declaration}");
        let parsed = parse_canonical_document(
            TextSnapshot::new(DocumentId(23), Revision(42), source.as_str()).unwrap(),
            ParseConfig::default(),
        );
        if declaration.starts_with(['<', '⟨']) {
            // A declaration can contain a full kirby. Its head must be a
            // name, even though a quantity is legal in the nested arguments.
            let error = lower_document(&retained(&source)).unwrap_err();
            assert!(error.contains(suggestion), "{error}");
            let i = source.rfind('_').unwrap();
            assert!(
                error.contains(&format!("source bytes {i}..{}", i + 1)),
                "{error}"
            );
            continue;
        }
        let diagnostic = parsed
            .diagnostics
            .iter()
            .next()
            .unwrap_or_else(|| panic!("parsed {declaration}"));
        let primary = diagnostic
            .primary
            .resolve(parsed.revision, &parsed.nodes)
            .unwrap();
        assert_eq!(parsed.source.text(primary).unwrap(), "_", "{source}");
        assert_eq!(primary.start.0 as usize, source.rfind('_').unwrap());
        let message = render_plain(diagnostic, &parsed.source, &parsed.nodes);
        assert!(message.contains(suggestion), "{source} {message}");
        if declaration.starts_with("ab_cd") {
            assert!(
                message.contains("In an expression, ab_cd projects cd from ab."),
                "{message}"
            );
        }
    }
}

#[test]
fn only_participating_fences_contribute_to_root_extension_discovery() {
    for (lang, participates) in [
        ("mech:child", false),
        ("mech:disabled", false),
        ("mech:hidden", true),
        ("mech", true),
    ] {
        let text = format!("x := 1\n\n```{lang}\n<month> ::= <u8>\n```\n");
        assert_eq!(uses_extensions(&retained(&text)), participates, "{lang}");
    }
}

#[test]
fn shape_and_unit_annotations_parse_without_declarations() {
    for (p, a) in [
        ("<[m_f64]:3,1>", "<m/s^2_f64>"),
        ("<[unknown_f64]:3,1>", "<geo/point_f64>"),
    ] {
        let doc = retained(&format!("probe(p{p}, a{a}) => <f64> := 0."));
        let stmt = lower_document(&doc).unwrap().pop().unwrap();
        let Form::Function(f) = stmt.form else {
            panic!("expected a function");
        };
        assert_eq!(f.inputs, [("p".into(), p.into()), ("a".into(), a.into())]);
    }
}

#[test]
fn declarations_cannot_change_the_parse_of_a_slash_or_a_suffix() {
    // Compare the retained subtrees, including each token and its trivia.
    // Neither the presence of a declaration nor its position is semantic
    // input to the parser.
    let declarations = "<m> ::= <unit(length)>\n<s> ::= <unit(time)>\n";
    for line in [
        "speed<m/s> := 1.0<m/s>",
        "<mps> := <m/s>",
        "speed<(m / s)_f64> := 1.0<m / s>",
        "speed := 10<m> / 2<s>",
        "speed<m/s_f64> := 1.0<m/s_f64>",
        "distance := 6<m>",
        "month-value := 6<month>",
        "count := 6<u64>",
    ] {
        let one = |prelude: &str| {
            let doc = retained(&format!("{prelude}{line}\n"));
            let stmt = lower_document(&doc).unwrap().pop().unwrap();
            assert_eq!(stmt.node.text().unwrap(), line);
            stmt.node
        };
        let base = one(declarations);
        for extra in [
            "<m/s> := <m / s>\n",
            "<month> ::= <u8:1..=12>\n",
            "+> geo/{point}\n",
        ] {
            let after = one(&format!("{declarations}{extra}"));
            support::same_tree(base.green(), after.green());
        }
    }
}

#[test]
fn nested_kirbies_stop_before_the_initializer() {
    for (annotation, expression) in [
        ("<<u8>>", "<u8>"),
        ("<u8:1..=10>", "6"),
        ("<[m_f64?]:1,60>", "values"),
        ("<[m_f64]:1,60?>", "values"),
        ("<(f64, u64) => f64>", "f"),
        ("<writes-at-most((string => string), 1)>", "g"),
    ] {
        let unicode = annotation
            .replace('<', "⟨")
            .replace('>', "⟩")
            .replace("=⟩", "=>");
        for ann in [annotation, &unicode] {
            let doc = retained(&format!("x{ann} := {expression}"));
            let stmt = lower_document(&doc).unwrap().pop().unwrap();
            let Form::Define {
                annotation: Some(checked),
                value,
                ..
            } = stmt.form
            else {
                panic!("{ann}")
            };
            assert_eq!(checked, annotation);
            assert_eq!(value.text().unwrap(), expression);
        }
    }
}

#[test]
fn a_function_terminator_is_not_part_of_the_final_resource_path() {
    for (source, expected) in [
        (
            "get(@q<in>) => <u64> := @q/data.csv/_first.",
            "@q/data.csv/_first",
        ),
        (
            "get(@q<in>) => (n<u64>) := n := @q/left.right.\n",
            "@q/left.right",
        ),
        ("get(@q<in>) => <u64>\n  └ * => @q/next.\n", "@q/next"),
        ("x := @q/in.box.\n", "@q/in.box."),
        ("get(@q<in>) => <u64> := (@q/next.).", "@q/next."),
    ] {
        let doc = retained(source);
        let path = descendant(doc.syntax(), SyntaxKind::PrefixedContextPath).unwrap();
        assert_eq!(path.text().unwrap(), expected, "{source}");
    }
}

#[test]
fn tuple_fields_and_function_parameters_own_their_option_suffixes() {
    for source in [
        "<step> := <(i64?, u8, f64?) => bool>",
        "<step> := ⟨(i64?, u8, f64?) ⇒ bool⟩",
    ] {
        let doc = retained(source);
        let arrow = descendant(doc.syntax(), SyntaxKind::KindFunction).unwrap();
        let signature = KindFunctionSyntax::cast(arrow).unwrap();
        assert_eq!(signature.parameters().len(), 3);
        let inputs = signature.parameter_kinds();
        assert_eq!(
            inputs
                .iter()
                .map(|x| x.question_mark().is_some())
                .collect::<Vec<_>>(),
            [true, false, true]
        );
        let result = signature.result().unwrap();
        assert_eq!(result.syntax().text().unwrap(), "bool");
        assert!(result.question_mark().is_none());
    }
    for source in ["v<(i64?, u8)> := (_, 2u8)", "v⟨(i64?, u8)⟩ := (_, 2u8)"] {
        let doc = retained(source);
        let tuple = descendant(doc.syntax(), SyntaxKind::KindTuple).unwrap();
        let tuple = KindTupleSyntax::cast(tuple).unwrap();
        assert_eq!(tuple.items().len(), 2);
        let fields = tuple.item_kinds();
        assert!(fields[0].question_mark().is_some());
        assert!(fields[1].question_mark().is_none());
    }
}

#[test]
fn fixed_matrix_axes_end_before_the_next_tuple_member() {
    for source in [
        "v<([i64]:1,12, [i64]:1,12, u64)> := values",
        "v⟨([i64]:1,12,[i64]:1,12,u64)⟩ := values",
    ] {
        let doc = retained(source);
        let tuple = descendant(doc.syntax(), SyntaxKind::KindTuple).unwrap();
        let fields = KindTupleSyntax::cast(tuple).unwrap().item_kinds();
        assert_eq!(fields.len(), 3);
        assert_eq!(fields[2].syntax().text().unwrap(), "u64");
        assert!(!uses_extensions(&doc), "{source}");
    }
    for source in [
        "v<([i64]:n,12,u64)> := values",
        "v<([i64]:1,n,u64)> := values",
        "v<([i64]:1,*,u64)> := values",
        "v<[i64]:(1),n> := values",
    ] {
        assert!(uses_extensions(&retained(source)), "{source}");
    }
}

#[test]
fn a_name_at_either_integer_endpoint_requires_resolution() {
    for interval in [
        "1..=w",
        "w..=8",
        "w..8",
        "lo..=hi",
        "1..=w + 1",
        "min(w, 2)..=8",
    ] {
        for (a, b) in [("<", ">"), ("⟨", "⟩")] {
            let source = format!("x{a}u64:{interval}{b} := 3");
            let doc = retained(&source);
            assert!(uses_extensions(&doc), "{source}");
            lower_document(&doc).unwrap();
        }
    }
    for interval in ["1..=100", "-1..8", "1..=1_000"] {
        assert!(!uses_extensions(&retained(&format!(
            "x<i64:{interval}> := 3"
        ))));
    }
}

#[test]
fn temporal_kirbies_retain_every_occurrence_across_stream_splits() {
    for (source, clauses) in [
        ("rate⟨u64:1..=120 ~ :constant⟩ := 60\n", vec!["~ :constant"]),
        ("a<[u8]:1,1024~:fixed> := []\n", vec!["~:fixed"]),
        ("v<([i64]:1,12, [i64]:1,12, u64) ~ :fixed> := values\n", vec!["~ :fixed"]),
        ("v⟨([i64]:1,n,[i64]:1,*,u64) ~ {:on(gps, imu), :fresh(gps)}⟩ := values\n",
            vec!["~ {:on(gps, imu), :fresh(gps)}"]),
        ("x<m? ~ :fresh(gps)> := _\n", vec!["~ :fresh(gps)"]),
        (
            "<reader> := <(x<encoder! ~ :on(tick)>) => u64 ~ :on(gps, imu)>\n",
            vec!["~ :on(tick)", "~ :on(gps, imu)"],
        ),
        ("<f> := ⟨u64 => u64 ~ :fixed⟩\n", vec!["~ :fixed"]),
        (
            "x⟨u64 ~ {:on(gps, imu), :fresh(gps)}⟩ := 1\n",
            vec!["~ {:on(gps, imu), :fresh(gps)}"],
        ),
        (
            "<f> := <(a<u64 ~ {:fresh(gps),:fresh(imu)}>) => u64 ~ {:on(tick)}>\n",
            vec!["~ {:fresh(gps),:fresh(imu)}", "~ {:on(tick)}"],
        ),
    ] {
        let doc = retained(source);
        let extended =
            ExtendedKindSyntax::cast(descendant(doc.syntax(), SyntaxKind::ExtendedKind).unwrap())
                .unwrap();
        let nodes = extended.temporal_clauses();
        assert_eq!(nodes.len(), clauses.len());
        for (node, clause) in nodes.iter().zip(clauses) {
            let span = node.syntax().range();
            assert_eq!(&source[span.start.0 as usize..span.end.0 as usize], clause);
        }
        let mut stream = DocumentStream::new(DocumentId(918), ParseConfig::default());
        for c in source.chars() {
            support::append(&mut stream, &c.to_string(), 17);
        }
        support::equivalent(&support::finish(&mut stream, 17), source);
    }
}

#[test]
fn temporal_named_positions_keep_the_consuming_input_and_distinct_output_clauses() {
    for (open, close) in [("<", ">"), ("⟨", "⟩")] {
        let source = format!(
            "step(e{open}encoder! ~ :on(tick){close}, rate{open}u64:1..=120 ~ :constant{close}) => (next{open}encoder ~ :on(tick){close}, payload{open}[u8]:1,2 ~ {{:on(gps, imu), :fresh(gps)}}{close}) :=\n  next := e\n  payload := [1 2].\n"
        );
        let doc = retained(&source);
        let mut stream = DocumentStream::new(DocumentId(918), ParseConfig::default());
        for c in source.chars() {
            support::append(&mut stream, &c.to_string(), 17);
        }
        support::equivalent(&support::finish(&mut stream, 17), &source);
        let statement = lower_document(&doc).unwrap().pop().unwrap();
        let Form::Function(f) = statement.form else {
            panic!("expected a function")
        };
        assert_eq!(
            f.inputs,
            [
                ("e".into(), "<encoder! ~ :on(tick)>".into()),
                ("rate".into(), "<u64:1..=120 ~ :constant>".into()),
            ]
        );
        assert_eq!(f.output.as_deref(), Some("next"));
        assert_eq!(f.result, "<encoder ~ :on(tick)>");
        assert_eq!(
            f.additional_outputs,
            [(
                "payload".into(),
                "<[u8]:1,2 ~ {:on(gps, imu), :fresh(gps)}>".into()
            )]
        );
    }
}

#[test]
fn malformed_temporal_clauses_are_syntax_errors() {
    for invalid in [
        "~ :on()",
        "~ :fresh(gps, imu)",
        "~ :fixed ~ :constant",
        "!once",
        "~ :occasionally",
        "~ :on(gps,)",
        "~ :fresh()",
        "~ {}",
        "~ {:constant,}",
        "~ {:on(gps) :fresh(gps)}",
        "~ {:on(gps), :fresh(gps,imu)}",
        "~ {, :constant}",
        "~ {:fresh(gps), {:on(gps)}}",
    ] {
        let text = format!("rate<u64{invalid}> := 60\n");
        let snapshot = TextSnapshot::new(DocumentId(917), Revision(1), text.as_str()).unwrap();
        let tree = parse_canonical_document(snapshot, ParseConfig::default());
        assert!(!tree.is_strictly_clean(), "{text}");
        assert!(
            format!("{:?}", tree.diagnostics).contains("syntax/invalid-temporal-clause"),
            "{text}: {:?}",
            tree.diagnostics
        );
    }
}

#[test]
fn trigger_comma_is_distinct_from_arm_and_guard_separators() {
    for source in [
        "~> c, (a || b)\n  | (x, :b(y)) => { result = x * y }",
        "~> a, b, c\n  | (x, y, z), z > limit => { selected = x + y + z }\n  | (x, *, *) => { selected = x }",
        "~> (a ∧ b), (c ∨ d) {}",
        "~> (a, b), c {}",
    ] {
        let doc = retained(source);
        let items = lower_document(&doc).unwrap();
        let mut stream = DocumentStream::new(DocumentId(918), ParseConfig::default());
        for c in source.chars() {
            support::append(&mut stream, &c.to_string(), 17);
        }
        support::equivalent(&support::finish(&mut stream, 17), source);
        use mech_syntax::document::ActivationTriggerSyntax::*;
        let Form::Handler {
            trigger: Rendezvous { commas, children },
            ..
        } = &items[0].form
        else {
            panic!("missing rendezvous")
        };
        assert_eq!(commas.len() + 1, children.len());
        assert!(commas.iter().all(|s| s.text().unwrap() == ","));
        if source.starts_with("~> c,") {
            assert!(matches!(&children[1], Or { operator, left, right }
                if operator.text().unwrap().trim() == "||" && left.single() == Some("a") && right.single() == Some("b")));
        } else if source.starts_with("~> (a,") {
            assert!(matches!(&children[0], Rendezvous {children, ..} if children.len() == 2));
        }
    }
}

#[test]
fn trigger_spans_select_only_the_grouped_operators_and_their_operands() {
    use ActivationTriggerSyntax::*;
    for (and, or) in [("&&", "||"), ("∧", "∨")] {
        let source = format!(
            "x<u64 ~ {{:on(a,b), :fresh(a)}}> := 1\n~> (a {and} b), (c {or} d)\n  | (x, y), x > limit => {{ selected = x }}"
        );
        let doc = retained(&source);
        let items = lower_document(&doc).unwrap();
        let Form::Handler { trigger, .. } = &items[1].form else {
            panic!("missing handler")
        };
        let Rendezvous { commas, children } = trigger else {
            panic!("missing rendezvous")
        };
        let [And { operator: left, .. }, Or { operator: right, .. }] = children.as_slice() else {
            panic!("changed operand grouping")
        };
        let start = source.find("~>").unwrap();
        let offset = |name: &str| start + source[start..].find(name).unwrap();
        for (node, token) in [(left, and), (right, or)] {
            let span = node.range();
            let text = &source[span.start.0 as usize..span.end.0 as usize];
            assert_eq!(text.trim(), token);
            assert_eq!(span.start.0 as usize + text.find(token).unwrap(), offset(token));
        }
        assert_eq!(commas.len(), 1);
        assert_eq!(commas[0].range().start.0 as usize, offset(","));
        let leaves = trigger.leaves();
        assert_eq!(leaves.len(), 4);
        for ((name, node), expected) in leaves.into_iter().zip(["a", "b", "c", "d"]) {
            assert_eq!(name, expected);
            assert_eq!(node.range().start.0 as usize, offset(expected));
            assert_eq!(node.range().end.0 as usize, offset(expected) + expected.len());
        }
        let mut stream = DocumentStream::new(DocumentId(918), ParseConfig::default());
        for c in source.chars() {
            support::append(&mut stream, &c.to_string(), 17);
        }
        support::equivalent(&support::finish(&mut stream, 17), &source);
    }
}

#[test]
fn bare_lambda_prediction_preserves_streamed_names_arrows_and_ordinary_calls() {
    for (expression, lambda) in [
        ("invoke(sample-rate, 3)", false),
        ("invoke(sample-rate + 1, 3)", false),
        ("invoke(sample-rate => sample-rate, 3)", true),
        ("invoke(sample-rate\t⇒ sample-rate, 3)", true),
        ("invoke(α => α, 3)", true),
        ("invoke(the-long-parameter-name-crosses-the-prediction-window => 1, 3)", true),
        ("invoke((x<u64>, y<u64>) => x + y, 3)", true),
    ] {
        let source = format!("answer := {expression}\n");
        let doc = retained(&source);
        assert_eq!(
            descendant(doc.syntax(), SyntaxKind::LambdaExpression).is_some(),
            lambda,
            "{source}"
        );
        let mut stream = DocumentStream::new(DocumentId(918), ParseConfig::default());
        for c in source.chars() {
            support::append(&mut stream, &c.to_string(), 17);
        }
        let streamed = support::finish(&mut stream, 17);
        let direct = parse_canonical_document(streamed.source.clone(), ParseConfig::default());
        support::equivalent_to(&streamed, &source, &direct);
        assert_eq!(streamed.stats.parser_steps, direct.stats.parser_steps, "{source}");
    }
}
