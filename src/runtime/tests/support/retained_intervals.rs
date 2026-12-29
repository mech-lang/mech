//! A stored integer and the witnesses of its interval have independent
//! versions. Both can be state, even when the candidate stays unchanged.
use super::*;

#[test]
fn changing_either_side_rechecks_the_retained_interval() {
    cpu(retained)
}

pub fn retained(ex: &GraphNumericBackend, opt: Optimizations) {
    for (range, first, width, handler, active, recovery, expected, after) in [
        ("1..=w", 3, 4, "w = step(w)", "dec", "hold", 3, 3),
        ("1..w + 1", 3, 4, "w = step(w)", "dec", "hold", 3, 3),
        ("w..=8", 3, 2, "w = step(w)", "inc", "hold", 3, 3),
        ("1..=w", 2, 3, "v = step(v)", "inc", "dec", 3, 2),
        ("1..=w", 2, 3, "v += step(0u64)", "inc", "hold", 3, 3),
        // No read observes the old candidate when the width shrinks. The replacement
        // re-establishes the bound before publication.
        (
            "1..=w",
            4,
            4,
            "w = step(w)\n  v = 3u64",
            "dec",
            "hold",
            3,
            3,
        ),
    ] {
        let src = format!(
            r#"inc(x<u64>) => <u64> := x + 1u64.
dec(x<u64>) => <u64> := x - 1u64.
hold(x<u64>) => <u64> := x.
<+ inc
<+ dec
<+ hold
~step<u64 => u64> := {active}
~w<u64> := {width}
~v<u64:{range}> := {first}
~> tick {{
  {handler}
}}
v"#
        );
        on_routes(ex, opt, &src, |rt| {
            assert_eq!(output(rt), Data::U64(first));
            rt.step_active_program().unwrap();
            for _ in 0..2 {
                let fail = rt.step_active_program().unwrap_err();
                assert!(
                    format!("{fail:?}").contains("LexicalIntegrity"),
                    "{fail:?} for {src}"
                );
                assert_eq!(output(rt), Data::U64(expected));
                assert_eq!(
                    rt.root_symbol_value("w")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    Data::U64(3)
                );
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
            rt.select_callback("step", "main", recovery).unwrap();
            rt.step_active_program().unwrap();
            assert_eq!(output(rt), Data::U64(after));
        });
    }
}

#[test]
fn an_invalid_store_cannot_be_hidden_by_a_second_update() {
    cpu(overwritten)
}
pub fn overwritten(ex: &GraphNumericBackend, opt: Optimizations) {
    for body in [
        "v = 5u64\n  v = 1u64",
        "v += 2u64\n  v -= 2u64",
        "w = 2u64\n  old := v\n  v = 1u64",
    ] {
        let src = format!("~w<u64> := 4\n~v<u64:1..=w> := 3\n~> tick {{\n  {body}\n}}\nv");
        on_routes(ex, opt, &src, |rt| {
            for _ in 0..2 {
                let fail = rt.step_active_program().unwrap_err();
                assert!(format!("{fail:?}").contains("LexicalIntegrity"), "{fail:?}");
                assert_eq!(output(rt), Data::U64(3));
                assert_eq!(rt.resident_staged_effect_count(), Some(0));
            }
        });
    }
}

#[test]
fn an_invalid_retained_seed_fails_before_first_publication() {
    cpu(seed)
}
pub fn seed(ex: &GraphNumericBackend, opt: Optimizations) {
    for source in [
        "~w<u64> := 2\n~v<u64:1..=w> := 3\n~> tick { v = 1u64 }\nv",
        "~w<u64> := 4\n~v<u64:w..=8> := 3\n~> tick { w = 1u64 }\nv",
    ] {
        for prefix in ["", "unrelated<m> := 1\n"] {
            rejects_activation(
                ex,
                opt,
                &format!("{prefix}{source}"),
                &[],
                "LexicalIntegrity",
            );
        }
    }
}

#[test]
fn a_new_candidate_does_not_revalidate_the_seed() {
    cpu(candidate)
}

pub fn candidate(ex: &GraphNumericBackend, opt: Optimizations) {
    for prefix in ["", "unrelated<m> := 1\n"] {
        for (initial, range, update, want) in [
            (4, "1..=w", "w -= 1u64\n  v = w", [3, 2]),
            (4, "w..=9", "w += 1u64\n  v = w", [5, 6]),
        ] {
            let src = format!(
                "{prefix}~w<u64> := 4\n~v<u64:{range}> := {initial}\n~> tick {{\n  {update}\n}}\nv"
            );
            on_routes(ex, opt, &src, |rt| {
                assert_eq!(output(rt), Data::U64(initial));
                for value in want {
                    rt.step_active_program().unwrap();
                    assert_eq!(output(rt), Data::U64(value));
                }
            });
        }
    }
}
