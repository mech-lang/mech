//! Callable forms in §11.9 must agree in the interface and at a real call.
use super::*;
use mech_core::ValueDataDraft as Data;
use mech_engine::draft16::{Interface, Kind, Module, Size};

const FORMS: &str = r#"<short(n<u64>)> := <(x<[f64]:1,n>, y<u64>) => f64>
<long(n<u64>)> := <function(inputs(x<matrix(f64, 1, n)>, y<u64>), f64)>
<row-index> := <short(3)>
<row-full> := <long(3)>
<encoder!> ::= <{position<u64>}>
<move> := <encoder! => encoder>
<handoff> := <function(inputs(encoder!), encoder)>
<named> := <function(inputs(e<encoder!>), encoder)>
<travel> := <(m_f64, s_f64) => m/s_f64>
<journey> := <(distance<m_f64>, duration<s_f64>) => m/s_f64>"#;

#[test]
fn callable_signatures_preserve_names_shapes_and_transfer_at_decode() {
    let mut declarations = FORMS.to_owned();
    for name in [
        "row-index",
        "row-full",
        "encoder",
        "move",
        "handoff",
        "named",
        "travel",
        "journey",
    ] {
        declarations.push_str(&format!("\n<+ <{name}>"));
    }
    let p = Module::compile("forms", &declarations, &[]).unwrap();
    let exported = Interface::decode(&p.interface().encode().unwrap()).unwrap();
    let signature = |name: &str| {
        let Kind::Function(f) = &exported.kinds[name].kind else {
            panic!("expected a function")
        };
        f
    };
    let short = signature("row-index");
    assert_eq!(short, signature("row-full"));
    assert_eq!(short.inputs.len(), 2);
    assert_eq!(short.inputs[0].name.as_deref(), Some("x"));
    assert_eq!(short.inputs[1].name.as_deref(), Some("y"));
    assert!(
        matches!(&short.inputs[0].kind,Kind::Matrix(_,axes) if axes==&[Size::Fixed(1), Size::Fixed(3)])
    );
    assert_eq!(signature("move"), signature("handoff"));
    for name in ["named", "move"] {
        let f = signature(name);
        assert_eq!(f.inputs.len(), 1);
        assert!(f.inputs[0].consume);
        assert_eq!(&f.inputs[0].kind, &exported.kinds["encoder"].kind);
        assert_eq!(f.result.as_ref(), &exported.kinds["encoder"].kind);
    }
    assert_eq!(signature("named").inputs[0].name.as_deref(), Some("e"));
    for (a, b) in [("named", "move"), ("journey", "travel")] {
        assert!(signature(a).accepts(signature(b)));
        assert!(signature(b).accepts(signature(a)));
    }
    let travel = signature("journey");
    assert_eq!(travel.inputs.len(), 2);
    assert_eq!(travel.inputs[0].name.as_deref(), Some("distance"));
    assert_eq!(travel.inputs[1].name.as_deref(), Some("duration"));

    // A decoded alias cannot resolve a free width from a like-named
    // declaration at the client.
    let mut invalid = exported;
    let Kind::Function(f) = &mut invalid.kinds.get_mut("row-full").unwrap().kind else {
        unreachable!()
    };
    let Kind::Matrix(_, axes) = &mut f.inputs[0].kind else {
        unreachable!()
    };
    axes[1] = Size::Name("lost".into());
    let err = Interface::decode(&serde_json::to_vec(&invalid).unwrap()).unwrap_err();
    assert!(err.contains("missing or wrong-role size 'lost'"), "{err}");
}

