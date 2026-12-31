//! Platform kind notation through retained syntax, the checker and the interface codec.
use mech_engine::{
    CanonicalSourceFrontend,
    draft16::{Interface, Kind, Kinds, Module},
};
use mech_syntax::draft16::parse_document;

fn checked(annotation: &str) -> Interface {
    let source = format!("<specimen> := {annotation}\n<+ <specimen>");
    let tree = parse_document(&source).unwrap_or_else(|e| panic!("parse {annotation}: {e}"));
    let producer = CanonicalSourceFrontend::default()
        .check_module(&tree, "producer", &[], None)
        .unwrap_or_else(|e| panic!("check {annotation}: {e}"));
    let bytes = producer.interface().encode().unwrap();
    let public = Interface::decode(&bytes).unwrap();
    assert_eq!(&public, producer.interface(), "decode {annotation}");
    public
}

fn imported(annotation: &str) -> Kind {
    let api = checked(annotation);
    let expected = &api.kinds["specimen"].kind;
    let client = Module::compile(
        "client",
        "+> producer/{<specimen>}\n<received> := <specimen>\n<+ <received>",
        std::slice::from_ref(&api),
    )
    .unwrap_or_else(|e| panic!("import {annotation}: {e}"));
    assert_eq!(
        &client.interface().kinds["received"].kind,
        expected,
        "{annotation}"
    );
    expected.clone()
}

fn unicode(ascii: &str) -> String {
    ascii
        .replace('<', "⟨")
        .replace('>', "⟩")
        .replace("=⟩", "=>")
}

#[test]
fn imported_kind_parameters_preserve_fields_and_optional_row_placement() {
    use mech_core::type_system::{
        kind::Size,
        quantity::{NumericKind, Repr},
    };

    let source = "<pair(*T)> := <{first<T>, second<T>}>\n\
                  <samples(*T, n<u64>)> := <option(matrix(T, 1, n))>\n\
                  <+ <pair>\n<+ <samples>";
    let producer = Module::compile("library", source, &[]).unwrap();
    let interface = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    let client = Module::compile(
        "client",
        "+> library/{<samples>, <pair>}\n\
         <points> := <samples(cr64, 8)>\n<names> := <pair(string)>\n\
         <+ <points>\n<+ <names>",
        &[interface],
    )
    .unwrap();
    let actual = Interface::decode(&client.interface().encode().unwrap()).unwrap();
    assert_eq!(
        actual.kinds["points"].kind,
        Kind::Option(Box::new(Kind::Matrix(
            Box::new(Kind::Numeric(NumericKind::scalar(Repr::Cr64))),
            vec![Size::Fixed(1), Size::Fixed(8)]
        )))
    );
    assert_eq!(
        actual.kinds["names"].kind,
        Kind::Record(vec![
            ("first".into(), Kind::String),
            ("second".into(), Kind::String),
        ])
    );
}

#[test]
fn equivalent_platform_kinds_survive_format_and_independent_import() {
    let kinds = Kinds::new("producer");
    for (short, long) in [
        ("[u64]", "matrix(u64)"),
        ("[f64]:3,4", "matrix(f64, 3, 4)"),
        ("{u64}", "set(u64)"),
        ("{string:u64}", "map(string, u64)"),
        ("(f64, u64)", "tuple(f64, u64)"),
        ("(i64?, u64)", "tuple(option(i64), u64)"),
        (
            "(i64?, u64) ⇒ bool?",
            "function(inputs(option(i64), u64), option(bool))",
        ),
        ("{x<f64>, y<f64>}", "record(x<f64>, y<f64>)"),
        ("f64?", "option(f64)"),
        ("<u8>", "kind(u8)"),
        ("u8:1..=10", "interval(u8, 1, 10)"),
        ("u8:1..10", "interval-open-end(u8, 1, 10)"),
        ("c32", "complex(f32)"),
        ("c64", "complex(f64)"),
        ("cr64", "complex(r64)"),
        ("m_f64", "quantity(m, f64)"),
        ("(m / s)_f64", "quantity(quotient(m, s), f64)"),
        ("mm_u16:0..=30000", "interval(quantity(mm, u16), 0, 30000)"),
        ("[m_f64]:3,1", "matrix(quantity(m, f64), 3, 1)"),
        ("f64 => f64", "function(inputs(f64), f64)"),
        ("(f64, u64) => f64", "function(inputs(f64, u64), f64)"),
        ("@{:write(line<string>)}", "context(:write(line<string>))"),
        ("@{:read(*)}", "context(:read(*))"),
        ("[m_f64?]:1,60", "matrix(option(quantity(m, f64)), 1, 60)"),
        ("[m_f64]:1,60?", "option(matrix(quantity(m, f64), 1, 60))"),
        (
            "((u64, string)) => string",
            "function(inputs(tuple(u64, string)), string)",
        ),
    ] {
        let expected = kinds.resolve(&format!("<{long}>")).unwrap();
        let canonical = kinds
            .format(&expected)
            .unwrap_or_else(|e| panic!("format {long}: {e}"));
        for spelling in [format!("<{short}>"), format!("<{long}>"), canonical.clone()] {
            for annotation in [&spelling, &unicode(&spelling)] {
                assert_eq!(imported(annotation), expected, "{annotation}");
                assert_eq!(
                    kinds.format_annotation(annotation).unwrap(),
                    canonical,
                    "{annotation}"
                );
            }
        }
    }
    assert_ne!(imported("<[m_f64?]:1,60>"), imported("<[m_f64]:1,60?>"));
}

