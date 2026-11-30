#![cfg(feature = "source")]

use mech_syntax::document::{DocumentId, ParseConfig, Revision, TextSnapshot};

// Run the maintained behavioral suite through the prepared canonical product
// interface. Expectations remain literal configuration outcomes, not AST parity.
fn parse_config_document(
    name: impl Into<String>,
    source: &str,
    options: mech_runtime::ConfigProfileOptions,
) -> mech_core::MResult<mech_runtime::MechConfigDocument> {
    let source = mech_runtime::resolver::SourceDocument::parse(
        TextSnapshot::new(DocumentId(834), Revision(0), source).unwrap(),
        ParseConfig::default(),
    );
    mech_runtime::compile_config_document(name, &source, options)
}

include!("config_profile.rs");

#[test]
fn retained_evaluation_leaves_schema_to_its_caller() {
    use mech_runtime::{ConfigValue, evaluate_config_document, resolver::SourceDocument};

    let options = ConfigProfileOptions::default();
    let source = SourceDocument::parse_resolved(
        "compiler.mcfg",
        Revision(0),
        "worker-count := 1 + 1\nconfig := {workers: worker-count verification: :combined inherit: _}\n",
        ParseConfig::default(),
    )
    .unwrap();
    let value = evaluate_config_document("compiler.mcfg", &source, options.clone()).unwrap();
    assert_eq!(
        value,
        ConfigValue::Map(
            [
                ("workers".into(), ConfigValue::Integer(2)),
                (
                    "verification".into(),
                    ConfigValue::String("combined".into())
                ),
                ("inherit".into(), ConfigValue::Null),
            ]
            .into(),
        )
    );

    let effect = SourceDocument::parse_resolved(
        "effects.mcfg",
        Revision(0),
        "@manual := docs://manual{:read(intro)}\nconfig := {:}\n",
        ParseConfig::default(),
    )
    .unwrap();
    let error = evaluate_config_document("effects.mcfg", &effect, options).unwrap_err();
    assert_eq!(error.kind_name(), "ConfigProfileViolation");
    assert!(
        error
            .display_message()
            .contains("context declarations are not allowed")
    );
}

#[test]
fn comprehensions_remain_rejected_as_config_values_and_formula_operands() {
    for expression in [
        "{item | item <- [1 2]}",
        "0 + {item | item <- [1 2]}",
        "[item | item <- [1 2]]",
        "0 + [item | item <- [1 2]]",
    ] {
        let text = format!("value := {expression}\nconfig := {{:}}\n");
        let source = mech_runtime::resolver::SourceDocument::parse(
            TextSnapshot::new(DocumentId(838), Revision(1), text.as_str()).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            source.is_strictly_clean(),
            "{expression}: {:?}",
            source.snapshot().diagnostics
        );
        let error = mech_runtime::compile_config_document(
            "comprehension.mcfg",
            &source,
            ConfigProfileOptions::default(),
        )
        .unwrap_err();
        assert_eq!(error.kind_name(), "ConfigProfileViolation");
        assert!(
            error
                .kind_message()
                .contains("comprehensions are not allowed")
        );
    }
}

#[test]
fn selected_config_fences_reject_imports_and_exports() {
    for declaration in ["+> ./dependency.mec", "<+ config"] {
        let source = format!("~~~mech:config\n{declaration}\nconfig := {{:}}\n~~~\n");
        assert!(err_text(&source).contains("not allowed in Mech config"));
    }
}

#[test]
fn configuration_keeps_non_config_owners_out_of_evaluation() {
    let mut source = String::from("config := {runtime: {name: \"root\"}}\n\n");
    for fence in ["text", "mech", "mech:false", "mech:other"] {
        source.push_str(&format!(
            "~~~{fence}\nconfig := {{runtime: {{name: \"ignored\"}}}}\n~~~\n\n"
        ));
    }
    if cfg!(feature = "mika") {
        source.push_str("╭◉╮⸢config := {runtime: {name: \"local\"}}\n⸥\n");
    }
    assert_eq!(
        parse(&source).unwrap().runtime.name.as_deref(),
        Some("root")
    );
}

