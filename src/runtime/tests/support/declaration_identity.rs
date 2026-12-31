//! Keep the kind argument distinct from a value of that kind at each call site.
use super::*;

const CHOOSE: &str = "chosen(t<<*T>>, value<T>) => <T> := value.";
const WITNESS: &str = "witness(t<<*T>>) => <<T>> := t.";

#[test]
fn each_specialization_binds_the_passed_kind() {
    cpu(kind_arguments)
}

pub fn kind_arguments(ex: &GraphNumericBackend, opt: Optimizations) {
    let program = r#"small := chosen(<u8>, 5u8)
large := chosen(<u64>, 9007199254740993u64)
out := (small, large)
out"#;
    for prefix in ["", "distance<m> := 1\n"] {
        let src = format!("{prefix}{CHOOSE}\n{program}");
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(
                output(rt),
                Data::Tuple(Box::new([Data::U8(5), Data::U64(9007199254740993)]))
            );
        });
    }
}

#[test]
fn a_named_kind_crosses_a_decoded_signature() {
    cpu(imported_kinds)
}

pub fn imported_kinds(ex: &GraphNumericBackend, opt: Optimizations) {
    let source = format!("{CHOOSE}\n{WITNESS}\n<+ chosen\n<+ witness");
    let program = r#"+> helpers/{chosen, witness}
t<<u8>> := <u8>
x := chosen(witness(t), 5u8)
x"#;
    on_modules(
        ex,
        opt,
        program,
        Default::default(),
        &[("helpers", &source)],
        |rt| {
            assert_eq!(output(rt), Data::U8(5));
        },
    );
}

#[test]
fn a_kind_is_not_an_inhabitant() {
    cpu(|_, opt| {
        for (bad, why) in [
            (
                "chosen(5u8, 5u8)",
                "argument 1 of chosen: expected <<u8>>, found <u8>",
            ),
            ("chosen(<u8>, <u8>)", "conflicting kind arguments"),
            ("chosen(<u8>, true)", "conflicting kind arguments"),
        ] {
            rejects(opt, &format!("{CHOOSE}\nout := {bad}"), why);
        }
    });
}

#[test]
fn kind_parameter_checks_the_unit() {
    cpu(|ex, opt| {
        let source = format!("{CHOOSE}\nd<m> := chosen(<ft>, 100<ft>)\nd");
        on_routes(ex, opt, &source, |rt| assert_eq!(output(rt), bits(30.48)));
        rejects(
            opt,
            &source.replace("100<ft>", "100<s>"),
            "conflicting kind arguments for 'T'",
        );
    });
}

#[test]
fn kind_results_keep_dimensions_and_argument_roles() {
    cpu(returned_kind)
}

pub fn returned_kind(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::{
        DimensionExpr, KindExpr,
        snapshot::{ReifiedKind, ReifiedTypeDraft},
    };
    let src = format!("{WITNESS}\nwitness(<[u8]:2,3>)");
    on_routes(ex, opt, &src, |rt| {
        let Data::Type(ReifiedTypeDraft::CanonicalKind(bytes)) = output(rt) else {
            panic!("a checked kind value must survive publication")
        };
        let ty = ReifiedKind::from_canonical_bytes(bytes).unwrap();
        let (kind, dims, paths) = ty.decoded_closed_kind().unwrap();
        let KindExpr::Matrix {
            element,
            dimensions,
        } = kind
        else {
            panic!("expected a matrix kind")
        };
        assert!(dims.is_empty());
        assert_eq!(
            dimensions.as_ref(),
            &[DimensionExpr::Constant(2), DimensionExpr::Constant(3)]
        );
        let KindExpr::Named(id) = *element else {
            panic!("expected a named scalar")
        };
        assert_eq!(paths[&id].segments(), &["mech", "builtin", "scalar", "u8"]);
    });
}

#[test]
fn kind_value_identity_includes_units_and_representation() {
    cpu(|ex, opt| {
        let src = format!(
            "{WITNESS}\n<length> := <m_f64>\na := witness(<m>)\nb := witness(<length>)\nc := witness(<ft_f64>)\nd := witness(<m_f32>)\n(a,b,c,d)"
        );
        on_routes(ex, opt, &src, |rt| {
            let Data::Tuple(items) = output(rt) else {
                panic!("expected four kind values")
            };
            assert_eq!(items.len(), 4);
            assert!(items.iter().all(|v| matches!(v, Data::Type(_))));
            assert_eq!(items[0], items[1]);
            assert_ne!(items[0], items[2]);
            assert_ne!(items[0], items[3]);
        });
    })
}

#[test]
fn an_imported_kind_value_carries_an_identity_without_its_representation() {
    cpu(nominal_kinds)
}

pub fn nominal_kinds(ex: &GraphNumericBackend, opt: Optimizations) {
    use mech_core::{
        KindExpr,
        snapshot::{ReifiedKind, ReifiedTypeDraft},
    };
    let declaration = "<token!> ::= <u64>\n<+ <token>";
    let relay = "+> original/{<token>}\n<alias> := <token>\n<+ <alias>";
    let modules = [
        ("original", declaration),
        ("relay", relay),
        ("other", declaration),
    ];
    let src = format!(
        "+> original/{{<token>}}\n+> relay/{{<alias>}}\n+> other\n{WITNESS}\na := witness(<token>)\nb := witness(<alias>)\nc := witness(<other/token>)\n(a,b,c)"
    );
    on_modules(ex, opt, &src, Default::default(), &modules, |rt| {
        let Data::Tuple(items) = output(rt) else {
            panic!("expected kind values")
        };
        assert_eq!(items[0], items[1]);
        assert_ne!(items[0], items[2]);
        let Data::Type(ReifiedTypeDraft::CanonicalKind(bytes)) = &items[0] else {
            panic!("expected reified kind")
        };
        let (expr, _, paths) = ReifiedKind::from_canonical_bytes(bytes.clone())
            .unwrap()
            .decoded_closed_kind()
            .unwrap();
        let KindExpr::Named(id) = expr else {
            panic!("expected nominal identity")
        };
        assert_eq!(
            paths[&id].segments(),
            &["mech", "nominal", "original/token"]
        );
    });
}

#[test]
fn identity_preserves_a_kind_argument_as_a_value() {
    cpu(|ex, opt| {
        let src = format!("same(x<*T>) => <T> := x.\n{CHOOSE}\nchosen(same(<u8>), 5u8)");
        on_routes(ex, opt, &src, |rt| assert_eq!(output(rt), Data::U8(5)));
    });
}