#[test]
fn transfer_and_nested_bounds_cross_an_interface_without_a_body() {
    let declarations = [
        ("encoder", "<u64>", true),
        ("logger", "<@{:write(line<string>)}>", false),
        ("writer", "<(logger, string) => string>", false),
        ("single", "<writes-at-most(writer, 1)>", false),
        ("wider", "<writes-at-most(single, 12)>", false),
        ("quiet", "<writes-at-most(wider, 0)>", false),
        ("silent", "<no-writes(writer)>", false),
        ("move", "<encoder! => encoder>", false),
        ("handoff", "<function(inputs(encoder!), encoder)>", false),
    ];
    let mut kinds = Kinds::new("producer");
    let mut source = String::new();
    for (name, rhs, nominal) in declarations {
        let lhs = if nominal {
            format!("<{name}!>")
        } else {
            format!("<{name}>")
        };
        kinds.declare(&lhs, rhs, nominal).unwrap();
        let op = if nominal { "::=" } else { ":=" };
        source.push_str(&format!("{lhs} {op} {rhs}\n<+ <{name}>\n"));
    }
    for text in [&source, &unicode(&source).replace("⟨+", "<+")] {
        let producer = Module::compile("producer", text, &[]).unwrap();
        let api = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
        assert_eq!(&api, producer.interface());
        for (name, rhs, _) in &declarations[1..] {
            let canonical = kinds.format_annotation(rhs).unwrap();
            assert_eq!(kinds.resolve(&canonical).unwrap(), api.kinds[*name].kind);
        }
        let kind = |name: &str| &api.kinds[name].kind;
        assert_eq!(kind("move"), kind("handoff"));
        let Kind::Function(moving) = kind("move") else {
            panic!()
        };
        assert!(moving.inputs[0].consume);
        assert_eq!(&moving.inputs[0].kind, kind("encoder"));
        assert_eq!(moving.result.as_ref(), kind("encoder"));
        assert_eq!(kind("wider"), kind("single"));
        assert_eq!(kind("quiet"), kind("silent"));
        for (name, bound) in [("writer", None), ("single", Some(1)), ("quiet", Some(0))] {
            let Kind::Function(signature) = kind(name) else {
                panic!()
            };
            assert_eq!(signature.writes, bound);
            let Kind::Context(view) = &signature.inputs[0].kind else {
                panic!()
            };
            assert_eq!(view.len(), 1);
            assert_eq!(view[0].operation, ":write");
            assert_eq!(view[0].path, "line");
            assert_eq!(view[0].payload, Some(Kind::String));
        }
        let client = Module::compile("client", "+> producer/{<move>, <single>}\n<transfer> := <move>\n<emit> := <single>\n<+ <transfer>\n<+ <emit>",std::slice::from_ref(&api)).unwrap();
        assert_eq!(&client.interface().kinds["transfer"].kind, kind("move"));
        assert_eq!(&client.interface().kinds["emit"].kind, kind("single"));
    }
}

#[test]
fn older_type_exports_preserve_silence_and_unknown_use_independently() {
    use mech_engine::draft16::Bound;

    // Keep the version 16 type-only layout independent of today's encoder.
    // An unbounded writer's null limit must never become a proof of silence.
    let old = br#"{
        "version": 16, "module": "views", "values": {},
        "kinds": {
            "writer": {
                "origin": "views/writer", "parameters": [],
                "kind": {"Function": {
                    "inputs": [
                        {"name": null, "consume": false, "kind": {"Context": [
                            {"operation": ":write", "path": "line", "payload": "String"}
                        ]}},
                        {"name": null, "consume": false, "kind": "String"}
                    ],
                    "result": "String", "writes": null
                }}
            },
            "quiet": {
                "origin": "views/quiet", "parameters": [],
                "kind": {"Function": {
                    "inputs": [
                        {"name": null, "consume": false, "kind": {"Context": [
                            {"operation": ":write", "path": "line", "payload": "String"}
                        ]}},
                        {"name": null, "consume": false, "kind": "String"}
                    ],
                    "result": "String", "writes": 0
                }}
            }
        }
    }"#;
    let producer = Module::compile(
        "views",
        "<writer> := <(@{:write(line<string>)}, string) => string>\n\
         <quiet> := <no-writes(writer)>\n<+ <writer>\n<+ <quiet>",
        &[],
    )
    .unwrap();
    let prior = Interface::decode(old).unwrap();
    let current = producer.interface();
    assert_eq!(prior.kinds, current.kinds);
    let client = r#"+> views/{<writer>, <quiet>}
