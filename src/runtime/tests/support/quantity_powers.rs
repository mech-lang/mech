//! A power uses the represented base and the exponent at its own occurrence.
use super::*;
use mech_core::snapshot::F32Bits;

fn fraction(numerator: i64, denominator: u64) -> Data {
    Data::Rational64 {
        numerator,
        denominator,
    }
}

#[test]
fn integer_powers_keep_dimensions_representation_and_scale() {
    cpu(quantities);
}

pub fn quantities(ex: &GraphNumericBackend, opt: Optimizations) {
    for expression in ["d * d", "d ^ 2", "d ^ exponent", "area(d)"] {
        let source = format!(
            "area(x<m>) => <(m ^ 2)_f64> := x ^ 2.\nexponent<u32> := 2\n~d<m> := 10\n~> tick {{ d += 1<m> }}\nx := {expression}\nx"
        );
        assert_eq!(
            semantic_key(&source, opt),
            semantic_key("a<(m ^ 2)_f64> := 100\na", opt)
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(100.)));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(121.)));
        });
    }
    let row = |a, b| {
        Data::Matrix(Box::new([
            Data::F32(F32Bits::from_f32(a)),
            Data::F32(F32Bits::from_f32(b)),
        ]))
    };
    for (decl, expr, kind, initial, after) in [
        (
            "~d<cm_u32> := 10\n~> tick { d = 20<cm> }",
            "x<(m ^ 2)_r64> := d ^ 2",
            "x<(m ^ 2)_r64> := 0",
            fraction(1, 100),
            fraction(1, 25),
        ),
        (
            "~d<m_u32> := 10\n~> tick { d = 20<m> }",
            "x := d ^ -1",
            "x<(1 / m)_r64> := 0",
            fraction(1, 10),
            fraction(1, 20),
        ),
        (
            "~d<[cm_f32]:1,2> := [10 20]\n~> tick { d[2] = 30<cm> }",
            "x := d ^ 2",
            "x<[(cm ^ 2)_f32]:1,2> := [0 0]",
            row(100., 400.),
            row(100., 900.),
        ),
        (
            "~d<ft_cr64> := 3<ft> + 4i<ft>\n~> tick { d = 1<ft> + 2i<ft> }",
            "x := d ^ 2",
            "x<(ft ^ 2)_cr64> := 0",
            Data::Tuple(Box::new([fraction(-7, 1), fraction(24, 1)])),
            Data::Tuple(Box::new([fraction(-3, 1), fraction(4, 1)])),
        ),
    ] {
        let source = format!("{decl}\n{expr}\nx");
        assert_eq!(
            semantic_key(&source, opt),
            semantic_key(&format!("{kind}\nx"), opt),
            "{source}"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), initial, "{source}");
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), after, "{source}");
        });
    }
}

#[test]
fn ordinary_powers_survive_an_unrelated_declaration() {
    cpu(ordinary);
}

pub fn ordinary(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "tag<m> := 1\n"] {
        for (expr, value) in [
            ("2 ^ 3", Data::F64(F64Bits::from_f64(8.))),
            ("2.0 ^ -2.0", Data::F64(F64Bits::from_f64(0.25))),
            ("4.0 ^ 0.5", Data::F64(F64Bits::from_f64(2.))),
            ("1/2 ^ 2<i32>", fraction(1, 4)),
            ("2u32 ^ 3", Data::U32(8)),
            ("2f32 ^ 3", Data::F32(F32Bits::from_f32(8.))),
        ] {
            let source = format!("{prefix}x := {expr}\nx");
            on_routes(ex, opt, &source, |rt| {
                assert_eq!(output(rt), value, "{source}")
            });
        }
        let source = format!("{prefix}~n<f64> := 2\n~> tick {{ n = 3.0 }}\nx := 10 ^ n\nx");
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(100.)));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(1000.)));
        });
    }
}

#[test]
fn power_failures_keep_the_last_published_value() {
    cpu(failures);
}

pub fn failures(ex: &GraphNumericBackend, opt: Optimizations) {
    rejects(opt, "d<m> := 10\nx := d ^ 2<s>", "integer exponent");
    rejects(
        opt,
        "d<m> := 10\n~n<u32> := 2\nx := d ^ n",
        "fixed integer exponent",
    );
    rejects(
        opt,
        "d<m> := 10\n~n<u32> := 2\n~> tick { n += 1u32 }\nx := d ^ n",
        "fixed integer exponent",
    );
    rejects(opt, "d<m> := 0\nx := d ^ -1", "negative power of zero");
    rejects(opt, "d<m_u8> := 16\nx := d ^ 2", "overflow");
    let source = r#"bad(x<m_u8>) => <m_u8> := 16<m>.
good(x<m_u8>) => <m_u8> := 12<m>.
<+ bad
<+ good
~pick<m_u8 => m_u8> := bad
~d<m_u8> := 15
~> tick { d = pick(d) }
out := d ^ 2
out"#;
    on_routes(ex, opt, source, |rt| {
        assert_eq!(output(rt), Data::U8(225));
        for _ in 0..2 {
            let error = rt.step_active_program().unwrap_err();
            assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
            assert_eq!(output(rt), Data::U8(225));
            assert_eq!(rt.resident_staged_effect_count(), Some(0));
        }
        rt.select_callback("pick", "main", "good").unwrap();
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), Data::U8(144));
    });
}

