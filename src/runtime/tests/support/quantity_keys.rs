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
