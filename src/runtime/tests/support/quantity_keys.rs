//! Key equality and lookup must agree with the represented operands.
use super::*;

#[test]
fn map_selection_is_independent_of_an_unrelated_quantity() {
    cpu(access);
}

pub fn access(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 4\n"] {
        for selector in [r#"keys{"hi"}"#, r#"keys["hi"]"#] {
            let source =
                format!("{prefix}keys := {{\"hi\": 7.0, \"a\": 2.0}}\nout := {selector}\nout");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), Data::F64(F64Bits::from_f64(7.)));
            });
            rejects_activation(
                ex,
                opt,
                &source.replace("\"hi\":", "\"bye\":"),
                &[],
                "InvalidInput",
            );
        }
    }

    let source = r#"choose(x<u64>) => <u64> := x.
miss(x<u64>) => <u64> := x + 1.
<+ choose
<+ miss
~pick<u64 => u64> := choose
keys := {0u64: 7<m>, 2u64: 4<m>}
~out<m> := 0
~> tick { out = keys{pick(0u64)} }
out"#;
    assert_eq!(semantic_key(source, opt), semantic_key("v<m> := 7\nv", opt));
    on_routes(ex, opt, source, |rt| {
        rt.step_active_program().unwrap();
        let expected = Data::F64(F64Bits::from_f64(7.));
        assert_eq!(output(rt), expected);
        rt.select_callback("pick", "main", "miss").unwrap();
        for _ in 0..2 {
            let why = rt.step_active_program().unwrap_err();
            assert!(format!("{why:?}").contains("InvalidInput"), "{why:?}");
            assert_eq!(output(rt), expected);
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("pick", "main", "choose").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), expected);
    });
    let nested = r#"label := {(true): "one", (false): "zero"}
lengths := {"one": 7<m>, "zero": 0<m>}
x := lengths{label[true]}
x"#;
    on_routes(ex, opt, nested, |rt| {
        assert_eq!(output(rt), Data::F64(F64Bits::from_f64(7.)))
    });
    rejects(opt, "m := {1<m>: 2}\nx := m{1<s>}", "different dimensions");
}

#[test]
fn mixed_keys_use_exact_comparison_for_grouping_and_lookup() {
    cpu(mixed);
}

pub fn mixed(ex: &GraphNumericBackend, opt: Optimizations) {
    const VALUES: &str =
        "low<in_f64> := 7\nmiddle<m_f64> := 0.1778\nhigh<in_f64> := 7.000000000000001\n";
    let mut identity = None;
    for list in [
        "(low): 1u64, (middle): 2u64, (high): 3u64",
        "(high): 3u64, (low): 1u64, (middle): 2u64",
        "7<in>: 1u64, 0.1778<m>: 2u64, 7.000000000000001<in>: 3u64",
    ] {
        let map = format!("{VALUES}keys := {{{list}}}\n");
        let source = format!("{map}keys");
        let key = semantic_key(&source, opt);
        assert_eq!(*identity.get_or_insert(key), key);
        on_routes(ex, opt, &source, |rt| {
            let Data::Map(entries) = output(rt) else {
                panic!("expected a map")
            };
            assert_eq!(entries.len(), 3);
        });
        for (query, n) in [("low", 1), ("middle", 2), ("high", 3)] {
            on_routes(
                ex,
                opt,
                &format!("{map}out := keys{{{query}}}\nout"),
                |rt| assert_eq!(output(rt), Data::U64(n)),
            );
        }
    }

    for (entries, n) in [
        ("low, middle, high", 3),
        ("1<ft>, 12<in>, 0.3048<m>", 2),
        ("0<m>, -0.0<in>", 1),
        ("0<m>, 5e-324<in>", 2),
        ("1.7976931348623157e308<m>, 1.7976931348623157e308<cm>", 2),
        ("12i<in>, 1i<ft>, 1<ft>", 2),
    ] {
        let source = format!("{VALUES}keys := {{{entries}}}\nkeys");
        on_routes(ex, opt, &source, |rt| {
            let Data::Set(keys) = output(rt) else {
                panic!("expected a set")
            };
            assert_eq!(keys.len(), n, "{source}");
        });
    }
    for entries in ["12<in>: 1, 1<ft>: 2", "0<m>: 1, -0.0<in>: 2"] {
        rejects(opt, &format!("m := {{{entries}}}"), "duplicate key");
    }
    rejects(
        opt,
        &format!("{VALUES}keys<{{m_f64: u64}}> := {{(low): 1, (high): 3}}"),
        "duplicate key",
    );
    rejects(opt, "keys := {1<m>, 2<s>}", "different dimensions");
    let source = format!("{VALUES}keys := {{(low): 1u64, (high): 3u64}}\nx := keys{{middle}}\nx");
    rejects_activation(ex, opt, &source, &[], "InvalidInput");
    // Key hashing uses normalized data and the schema, independent of
    // spelling, item order or which unit supplies a zero.
    let digest = |entries: &str| {
        let value = std::cell::OnceCell::new();
        on_routes(ex, opt, &format!("keys := {{{entries}}}\nkeys"), |rt| {
            let out = rt.program_output_value().unwrap().unwrap();
            let bytes = out
                .value()
                .key_hash(&out.value().schemas().unwrap())
                .unwrap();
            assert_eq!(*value.get_or_init(|| bytes), bytes);
        });
        value.into_inner().unwrap()
    };
    assert_eq!(digest("0<m>, 12<in>"), digest("1<ft>, -0.0<in>"));
    assert_ne!(digest("0<m>, 7<in>"), digest("0<m>, 7.000000000000001<in>"));

    let equal = "keys := {12<in>: 7u64}\nx := keys{1<ft>}\nx";
    on_routes(ex, opt, equal, |rt| assert_eq!(output(rt), Data::U64(7)));
}

#[test]
fn a_live_key_collision_cannot_publish_a_new_map() {
    cpu(collision);
}

pub fn collision(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = r#"next(x<in>) => <in> := x + 1<in>.
hit(x<in>) => <in> := 12<in>.
<+ next
<+ hit
~pick<in => in> := next
~k<in> := 13
~> tick { k = pick(k) }
keys := {(k): k, 1<ft>: 12<in>}
out := keys{k}
out"#;
    let product = builder()
        .build_compiler()
        .unwrap()
        .with_graph_optimizations(opt)
        .compile_source_artifact(source)
        .unwrap();
    let graph = product.artifact();
    let wire = mech_engine::encode_program_artifact_bytecode_v1(graph).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&wire).unwrap();
    let pack = |graph: &mech_engine::ProgramArtifact| {
        let mut ops = graph.nodes().iter().filter_map(|n| n.as_operation());
        assert!(
            ops.clone()
                .any(|p| p.operation.canonical_name() == "core/quantity-key")
        );
        ops.find(|p| p.operation.canonical_name() == "core/composite-pack")
            .unwrap()
            .node
    };
    let failed = pack(graph);
    assert_eq!(failed, pack(&decoded));
    let inches = |x| Data::F64(F64Bits::from_f64(x));
    on_routes(ex, opt, source, |rt| {
        assert_eq!(output(rt), inches(13.));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), inches(14.));
        rt.select_callback("pick", "main", "hit").unwrap();
        for _ in 0..2 {
            let why = rt.step_active_program().unwrap_err();
            assert!(
                format!("{why:?}").contains(&format!("node: {failed:?}, error: InvalidInput")),
                "{why:?}"
            );
            assert_eq!(output(rt), inches(14.));
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("pick", "main", "next").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), inches(15.));
    });
}
