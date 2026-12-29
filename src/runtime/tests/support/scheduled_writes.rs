//! A selected callback changes the denominator while its shape stays fixed.
//! A failed quotient must keep the first write private and skip the second.
use super::*;
use mech_core::{ValueDataDraft as Data, snapshot::F64Bits};

const SOURCE: &str = r#"+> @out := cli/stdout
safe(x<f64>) => <[f64]:1,3> := [3 1 -1].
both(x<f64>) => <[f64]:1,3> := [3 0.5 0].
zero(x<f64>) => <[f64]:1,3> := [3 0 0.5].
<+ safe
<+ both
<+ zero
~pick<f64 => [f64]:1,3> := safe
~v<[f64]:1,3> := [1 1e308 0]
~> tick {
  @out/line <- "start"
  v = v / pick(0.0)
  @out/line <- "done"
}
v"#;

fn row(first: f64, last: f64) -> Data {
    Data::Matrix(
        [first, 1e308, last]
            .into_iter()
            .map(|n| Data::F64(F64Bits::from_f64(n)))
            .collect(),
    )
}

#[test]
fn selected_quotient_retains_state_and_orders_writes() {
    for opt in [Optimizations::NONE, Optimizations::ALL] {
        let ex = GraphNumericBackend::new(
            Some(Box::new(mech_engine::resident::ResidentBackend::default())),
            opt.lanes,
            opt.lanes,
        );
        scheduled_writes(&ex, opt);
    }
}

pub(crate) fn scheduled_writes(ex: &GraphNumericBackend, opt: Optimizations) {
    writer_routes(ex, opt, SOURCE, true, |rt, sink, _| {
        let schedule = |failed: bool| {
            let stats = ex.stats();
            assert_eq!(stats.calls[3], 1, "{stats:?}");
            assert_eq!(
                stats.hoisted_lanes,
                if opt.lanes { 2 } else { 0 },
                "{stats:?}"
            );
            assert_eq!(
                stats.binary_plans,
                if opt.lanes {
                    1
                } else if failed {
                    2
                } else {
                    3
                },
                "{stats:?}"
            );
        };
        ex.reset_stats();
        rt.step_active_program().unwrap();
        schedule(false);
        let first = rt.root_symbol_value("v").unwrap();
        assert_eq!(
            first.value().canonical_data_draft().unwrap(),
            row(1.0 / 3.0, -0.0)
        );
        assert_eq!(sink.0.lock().unwrap().concat(), "start\ndone\n");
        for selected in ["both", "zero"] {
            rt.select_callback("pick", "main", selected).unwrap();
            for _ in 0..2 {
                ex.reset_stats();
                let error = rt.step_active_program().unwrap_err();
                assert!(format!("{error:?}").contains("Arithmetic"), "{error:?}");
                let why = ex.take_error().expect("first arithmetic fault");
                let expected = match (selected, ex.name()) {
                    ("zero", _) => "division by zero",
                    ("both", "native") => "non-finite floating value",
                    _ => "floating overflow",
                };
                assert!(why.contains(expected), "{} {selected}: {why}", ex.name());
                if ex.name() == "native" {
                    assert!(why.ends_with("at element 2"), "{selected} {why}");
                }
                schedule(true);
                assert_eq!(rt.resident_staged_effect_count(), Some(1));
                assert_eq!(rt.root_symbol_value("v").unwrap(), first);
                assert_eq!(sink.0.lock().unwrap().concat(), "start\ndone\n");
            }
        }
        rt.select_callback("pick", "main", "safe").unwrap();
        ex.reset_stats();
        rt.step_active_program().unwrap();
        schedule(false);
        assert_eq!(
            rt.root_symbol_value("v")
                .unwrap()
                .value()
                .canonical_data_draft()
                .unwrap(),
            row((1.0 / 3.0) / 3.0, 0.0)
        );
        assert_eq!(
            first.value().canonical_data_draft().unwrap(),
            row(1.0 / 3.0, -0.0)
        );
        assert_eq!(
            sink.0.lock().unwrap().concat(),
            "start\ndone\nstart\ndone\n"
        );
    });
}
