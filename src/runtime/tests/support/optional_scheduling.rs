//! A filter can change which divisions are safe without changing its width.
//! Compare grouping after selection with a division inside the live guard.
use super::super::sample_feed::{SampleFeed, one};
use super::*;

const FEED: SampleFeed = SampleFeed {
    base: "sensor://scheduling/input",
    fields: &["selector"],
};
const INPUTS: &str = r#"+> sequence
@feed := sensor://scheduling/input{:read(selector<f64>)}
s := @feed/selector
~a<[f64]:1,6> := [1 1e308 3 1 0 4]
~b<[f64]:1,6> := [3 0.5 0 -2 -1 5]
mask<[bool]:1,6> := [(s >= 0.0) (s >= 2.0) (s >= 1.0) (s < 2.0) (s < 1.0) (s < 0.0)]"#;

const ROWS: &str = r#"xs := [a[i] | i <- 1..=a_length, mask[i]]
ys := [b[i] | i <- 1..=b_length, mask[i]]
out := xs / ys
out"#;
const GUARDED: &str = r#"out := [a[i] / b[i] | i <- 1..=a_length, mask[i]]
out"#;

#[test]
fn live_selection_preserves_first_failure_and_recovery() {
    cpu(live_selection);
}

pub fn live_selection(ex: &GraphNumericBackend, opt: Optimizations) {
    for (body, rows) in [(ROWS, true), (GUARDED, false)] {
        let source = format!("{INPUTS}\n{body}");
        let grouped = rows && opt.lanes;
        on_host(
            ex,
            opt,
            &source,
            Default::default(),
            &[],
            Some(FEED),
            |rt| {
                let check_schedule = |failed: bool| {
                    let stats = ex.stats();
                    // Every mask here selects exactly three lanes. Only the
                    // materialized operands admit a single three-lane plan.
                    let attempted = if failed { 2 } else { 3 };
                    assert_eq!(
                        stats.calls[3],
                        if rows { 1 } else { attempted },
                        "{body} {stats:?}"
                    );
                    assert_eq!(
                        stats.binary_plans,
                        if grouped { 1 } else { attempted },
                        "{body} {stats:?}"
                    );
                    assert_eq!(
                        stats.hoisted_lanes,
                        if grouped { 2 } else { 0 },
                        "{body} {stats:?}"
                    );
                    if !failed {
                        assert_eq!(stats.host_lanes + stats.dispatched_lanes, 3);
                    }
                };

                ex.reset_stats();
                one(FEED, rt, 0.5).unwrap(); // [1, 4, 5]
                assert_row(rt, &[1.0 / 3.0, -0.5, -0.0]);
                check_schedule(false);
                let pinned = rt.program_output_value().unwrap().unwrap();
                let first = output(rt);
                let before = rt.program_execution_info();
                // [1, 2, 3] overflows before the zero divisor. [1, 3, 4]
                // skips that overflow and faults on the divisor instead.
                for (attempt, s) in [2.0, 2.0, 1.0, 1.0].into_iter().enumerate() {
                    ex.reset_stats();
                    let err = one(FEED, rt, s).expect_err("second selected division must fail");
                    assert!(err.kind_message().contains("Arithmetic"), "{err:?}");
                    let why = ex.take_error().expect("missing first failing division");
                    let expected = match (s == 1.0, ex.name()) {
                        (true, _) => "division by zero",
                        (false, "native") => "non-finite floating value",
                        (false, _) => "floating overflow",
                    };
                    assert!(why.contains(expected), "{} {body} {s}: {why}", ex.name());
                    if ex.name() == "native" {
                        // A scalar body performs a distinct operation for each
                        // iteration. An unbatched row still has one lane order.
                        let lane = if rows { 2 } else { 1 };
                        assert!(why.ends_with(&format!("at element {lane}")), "{body} {why}");
                    }
                    check_schedule(true);
                    assert_eq!(output(rt), first);
                    assert_eq!(rt.resident_staged_effect_count(), Some(0));
                    let now = rt.program_execution_info();
                    assert_eq!(now.resident_accepted_turns, before.resident_accepted_turns);
                    assert_eq!(
                        now.resident_rejected_turns,
                        before.resident_rejected_turns + attempt as u64 + 1
                    );
                }
                ex.reset_stats();
                one(FEED, rt, -1.0).unwrap(); // [4, 5, 6]
                assert_row(rt, &[-0.5, -0.0, 4.0 / 5.0]);
                check_schedule(false);
                assert_eq!(
                    rt.program_execution_info().resident_accepted_turns,
                    before.resident_accepted_turns + 1
                );
                assert_eq!(pinned.value().canonical_data_draft().unwrap(), first);
            },
        );
    }
}
