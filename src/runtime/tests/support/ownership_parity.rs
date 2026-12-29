//! Public graph controls for observing, transferring and restoring owners.
use super::*;

const ENCODER: &str = r#"<encoder!> ::= <{
  position<u64>
  dictionary<[u8]>
}>
<compressor> := <encoder>
position(e<encoder>) => <u64> := e.position.
finish(e<encoder!>) => <u64> := e.position.
pass(e<encoder!>) => <encoder> := e."#;

const TRANSFER: &str = r#"original<compressor> := encoder({position: 7u64, dictionary: [1u8 2u8]})
before := position(original)
next := pass(original)
after := finish(next)
result := before + after
result"#;

#[test]
fn observations_end_before_transfer_through_a_nominal_alias() {
    cpu(|executor, options| {
        let source = format!("{ENCODER}\n{TRANSFER}");
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::U64(14));
        });
        rejects(
            options,
            &source.replace("pass(e<encoder!>", "pass(e<encoder>"),
            "cannot transfer observed e. Mark its input kind with !",
        );
        rejects(
            options,
            &source.replace("finish(next)", "finish(original)"),
            "stale owner original, transferred on line 11 to pass",
        );
        rejects(
            options,
            &source.replace("before + after", "position(next)"),
            "stale owner next, transferred on line 12 to finish",
        );
        let moved = source
            .replace(
                "before := position",
                "active := original\nbefore := position",
            )
            .replace("pass(original)", "pass(active)");
        rejects(
            options,
            &moved,
            "stale owner original, transferred on line 10 to active",
        );
    });
}

#[test]
fn transfer_markers_constrain_declarations_and_entry_even_for_unused_arguments() {
    cpu(|executor, options| {
        let source = format!("{ENCODER}\n{TRANSFER}").replace(
            "finish(e<encoder!>) => <u64> := e.position.",
            "finish(e<compressor!>) => <u64> := 99u64.",
        );
        on_routes(executor, options, &source, |rt| {
            assert_eq!(output(rt), Data::U64(106));
        });
        rejects(
            options,
            &source.replace("before + after", "position(next)"),
            "stale owner next, transferred on line 12 to finish",
        );
        for (from, to) in [
            ("original<compressor>", "original<compressor!>"),
            ("=> <encoder>", "=> <encoder!>"),
            ("<compressor> :=", "<compressor!> :="),
            ("<compressor> := <encoder>", "<compressor> := <encoder!>"),
        ] {
            rejects(
                options,
                &source.replace(from, to),
                "transfer marker requires a function input or an affine declaration",
            );
        }
    });
}

#[test]
fn a_failed_successor_is_discarded_before_retrying_the_retained_owner() {
    cpu(|executor, options| {
        let program = r#"advance(e<encoder!>) => <encoder> :=
  encoder({position: e.position + 1u64, dictionary: e.dictionary}).
half(n<m_u32>) => <m_u32> := n / 2.
whole(n<m_u32>) => <m_u32> := n.
<+ half
<+ whole
~scale<m_u32 => m_u32> := half
~owner<compressor> := encoder({position: 7u64, dictionary: [1u8 2u8]})
~distance<m_u32> := 10
~> tick {
  owner = advance(owner)
  distance = scale(distance)
}
seen := position(owner)
seen"#;
        let source = format!("{ENCODER}\n{program}");
        rejects(
            options,
            &source.replace("owner = advance", "next := advance"),
            "retained owner owner needs a successor before commit",
        );
        on_routes(executor, options, &source, |rt| {
            let verify = |rt: &mech_runtime::MechRuntime, position, distance| {
                assert_eq!(output(rt), Data::U64(position));
                assert!(rt.root_symbol_value("owner").is_err());
                assert_eq!(
                    rt.root_symbol_value("distance")
                        .unwrap()
                        .value()
                        .canonical_data_draft()
                        .unwrap(),
                    Data::U32(distance)
                );
            };
            verify(rt, 7, 10);
            rt.step_active_program().unwrap();
            verify(rt, 8, 5);
            for _ in 0..2 {
                let err = rt.step_active_program().unwrap_err();
                assert!(format!("{err:?}").contains("Arithmetic"), "{err:?}");
                verify(rt, 8, 5);
            }
            rt.select_callback("scale", "main", "whole").unwrap();
            rt.step_active_program().unwrap();
            verify(rt, 9, 5);
        });
    });
}
