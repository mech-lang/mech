use super::artifacts;
use mech_gpu::native_artifact::{
    NativeCompileError, NativeCompileLimits, emit_thin_program_object_with_limits,
};

const INVENTORY: &str = "\
+> sequence
+> table
+> text
+> @stream := cli/stdin
+> @out := cli/stdout
parsed<[u64?]> := text/lines(@stream/text)
items := [value | value<u64> <- parsed]
distinct<{u64}> := items
labels<[u64]> := distinct
frequencies := [sequence/length([item | item <- items, item == label]) | label <- labels]
records := | label<u64> frequency<u64> | labels frequencies |
positions := records_sort-indices([(.frequency, :asc), (.label, :desc)])
selected := labels[positions[1..=2]]
product := selected[1] * selected[2] + 7u64
@out/line <- product<string>
";

#[test]
fn standalone_accepts_typed_count_sort_and_checked_arithmetic_on_original_and_decoded_artifacts() {
    for source in [
        INVENTORY.to_owned(),
        INVENTORY.replace(
            "labels<[u64]> := distinct",
            "labels := [item | item <- distinct]",
        ),
    ] {
        let (variants, catalog) = artifacts(&source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            assert!(!object.object.is_empty());
            assert_eq!((object.value_slots, object.output_lines), (12, 1));
            let limit = NativeCompileLimits {
                max_code_bytes: 0,
                ..Default::default()
            };
            assert!(matches!(
                emit_thin_program_object_with_limits(&artifact, &catalog, limit),
                Err(NativeCompileError::Limit {
                    dimension: "code bytes",
                    ..
                })
            ));
        }
    }
}

#[test]
fn standalone_sizes_its_slots_from_the_emitted_program() {
    let echo = "+> @in := cli/stdin\n+> @out := cli/stdout\n@out/line <- @in/text\n";
    let (variants, catalog) = artifacts(echo);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert_eq!((object.value_slots, object.output_lines), (1, 1));
    }
}

#[test]
fn standalone_requires_proven_equality_reduction_and_its_declared_output_capability() {
    for source in [
        INVENTORY.replace("item == label", "item != label"),
        INVENTORY.replace("@out/line <-", "@out/text <-"),
        format!("{INVENTORY}@out/text <- product<string>\n"),
    ] {
        let (variants, catalog) = artifacts(&source);
        for artifact in variants {
            assert!(matches!(
                emit_thin_program_object_with_limits(
                    &artifact,
                    &catalog,
                    NativeCompileLimits::default()
                ),
                Err(NativeCompileError::Backend(_))
            ));
        }
    }
}

#[test]
fn standalone_emits_dynamic_ranges_and_each_ordered_stdout_line() {
    let source = INVENTORY[..INVENTORY.find("selected :=").unwrap()].to_owned()
        + "ranked := labels[positions]\n"
        + "last := sequence/length(ranked)\n"
        + "first-pair := ranked[1..=2]\n"
        + "last-pair := ranked[(last - 1u64)..=last]\n"
        + "first-product := first-pair[1] * first-pair[2]\n"
        + "last-product := last-pair[1] * last-pair[2]\n"
        + "@out/line <- first-product<string>\n"
        + "@out/line <- last-product<string>\n";
    let (variants, catalog) = artifacts(&source);
    for artifact in variants {
        let object = emit_thin_program_object_with_limits(
            &artifact,
            &catalog,
            NativeCompileLimits::default(),
        )
        .unwrap();
        assert_eq!((object.value_slots, object.output_lines), (15, 2));
    }
}

#[test]
fn standalone_emits_relative_selectors_and_reserves_both_effects() {
    let prefix = &INVENTORY[..INVENTORY.find("selected :=").unwrap()];
    for selector in ["-1..=-2", "2..=-1"] {
        let source = format!(
            "{prefix}ranked := labels[positions]\npair := ranked[{selector}]\nfirst := pair[1]\nlast := ranked[-1]\n@out/line <- first<string>\n@out/line <- last<string>\n"
        );
        let (variants, catalog) = artifacts(&source);
        for artifact in variants {
            let object = emit_thin_program_object_with_limits(
                &artifact,
                &catalog,
                NativeCompileLimits::default(),
            )
            .unwrap();
            assert_eq!(object.output_lines, 2);
        }
    }
}
