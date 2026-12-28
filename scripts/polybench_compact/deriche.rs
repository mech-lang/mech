//! Keep the measured ordinary call shared with the normal owned-result and prepared actors.
use super::*;

include!("deriche_oracle.rs");

pub(super) fn run() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [role, rest @ ..] = args.as_slice() else {
        panic!("missing ordinary-call role");
    };
    assert!(matches!(role.as_str(), "whole" | "prepared"));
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
        let [image] = bindings.arrays.as_mut_slice() else { unreachable!() };
        let [(_, _, _, original)] = MATRICES else { unreachable!() };
        let (input, expected) = if label == "changed" {
            image.copy_from_slice(CHANGED_INPUT);
            (CHANGED_INPUT, CHANGED_OUTPUT)
        } else {
            (*original, EXPECTED)
        };
        let timed = label == "actual" && mode == "sample";
        if role == "whole" {
            if timed { flush_cache(); }
            whole(label, &bindings, expected, timed);
        } else {
            ordinary_prepared::prepared(label, &bindings, expected, timed);
        }
        assert_eq!(bindings.arrays[0], input);
    }
}