#[test]
fn retained_config_rejects_malformed_and_resource_limited_documents() {
    use mech_runtime::resolver::SourceDocument;
    use mech_syntax::document::ParseLimits;
    for (text, fuel) in [
        ("config := {:}\nx := [1,,2]\n", u64::MAX),
        ("config := {:}\n", 1),
    ] {
        let source = SourceDocument::parse(
            TextSnapshot::new(DocumentId(835), Revision(3), text).unwrap(),
            ParseConfig {
                limits: ParseLimits {
                    fuel,
                    ..ParseLimits::default()
                },
            },
        );
        assert!(!source.is_strictly_clean());
        let error = mech_runtime::compile_config_document(
            "limited.mcfg",
            &source,
            ConfigProfileOptions::default(),
        )
        .unwrap_err();
        assert!(error.kind_message().contains("complete canonical source"));
        let syntax = error
            .kind_as::<mech_runtime::InvalidConfigSyntax>()
            .unwrap();
        assert_eq!(syntax.source_name, "limited.mcfg");
        assert!(std::ptr::eq(syntax.source.snapshot(), source.snapshot()));
        assert_eq!(syntax.source.source().document(), DocumentId(835));
        assert_eq!(syntax.source.source().revision(), Revision(3));
        for diagnostic in source.snapshot().diagnostics.iter() {
            assert!(error.kind_message().contains(&diagnostic.message));
            assert!(
                diagnostic
                    .primary
                    .resolve(Revision(3), &syntax.source.snapshot().nodes)
                    .is_some()
            );
        }
    }
}

#[test]
fn finalized_stream_compiles_configuration_without_reparsing_or_replacing_its_revision() {
    use mech_runtime::resolver::SourceDocument;
    use mech_syntax::document::{DocumentStream, StreamProgress};
    let text = "  config := {runtime: {name: \"café\"}}\r\n";
    let mut stream = DocumentStream::new(DocumentId(836), ParseConfig::default());
    for chunk in ["  config := {runtime: {name: \"caf", "é\"}}\r\n"] {
        stream.append(chunk, u64::MAX).unwrap();
    }
    assert_eq!(stream.finish(u64::MAX).progress, StreamProgress::Finished);
    let snapshot = stream.materialize().unwrap();
    let work = stream.work();
    let source = SourceDocument::from_finished_stream(&mut stream).unwrap();
    let result = mech_runtime::compile_config_document(
        "retained.mcfg",
        &source,
        ConfigProfileOptions::default(),
    )
    .unwrap();
    assert_eq!(result.source_name, "retained.mcfg");
    assert_eq!(result.runtime.name.as_deref(), Some("café"));
    assert!(std::ptr::eq(source.snapshot(), snapshot.as_ref()));
    assert_eq!(source.source().to_contiguous_string(), text);
    assert_eq!(source.source().revision(), snapshot.revision);
    assert_eq!(stream.work(), work);
}

#[test]
fn numeric_separators_preserve_configuration_values() {
    for literal in ["8_081", "0d8_081", "8_081u16"] {
        let source = format!("config := {{serve: {{port: {literal}}}}}\n");
        assert_eq!(
            parse(&source).unwrap().serve.unwrap().port,
            Some(8081),
            "{literal}"
        );
    }
    for (literal, expected) in [
        ("1_234.5_0", "1234.5"),
        ("1_2.5e+0_1", "125"),
        ("-1_234", "-1234"),
        ("-1_234.5_0", "-1234.5"),
    ] {
        let source = format!("config := {{runtime: {{name: string({literal})}}}}\n");
        assert_eq!(
            parse(&source).unwrap().runtime.name.as_deref(),
            Some(expected),
            "{literal}"
        );
    }
}

#[test]
fn scientific_components_preserve_value_and_retained_spelling() {
    for (literal, expected) in [
        ("1.0e+-3", "0.001"),
        ("1.0e3u8", "1000"),
        ("1.0e+3u8", "1000"),
        ("-1.0e+-3u8", "-0.001"),
        ("1_2.5E+0_3u16", "12500"),
    ] {
        let text = format!("config := {{runtime: {{name: string({literal})}}}}\n");
        let source = mech_runtime::resolver::SourceDocument::parse(
            TextSnapshot::new(DocumentId(837), Revision(4), text.as_str()).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            source.is_strictly_clean(),
            "{literal}: {:?}",
            source.snapshot().diagnostics
        );
        let result = mech_runtime::compile_config_document(
            "scientific.mcfg",
            &source,
            ConfigProfileOptions::default(),
        )
        .unwrap();
        assert_eq!(result.runtime.name.as_deref(), Some(expected), "{literal}");
        assert_eq!(source.source().to_contiguous_string(), text);
    }
}

#[test]
fn applications_remain_explicitly_outside_the_config_profile() {
    for expression in ["1 |> identity", "1 |19> identity", "0 + (1 |0> identity)"] {
        let text = format!("value := {expression}\nconfig := {{:}}\n");
        let source = mech_runtime::resolver::SourceDocument::parse(
            TextSnapshot::new(DocumentId(839), Revision(1), text.as_str()).unwrap(),
            ParseConfig::default(),
        );
        assert!(
            source.is_strictly_clean(),
            "{expression}: {:?}",
            source.snapshot().diagnostics
        );
        let error = mech_runtime::compile_config_document(
            "application.mcfg",
            &source,
            ConfigProfileOptions::default(),
        )
        .unwrap_err();
        assert_eq!(error.kind_name(), "ConfigProfileViolation");
        assert!(
            error
                .kind_message()
                .contains("function application is not supported")
        );
    }
}