pub(crate) fn check(ex: &GraphNumericBackend, opt: Optimizations) {
    let cases = [
        (
            "at(x<[f64]:1,3>, y<u64>) => <f64> := x[y].",
            "at",
            "[4 6 8], 2u64",
            &["row-index", "row-full"][..],
        ),
        (
            "speed(d<m_f64>, t<s_f64>) => <m/s_f64> := d / t.",
            "speed",
            "12<m>, 2<s>",
            &["travel", "journey"],
        ),
    ];
    for (body, f, args, kinds) in cases {
        for kind in kinds {
            let source = format!("{FORMS}\n{body}\nrun<{kind}> := {f}\nrun({args})");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(
                    output(rt),
                    Data::F64(mech_core::snapshot::F64Bits::from_f64(6.0))
                )
            });
        }
    }
    for kind in ["short(n)", "long(n)", "(x<[f64]:1,n>, y<u64>) => f64"] {
        let source = format!(
            "{FORMS}\nat(x<[f64]:1,3>, y<u64>) => <f64> := x[y].\nread(f<{kind}>, row<[f64]:1,*n>) => <f64> := f(row, 2u64).\nread(at, [4 6 8])"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(
                output(rt),
                Data::F64(mech_core::snapshot::F64Bits::from_f64(6.0))
            )
        });
        rejects(opt, &source.replace("[4 6 8]", "[4 6]"), "shape mismatch");
    }
    // The divisor is a new version on the tick. Constant callers above may
    // fold, so only measure the division whose inputs actually changed.
    let live = format!(
        r#"{FORMS}
speed(d<m_f64>, t<s_f64>) => <m/s_f64> := d / t.
~elapsed<s> := 1
~run<journey> := speed
~> tick {{ elapsed = 2<s> }}
run(12<m>, elapsed)"#
    );
    on_routes(ex, opt, &live, |rt| {
        let answer = |v| Data::F64(mech_core::snapshot::F64Bits::from_f64(v));
        assert_eq!(output(rt), answer(12.0));
        ex.reset_stats();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), answer(6.0));
        assert_eq!(ex.stats().calls[3], 1);
        assert_float_dispatch(ex);
        eprintln!(
            "callback division {} optimized={} {:?}",
            ex.name(),
            opt.lanes,
            ex.stats()
        );
    });
    for kind in ["move", "handoff", "named"] {
        let source = format!(
            "{FORMS}\nfinish(e<encoder!>) => <u64> := e.position.\nrelay<{kind}> := (e<encoder!>) => e\nfirst := encoder({{position: 8u64}})\nnext := relay(first)\nfinish(next)"
        );
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), Data::U64(8)));
        rejects(
            opt,
            &source.replace("finish(next)", "finish(first)"),
            "stale owner first",
        );
    }
}

#[test]
fn callable_forms_reach_the_same_result_and_consume_the_same_owner() {
    review_composition::cpu(check);
}

#[test]
fn captures_are_constants_in_the_defining_scope() {
    review_composition::cpu(captures);
}

pub(crate) fn captures(ex: &GraphNumericBackend, opt: Optimizations) {
    let apply = "apply(f<m => m>, x<m>) => <m> := f(x).";
    let local = "base<m> := 1<m> + 1<m>\n";
    let code = format!(
        r#"{apply}
{local}offset(x<m>) => <m> := x + base.
outer(base<m>) => <m> := apply(offset, base).
outer(4<m>)"#
    );
    let expected = Data::F64(mech_core::snapshot::F64Bits::from_f64(6.0));
    on_routes(ex, opt, &code, |rt| assert_eq!(output(rt), expected));
    let inline = format!("{apply}\n{local}apply(v => v + base, 4<m>)");
    on_routes(ex, opt, &inline, |rt| assert_eq!(output(rt), expected));
    let nested = format!(
        "{apply}\nouter(x<m>) => (result<m>) :=\n  local<m> := 2\n  result := apply(v => v + local, x).\nouter(4<m>)"
    );
    on_routes(ex, opt, &nested, |rt| assert_eq!(output(rt), expected));
    let lib = format!("{local}offset(x<m>) => <m> := x + base.\n<+ offset");
    on_modules(
        ex,
        opt,
        "+> steps/{offset}\nbase<m> := 20\noffset(4<m>)",
        Default::default(),
        &[("steps", &lib)],
        |rt| assert_eq!(output(rt), expected),
    );
    let sample = r#"@args := sensor://station/sample{:read(line<string>)}
sample := @args/line
implicit(x<string>) => <string> := sample.
implicit("hi")"#;
    let affine = r#"<ticket!> ::= <{value<u64>}>
t := ticket({value: 1u64})
implicit(v<u64>) => <u64> := t.value + v.
implicit(2u64)"#;
    for source in [
        code.replace("base<m> :=", "~base<m> :="),
        inline.replace("base<m> :=", "~base<m> :="),
        nested.replace("local<m> := 2", "local<m> := x"),
        format!(
            "{apply}\n~reading<m> := 1\nsample := reading + 1<m>\napply(v => v + sample, 4<m>)"
        ),
        sample.into(),
        affine.into(),
    ] {
        rejects(opt, &source, "Pass live values and contexts explicitly");
    }
}
