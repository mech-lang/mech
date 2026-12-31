use crate::native_artifact::{
    NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
};
use std::{fs, path::Path, process::Command};

#[test]
fn compact_product_views_compose_only_across_disjoint_admitted_phases() {
    let prefix = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/native/compact-phase-product-views.mec"
    ));
    let host =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/compact_phase_product_views.rs");
    let config = NativeCompilerConfiguration::capture([(
        "MECH_COMPACT_PROFILE_PHASE_CALLS".into(),
        "1".into(),
    )]);
    let catalog = mech_stdlib::source_catalog();
    let product = "product := a' ** b\n";
    let filtered = "filtered := #Sweep(s, gain<f64>, count<u64>, seed)\n";
    let output = "(product, filtered)\n";
    for (name, body, should_select) in [
        ("disjoint", format!("{product}{filtered}{output}"), true),
        ("before", format!("{filtered}{product}{output}"), true),
        (
            "escaping",
            format!("t := a'\nproduct := t ** b\n{filtered}(product, filtered, t)\n"),
            false,
        ),
        (
            "shared",
            format!("{product}filtered := #Sweep(s, gain<f64>, count<u64>, a)\n{output}"),
            false,
        ),
        (
            "phase-consumes-alias",
            format!(
                "t := a'\nsaved := t\nproduct := t ** b\nfiltered := #Sweep(s, gain<f64>, count<u64>, saved)\n{output}"
            ),
            false,
        ),
    ] {
        let source = format!("{prefix}{body}");
        for artifact in super::artifacts(&source) {
            let (object, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            assert_eq!(
                metadata["numeric_phases"].as_array().unwrap().len(),
                1,
                "{name}"
            );
            let decisions = metadata["transpose_product_views"].as_array().unwrap();
            assert_eq!(
                decisions.iter().filter(|v| v["selected"] == true).count(),
                usize::from(should_select),
                "{name}: {decisions:?}"
            );
            if name == "shared" {
                assert!(
                    decisions
                        .iter()
                        .any(|v| v["reason"] == "shared_writable_owner"),
                    "{decisions:?}"
                );
            }
            let temp = tempfile::tempdir().unwrap();
            let obj = temp.path().join("entry.o");
            let worker = temp.path().join("worker");
            fs::write(&obj, object).unwrap();
            let linked = Command::new("rustc")
                .args(["--edition=2024", "-C", "panic=abort"])
                .arg("-C")
                .arg(format!("link-arg={}", obj.display()))
                .arg(&host)
                .arg("-o")
                .arg(&worker)
                .output()
                .unwrap();
            assert!(
                linked.status.success(),
                "{}",
                String::from_utf8_lossy(&linked.stderr)
            );
            let ports = metadata["inputs"].as_array().unwrap();
            let offsets = ["left", "right", "samples", "initial", "gain", "count"].map(|key| {
                ports
                    .iter()
                    .find(|p| {
                        mech_engine::decode_source_input_name(p["name"].as_str().unwrap())
                            .as_deref()
                            == Some(key)
                    })
                    .map_or(usize::MAX, |p| p["input_offset"].as_u64().unwrap() as usize)
                    .to_string()
            });
            let run = Command::new(worker)
                .arg(name)
                .arg(metadata["input_words"].as_u64().unwrap().to_string())
                .arg(metadata["output_words"].as_u64().unwrap().to_string())
                .args(offsets)
                .output()
                .unwrap();
            assert!(
                run.status.success(),
                "{name}: {}",
                String::from_utf8_lossy(&run.stderr)
            );
        }
    }
}

#[test]
fn compact_gram_needs_an_unescaped_transpose_and_the_same_source_root() {
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for (source, selected) in [
        ("a := left<[f64]>\na' ** a\n", true),
        ("a := left<[f64]>\nb := right<[f64]>\na' ** b\n", false),
        ("a := left<[f64]>\nt := a'\n(t ** a, t)\n", false),
    ] {
        for artifact in super::artifacts(source) {
            let (_, metadata) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            assert_eq!(
                metadata["transpose_product_views"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|route| route["symmetric_product"] == true)
                    .count(),
                usize::from(selected),
                "{source}"
            );
        }
    }
}

#[test]
fn compact_shared_matrix_vectors_require_an_ordered_closed_opposite_axis_pair() {
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for (program, expected) in [
        ("(a<[f64]> ** x<[f64]>, a' ** y<[f64]>)", Some((0, 0))),
        (
            "a := A<[f64]>\n(a' ** y<[f64]>, a ** x<[f64]>)",
            Some((1, 0)),
        ),
        (
            "(p<[f64]> + a<[f64]> ** x<[f64]>, a' ** y<[f64]> + q<[f64]>)",
            Some((0, 2)),
        ),
        ("(a<[f64]> ** x<[f64]>, b<[f64]>' ** y<[f64]>)", None),
        ("(a<[f64]> ** x<[f64]>, a ** y<[f64]>)", None),
        ("p := a<[f64]> ** x<[f64]>\n(p, a' ** y<[f64]>, p)", None),
        ("(a<[f64]> ** x<[f64]> * q<[f64]>, a' ** y<[f64]>)", None),
    ] {
        for artifact in super::artifacts(&format!("{program}\n")) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let route = &meta["shared_matrix_vector_products"];
            let got = route["forward_field"].as_u64().map(|forward| {
                let fields = route["fields"].as_array().unwrap();
                assert_eq!(fields.len(), 2);
                (
                    forward,
                    fields.iter().filter(|f| !f["bias"].is_null()).count(),
                )
            });
            assert_eq!(got, expected, "{program}: {route}");
        }
    }
}
