use crate::native_artifact::{
    NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
};
use std::collections::BTreeSet;

#[test]
fn compact_outer_phase_uses_source_ordered_folds_and_exact_cold_exports() {
    let config =
        NativeCompilerConfiguration::capture([("MECH_COMPACT_SOURCE_WORK".into(), "1".into())]);
    let catalog = mech_stdlib::source_catalog();
    for (source, expected) in [
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/native/compact-periodic-fold.mec"
            )),
            1,
        ),
        (
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/tests/fixtures/polybench/cholesky.mec"
            )),
            2,
        ),
    ] {
        for artifact in super::artifacts(source) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, true, None,
            )
            .unwrap();
            let phases = meta["numeric_phases"].as_array().unwrap();
            let [phase] = &phases[..] else {
                panic!("expected one enclosing phase: {phases:?}")
            };
            let folds = phase["ordered_folds"].as_array().unwrap();
            assert_eq!(folds.len(), expected);
            let decisions = meta["compact_phase_admission"].as_array().unwrap();
            let selected = decisions
                .iter()
                .find(|d| d["header"] == phase["header"])
                .unwrap();
            assert_eq!(selected["selected"], true);
            let covered: BTreeSet<_> = selected["covered_sites"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| n.as_u64().unwrap())
                .collect();
            let exits: BTreeSet<_> = selected["cold_exits"]
                .as_array()
                .unwrap()
                .iter()
                .map(|exit| {
                    assert_eq!(exit["kind"], "Unsupported");
                    assert_eq!(exit["retire_carrier"], false);
                    exit["to"].as_u64().unwrap()
                })
                .collect();
            let handoffs: BTreeSet<_> = phase["private_fixed_nested"]["cold_exports"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| {
                    assert!(e["scalar_words"].as_u64().unwrap() > 0);
                    assert!(e["owner_outputs"].as_u64().unwrap() > 0);
                    e["site"].as_u64().unwrap()
                })
                .collect();
            let entries: BTreeSet<_> = folds
                .iter()
                .map(|fold| {
                    assert!(covered.contains(&fold["source_header"].as_u64().unwrap()));
                    let entry = fold["site"].as_u64().unwrap();
                    assert!(covered.contains(&entry));
                    entry
                })
                .collect();
            assert_eq!(entries, exits);
            assert_eq!(entries, handoffs);
        }
    }
}
