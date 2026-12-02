use crate::native_artifact::{
    NativeCompilerConfiguration, emit_compact_closed_object_with_configuration_for_diagnostic,
};

#[test]
fn compact_automatic_products_share_arithmetic_and_plan_only_private_intermediates() {
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    let product = "a := A<[f64]>\nb := B<[f64]>\nc := C<[f64]>\nd := D<[f64]>\n";
    for (program, operations, slots) in [
        (format!("{product}a ** b\n"), 1, 0),
        (format!("{product}e := a ** b\nf := c ** d\ne ** f\n"), 3, 2),
        (
            format!("{product}e := a ** b\nf := e ** c\ng := f ** d\ng ** b\n"),
            4,
            2,
        ),
    ] {
        for image in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &image, &catalog, &config, false, None,
            )
            .unwrap();
            let route = &meta["automatic_matrix_storage"];
            assert_eq!(route["selected"], true);
            assert_eq!(route["plan"]["scratch_slots"], slots);
            let steps = route["plan"]["steps"].as_array().unwrap();
            assert_eq!(steps.len(), operations);
            let last = steps.last().unwrap();
            assert_eq!(last["storage"], "result");
            assert!(
                steps[..steps.len() - 1]
                    .iter()
                    .all(|s| s["storage"]["scratch_slot"].as_u64().is_some())
            );
            if operations == 4 {
                assert_eq!(steps[0]["storage"], steps[2]["storage"]);
                assert_ne!(steps[0]["storage"], steps[1]["storage"]);
            }
            assert_eq!(route["arithmetic"]["symbol"], "mech_compact_f64_products");
            assert_eq!(route["ordinary_entry"]["symbol"], meta["symbol"]);
            assert_eq!(route["direct_entry"]["symbol"], "mech_compact_f64_into_v1");
        }
    }
}
