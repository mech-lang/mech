//! Draft 16 uses the retained Platform grammar, including in editor streams.
#![cfg(all(feature = "compiler", not(feature = "no_std")))]

use mech_syntax::document::*;
use mech_syntax::draft16::{
    Body, Expr, Form, lower_document, lower_module, parse_document, uses_extensions,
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
    let statements = lower_module(&doc).unwrap().unwrap();
    assert!(
        matches!(&statements[0].form, Form::Import{selector,..} if selector=="relay/{<limited>,log}")
    );
    assert!(
        matches!(&statements[1].form, Form::Context{view,..} if view=="{:read(row<[u16]>),:write(line<string>)}")
    );
    assert!(matches!(&statements[3].form, Form::Handler{statements,..} if statements.is_empty()));
    let Form::Handler { statements, .. } = &statements[4].form else {
        panic!()
    };
    assert_eq!(statements[1].line, 7);
    assert!(matches!(
        &statements[1].form,
        Form::Update {
            value: Expr::Comprehension { guard: Some(_), .. },
            ..
        }
    ));
    assert!(
        matches!(&statements[2].form, Form::Update{value: Expr::Project(receiver, member),..} if receiver=="current" && member=="length")
    );
    assert!(
        matches!(&statements[3].form, Form::Evaluate(Expr::Call(_,args)) if matches!(args.as_slice(),[Expr::Name(name),Expr::Text(msg)] if name=="@feed" && msg=="⟨gps⟩"))
    );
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
    assert!(
        matches!(&statements[0].form, Form::Import{selector,alias:Some(alias)} if selector=="calendar/<month>" && alias=="<period>")
    );
    assert!(
        matches!(&statements[1].form, Form::Kind{name,nominal:true,..} if name=="<strip(*T, n<u64>)>")
    );
    assert!(
        matches!(&statements[3].form, Form::Define{value: Expr::Lambda(inputs,_),..} if inputs[0].0=="@dest")
    );
    let Form::Function(f) = &statements[4].form else {
        panic!()
    };
    assert!(
        matches!(&f.body, Body::Match(arms) if arms.len()==2 && arms[0].guard.is_some() && arms[1].guard.is_none())
    );
    assert!(
        matches!(&statements[5].form, Form::Define{value:Expr::Call(_,args),..} if matches!(args[0],Expr::Lambda(..)))
    );
    assert!(
        matches!(&statements[6].form, Form::Define{value:Expr::Pipe{initial,count,..},..} if count=="3" && matches!(initial.as_ref(),Expr::Call(_,args) if matches!(&args[0],Expr::Number(digits,Some(k)) if digits=="1000" && k=="<u64>")))
    );
}

#[test]
fn recovered_and_invalid_documents_are_never_retried_as_another_language() {
    for src in ["Hello world.", "x := [r | r := 3]", "x := 3 |[2]> next"] {
        assert!(lower_module(&retained(src)).unwrap().is_none(), "{src}");
    }
    for src in [
        "x<m_f64> := 1\ny := [r | r := 3]",
        "<bad_name> := <u8>",
        "k := x_y_z",
        "set/not_equals(x,y)",
    ] {
        assert!(lower_module(&retained(src)).is_err(), "{src}");
    }
    let malformed = "x<[mm_u16]> := [1 2";
    let tree = parse_canonical_document(
        TextSnapshot::new(DocumentId(2), Revision(3), malformed).unwrap(),
        ParseConfig::default(),
    );
    assert!(!tree.is_strictly_clean());
    assert!(lower_module(&DocumentSyntax::cast(tree.syntax()).unwrap()).is_err());
    assert!(parse_document(malformed).is_err());
}

#[test]
fn streaming_edits_keep_the_same_typed_tree() {
    for text in [
        "+> relay/{<quiet>, log}\n",
        "+> ⟨period⟩ := cal/⟨month⟩\n",
        "<+ <period>\n",
        "x<*> := 1\n",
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
    let doc = retained("small<f64> := 5e-324\nlarge := 1E+24<f64>\nplain := 42u16");
    let stmts = lower_document(&doc).unwrap();
    for (stmt, expected, annotation) in [
        (&stmts[0], "5e-324", None),
        (&stmts[1], "1E+24", Some("<f64>")),
        (&stmts[2], "42", Some("<u16>")),
    ] {
        assert!(
            matches!(&stmt.form, Form::Define { value: Expr::Number(raw, suffix), .. }
            if raw == expected && suffix.as_deref() == annotation)
        );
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
        assert!(lower_module(&doc).unwrap().is_some(), "{source}");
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