#[test]
fn a_live_integer_cannot_replace_the_fixed_power_witness() {
    use mech_engine::{
        ArtifactBuildError, ArtifactSource, BindingDeclaration, ProgramArtifactDraft,
    };
    let source = "~d<m_i32> := 2\n~> tick { d += 1<m> }\nx := d ^ 2i32\nx";
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let product = builder()
            .build_compiler()
            .unwrap()
            .with_graph_optimizations(opt)
            .compile_source_artifact(source)
            .unwrap();
        let bytes = mech_engine::encode_program_artifact_bytecode_v1(product.artifact()).unwrap();
        let graph = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
        let node = graph
            .nodes()
            .iter()
            .find(|n| {
                n.as_operation()
                    .is_some_and(|o| o.operation.canonical_name() == "core/quantity-power")
            })
            .unwrap();
        let mut draft = ProgramArtifactDraft {
            schemas: graph.schemas().clone(),
            constants: graph.constants().clone(),
            contracts: graph.contracts().clone(),
            requirements: graph.requirements().clone(),
            inputs: graph.inputs().into(),
            slots: graph.slots().into(),
            nodes: graph.nodes().into(),
            bindings: graph.bindings().into(),
            outputs: graph.outputs().into(),
            constraints: graph.constraints().into(),
            compute_regions: graph.compute_regions().into(),
        };
        let start = node.input_bindings.start as usize;
        let BindingDeclaration::Input {
            source: base @ ArtifactSource::Slot(_),
            ..
        } = draft.bindings[start]
        else {
            panic!("expected a live base")
        };
        let BindingDeclaration::Input { source: proof, .. } = &mut draft.bindings[start + 2] else {
            panic!("missing proof")
        };
        assert!(matches!(proof, ArtifactSource::Constant(_)));
        *proof = base;
        let error = draft
            .finalize()
            .err()
            .expect("accepted live exponent as the unit proof");
        assert!(
            matches!(error, ArtifactBuildError::InvalidControl {
            node: id, reason: "integer power requires a fixed i32 witness"
        } if id == node.node),
            "{error:?}"
        );
    }
}

#[test]
fn exponent_evidence_is_lexical_and_rounded_at_the_power() {
    cpu(boundaries);
}

pub fn boundaries(ex: &GraphNumericBackend, opt: Optimizations) {
    let f = |bits| Data::F64(F64Bits::from_bits(bits));
    for (rhs, result) in [("2", "x<m> := 20"), ("2<m>", "x<(m ^ 2)_f64> := 20")] {
        let source = format!("d<m> := 10\nx := d * {rhs}\nx");
        assert_eq!(
            semantic_key(&source, opt),
            semantic_key(&format!("{result}\nx"), opt)
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(20.)))
        });
    }
    let plain = "d<m> := 0\nout := d ^ 0\nout";
    assert_eq!(optional_semantic_key(plain, opt), None);
    on_routes(ex, opt, plain, |rt| {
        assert_eq!(output(rt), f(0x3ff0_0000_0000_0000))
    });
    // Cube of the represented 0.3, rounded once. Rounding an intermediate
    // square would give 0x3f9ba5e353f7ced9. An odd power preserves -0.
    let cube = "~d<m> := 0.3\n~> tick { d = -0.0<m> }\nout := d ^ 3\nout";
    assert_eq!(
        semantic_key(cube, opt),
        semantic_key("volume<(m ^ 3)_f64> := 0\nvolume", opt)
    );
    on_routes(ex, opt, cube, |rt| {
        assert_eq!(output(rt), f(0x3f9b_a5e3_53f7_ced8));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), f(0x8000_0000_0000_0000));
    });
    let source = r#"reciprocal(x<m_u32>) => <(1 / m)_r64>
  ├ * if x > 0 => x ^ -1
  └ * => 0.
~d<m_u32> := 0
~> tick { d = 4<m> }
out := reciprocal(d)
out"#;
    on_routes(ex, opt, source, |rt| {
        assert_eq!(output(rt), fraction(0, 1));
        rt.step_active_program().unwrap();
        assert_eq!(output(rt), fraction(1, 4));
    });
    let source = r#"~d<m> := 10
~a<(m ^ 2)_f64> := 0
~> tick {
  d += 1<m>
  a = d ^ 2
}
a"#;
    on_routes(ex, opt, source, |rt| {
        for x in [121., 144.] {
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::F64(F64Bits::from_f64(x)));
        }
    });
    for (source, reason) in [
        ("d<m> := 10\narea<m> := d ^ 2", "incompatible dimensions"),
        ("d<m> := 1e308\np := d ^ 2", "floating overflow"),
        ("~d<m> := 2\n~> tick { d ^= 2 }", "incompatible dimensions"),
    ] {
        rejects(opt, source, reason);
    }
}
