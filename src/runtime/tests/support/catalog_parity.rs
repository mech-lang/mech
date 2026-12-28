//! Source declarations and receiver projections use the installed catalog.
use super::*;

#[test]
fn installed_catalog_does_not_depend_on_an_unrelated_quantity() {
    cpu(calls);
}

pub fn calls(ex: &GraphNumericBackend, opt: Optimizations) {
    let float = |x| Data::F64(F64Bits::from_f64(x));
    for prefix in ["", "tag<m> := 1\n"] {
        for (program, expected) in [
            ("x := math/add(3.0, 4.0)", float(7.)),
            ("x := compare/eq(3.0, 4.0)", Data::Bool(false)),
            ("x := logic/not(false)", Data::Bool(true)),
            ("a := [1.0 2.0 3.0]\nx := matrix/dot(a, a)", float(14.)),
            ("x := sequence/length([1 2])", Data::U64(2)),
            (
                "+> text\ns := \"µ\"\nx := text/byte-length(s)",
                Data::U64(2),
            ),
            ("+> stats\nx := stats/sum([1.0 2.0 3.0])", float(6.)),
            ("+> stats/*\nx := sum([1.0 2.0 3.0])", float(6.)),
            ("+> stats/{sum}\nx := sum([1.0 2.0 3.0])", float(6.)),
            (
                "+> reduce := stats/sum\nx := reduce([1.0 2.0 3.0])",
                float(6.),
            ),
            (
                "+> reduce := stats/sum\na := [1.0 2.0 3.0]\nx := a_sum",
                float(6.),
            ),
        ] {
            let src = format!("{prefix}{program}\nx");
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), expected, "{src}")
            });
        }
        let source = format!("{prefix}x := math/add([1.0 2.0], [4.0 6.0])\nx");
        on_routes(ex, opt, &source, |rt| assert_row(rt, &[5., 8.]));
        let source = format!(
            "{prefix}+> stats\n~a<[f64]:1,2> := [1 2]\n~> tick {{ a[1] = 4 }}\nx := stats/sum(a)\nx"
        );
        on_routes(ex, opt, &source, |rt| {
            assert_eq!(output(rt), float(3.));
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), float(6.));
        });
    }
    let module = "+> stats/sum\ntotal(x<[f64]:1,3>) => <f64> := sum(x).\n<+ total";
    let source = "tag<m> := 1\n+> totals/total\nx := total([1.0 2.0 3.0])\nx";
    on_modules(
        ex,
        opt,
        source,
        Default::default(),
        &[("totals", module)],
        |rt| {
            assert_eq!(output(rt), float(6.));
        },
    );
}

#[test]
fn catalog_visibility_survives_linking() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        for prefix in ["", "tag<m> := 1\n"] {
            for program in [
                "x := compare/min(1.0, 2.0)",
                "x := math/sqrt(4.0)",
                "+> reduce := stats/sum\nx := stats/sum([3.0 4.0])",
            ] {
                rejects(opt, &format!("{prefix}{program}\nx"), "unknown-function");
            }
            rejects(
                opt,
                &format!("{prefix}+> stats/no-such-item\nx := 2\nx"),
                "unknown-function-import",
            );
        }
        rejects(
            opt,
            "+> math\na<m> := 4\nx := math/sqrt(a)\nx",
            "incompatible dimensions",
        );
    }
}

#[test]
fn linking_revalidates_the_actual_export_not_just_its_operation() {
    use mech_core::{
        FunctionCatalog, FunctionCatalogBuilder, FunctionExport, FunctionExposure, OperationId,
    };
    use mech_engine::{
        CanonicalSourceFrontend,
        draft16::{Module, Program},
    };
    use std::sync::Arc;

    let ordinary = mech_stdlib::source_catalog();
    let mut host = FunctionCatalogBuilder::from_catalog(&ordinary);
    host.insert_export(FunctionExport {
        operation: OperationId::from_name("stats/sum"),
        canonical_name: "stats/sum".into(),
        module: Some("example".into()),
        item: Some("total".into()),
        exposure: FunctionExposure::ModuleOnly,
    })
    .unwrap();
    let configured = Arc::new(host.build().unwrap());
    let src = "+> example/total\nx := total([1.0 2.0 3.0])\nx";
    let doc = mech_syntax::draft16::parse_document(src).unwrap();
    let module = Module::compile_with_catalog("test", src, &[], configured.clone()).unwrap();
    let mut program = Program::default();
    program.link(module).unwrap();
    let emit = |catalog| {
        CanonicalSourceFrontend::default().compile_checked_calls(&doc, &program, "test", catalog)
    };
    emit(configured).unwrap().compile_artifact().unwrap();
    let denied = emit(ordinary).err().expect("removed export");
    assert_eq!(denied.code, "source-semantics/unknown-function");
    assert!(denied.message.contains("stats/sum"), "{denied:?}");

    let empty = Arc::new(FunctionCatalog::empty());
    let err = Module::compile_with_catalog("test", "x := math/add(1,2)", &[], empty).unwrap_err();
    assert!(
        err.contains("unknown-function") && err.contains("math/add"),
        "{err}"
    );
}