<logger> := <@{:write(line<string>)}>
forward(f<writer>, @dest<logger>, s<string>) => <string> := f(@dest, s).
observe(f<quiet>, @dest<logger>, s<string>) => <string> := f(@dest, s).
<+ forward
<+ observe"#;
    for api in [current, &prior] {
        let client = Module::compile("client", client, std::slice::from_ref(api)).unwrap();
        let exported = Interface::decode(&client.interface().encode().unwrap()).unwrap();
        let open = &exported.function("forward").unwrap().summary;
        assert_eq!(open.writes, Bound::Unknown);
        let [write] = open.requires.as_slice() else {
            panic!("expected one open writer requirement")
        };
        assert_eq!(write.access.path, "line");
        assert_eq!(write.access.payload, Some(Kind::String));
        let quiet = &exported.function("observe").unwrap().summary;
        assert_eq!(quiet.writes, Bound::ZERO);
        assert!(quiet.requires.is_empty());
    }
}

#[test]
fn duplicate_decoded_interfaces_must_identify_one_producer() {
    let a = checked("<u8>");
    let b = checked("<u16>");
    let user = "+> producer/<specimen>\n<local> := <specimen>\n<+ <local>";
    let ok = Module::compile("client", user, &[a.clone(), a.clone()]).unwrap();
    assert_eq!(ok.interface().kinds["local"].kind, a.kinds["specimen"].kind);
    for imports in [[a.clone(), b.clone()], [b, a]] {
        let error = Module::compile("client", user, &imports)
            .err()
            .expect("conflicting interfaces");
        assert!(
            error.contains("conflicting interfaces for producer"),
            "{error}"
        );
    }
}

#[test]
fn context_atoms_and_payloads_survive_formatting_and_decoded_selection() {
    let producer = Kinds::new("producer");
    for (operation, path, payload, clause) in [
        (":read", "*", None, ":read(*)"),
        (":write", "line", Some(Kind::String), ":write(line<string>)"),
    ] {
        for form in [format!("<@{{{clause}}}>"), format!("<context({clause})>")] {
            let canonical = producer.format_annotation(&form).unwrap();
            for spelling in [&form, &canonical, &unicode(&form)] {
                let Kind::Context(view) = imported(spelling) else {
                    panic!("{spelling}")
                };
                assert_eq!(view.len(), 1);
                assert_eq!(view[0].operation, operation);
                assert_eq!(view[0].path, path);
                assert_eq!(view[0].payload, payload);
                let invalid = spelling.replace(operation, &operation[1..]);
                let source = format!("<sample> := {invalid}\n<+ <sample>");
                let error = Module::compile("producer", &source, &[])
                    .err()
                    .expect("missing colon");
                assert!(
                    error.contains("expected operation atom"),
                    "{source}: {error}"
                );
            }
        }
    }
}

#[test]
fn zero_write_limit_is_identical_through_aliases_and_decoded_imports() {
    let source = "<writer> := <(@{:write(line<string>)}, string) => string>\n<alias> := <writer>\n<silent> := <no-writes(alias)>\n<+ <silent>\n<+ <alias>";
    let producer = Module::compile("producer", source, &[]).unwrap();
    let public = Interface::decode(&producer.interface().encode().unwrap()).unwrap();
    let client = Module::compile("client", "+> producer/{<silent>,<alias>}\n<zero> := <writes-at-most(alias, 0)>\n<+ <zero>\n<+ <silent>", &[public]).unwrap();
    let api = Interface::decode(&client.interface().encode().unwrap()).unwrap();
    assert_eq!(api.kinds["silent"].kind, api.kinds["zero"].kind);
    let Kind::Function(slot) = &api.kinds["zero"].kind else {
        panic!()
    };
    assert_eq!(slot.writes, Some(0));
    for declaration in [
        "<wrong> := <no-writes(string)>",
        "<entry> := <string>\n<wrong> := <no-writes(entry)>",
    ] {
        let error = Module::compile("producer", declaration, &[])
            .err()
            .expect("must require a function");
        assert!(
            error.contains("no-writes requires a function kind"),
            "{error}"
        );
    }
}
