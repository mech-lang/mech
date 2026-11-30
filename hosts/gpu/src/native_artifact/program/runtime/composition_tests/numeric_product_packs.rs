//! Source-only closed output proofs; execution/loan checks follow with emission.
use super::*;
fn recipes(
    jit: &JitProgramArtifact,
) -> Vec<crate::native_artifact::program::prepare::numeric_product_packs::Candidate> {
    let m = jit.descriptor().metadata();
    (0..m.plan.blocks().len())
        .filter_map(|site| m.numeric_binary.pack(site).cloned())
        .collect()
}
#[test]
fn numeric_output_regions_source_facts_cover_singletons_epilogues_views_records_and_scalar_capacity()
 {
    for (source, fields, scalars) in [
        ("(a<[f64]> ** b<[f64]>, c<[f64]> ** d<[f64]>)\n", 2, 0),
        (
            "(bias<[f64]> + a<[f64]> ** x<[f64]>, other<[f64]> + a<[f64]>' ** y<[f64]>)\n",
            2,
            0,
        ),
        ("(a<[f64]>' ** x<[f64]>, a<[f64]> ** y<[f64]>)\n", 2, 0),
        (
            "p := a<[f64]> ** b<[f64]>\nq := c<[f64]> ** d<[f64]>\n(q, p)\n",
            2,
            0,
        ),
        (
            "(a<[f64]> ** b<[f64]>, c<[f64]> ** d<[f64]>, e<[f64]> ** f<[f64]>)\n",
            3,
            0,
        ),
        (
            "(a<[f64]> ** b<[f64]>, c<[f64]> ** d<[f64]>, e<[f64]> ** f<[f64]>, g<[f64]> ** h<[f64]>)\n",
            4,
            0,
        ),
        (
            "(alpha<f64> * (a<[f64]> ** b<[f64]>) + beta<f64> * c<[f64]>, gamma<f64> * (a<[f64]> ** b<[f64]>) + delta<f64> * c<[f64]>)\n",
            2,
            4,
        ),
        (
            "{forward: a<[f64]> ** x<[f64]>, transposed: a<[f64]>' ** y<[f64]>}\n",
            2,
            0,
        ),
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let selected = recipes(&jit);
            if selected.len() != 1 {
                eprintln!("SOURCE {source} SELECTED {selected:?}");
                for (site, block) in jit.descriptor().metadata().plan.blocks().iter().enumerate() {
                    eprintln!("{site}: {block:?}");
                }
            }
            assert_eq!(selected.len(), 1, "{source}");
            let r = &selected[0];
            assert_eq!(r.fields.len(), fields);
            assert_eq!(r.scalars.len(), scalars);
            assert!(r.sites.windows(2).all(|pair| pair[0] < pair[1]));
            assert_eq!(r.sites.first(), Some(&r.entry));
            assert_eq!(r.sites.last(), Some(&r.end));
            assert_eq!(r.field_order.len(), fields);
            assert_eq!(
                r.field_order
                    .iter()
                    .copied()
                    .collect::<std::collections::BTreeSet<_>>()
                    .len(),
                fields
            );
            assert!(
                jit.descriptor()
                    .metadata()
                    .numeric_binary
                    .epilogue_arguments()
                    >= scalars
            );
            let restored = super::super::tests::restore_admitted_helper_descriptor(&jit);
            let m = restored.metadata();
            let decoded: Vec<_> = (0..m.plan.blocks().len())
                .filter_map(|site| m.numeric_binary.pack(site).cloned())
                .collect();
            assert_eq!(decoded, selected);
        }
    }
}
#[test]
fn numeric_output_regions_source_facts_reject_shared_escaped_dependent_and_unsupported_fields() {
    for source in [
        "a<[f64]> ** b<[f64]>\n",
        "p := a<[f64]> ** b<[f64]>\n(p, p)\n",
        "p := a<[f64]> ** b<[f64]>\n(p, p * alpha<f64>)\n",
        "p := a<[f64]> ** b<[f64]>\n(p, p ** c<[f64]>)\n",
        "(a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>, a<[f64]> ** b<[f64]>)\n",
        "(a<[f64]> * b<[f64]>, c<[f64]> * d<[f64]>)\n",
        "(a<[f64]> ** b<[f64]>, code<u64>)\n",
    ] {
        for artifact in artifacts(source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            assert!(recipes(&jit).is_empty(), "{source}");
        }
    }
}
#[test]
fn numeric_output_regions_source_facts_cover_original_optimization_pair_without_port_edits() {
    for name in ["mvt", "bicg"] {
        let source = std::fs::read_to_string(format!(
            "{}/tests/fixtures/polybench/{name}.mec",
            env!("CARGO_MANIFEST_DIR")
        ))
        .unwrap();
        for artifact in artifacts(&source) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let selected = recipes(&jit);
            assert_eq!(selected.len(), 1, "{name}: {selected:?}");
            assert_eq!(selected[0].fields.len(), 2);
        }
    }
}
