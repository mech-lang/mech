//! Whole ordinary call with three current matrices and all three returned matrices.
use super::*;

include!("gram_oracle.rs");

pub(super) fn run() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [role, rest @ ..] = args.as_slice() else {
        panic!("missing ordinary call");
    };
    assert_eq!(role, "whole");
    let mode = rest.first().map(String::as_str).unwrap_or("sample");
    assert!(matches!(mode, "check" | "changed" | "sample"));
    #[cfg(all(automatic_storage, allocation_probe))]
    assert_ne!(mode, "sample");
    let mut bindings = Bindings::new();
    let labels: &[&str] = if mode == "changed" {
        &["warm", "changed", "retry"]
    } else {
        &["warm", "actual"]
    };
    for &label in labels {
        bindings.restore();
        let changed = label == "changed";
        for ((cells, &(offset, _, _, _)), &(oracle_offset, values)) in
            bindings.arrays.iter_mut().zip(MATRICES).zip(CHANGED_INPUTS)
        {
            assert_eq!(offset, oracle_offset);
            if changed {
                cells.copy_from_slice(values);
            }
        }
        let timed = label == "actual" && mode == "sample";
        if timed {
            flush_cache();
        }
        whole(
            label,
            &bindings,
            if changed { CHANGED_EXPECTED } else { EXPECTED },
            timed,
        );
        for ((cells, &(_, _, _, original)), &(_, changed_input)) in
            bindings.arrays.iter().zip(MATRICES).zip(CHANGED_INPUTS)
        {
            assert_eq!(cells, if changed { changed_input } else { original });
        }
    }
}
