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
            let direct = phase["contiguous_row_folds"].as_array().map_or(0, |v| v.len());
            assert_eq!(direct, if expected == 2 { 2 } else { 0 });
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

#[test]
fn compact_reflected_map_counts_only_completed_selected_stores_in_linked_objects() {
    use std::{fs, path::Path, process::Command};
    let config =
        NativeCompilerConfiguration::capture([("MECH_COMPACT_SOURCE_WORK".into(), "1".into())]);
    let catalog = mech_stdlib::source_catalog();
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/polybench/durbin.mec"
    ));
    for artifact in super::artifacts(source) {
        let (object, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
            &artifact, &catalog, &config, true, None,
        )
        .unwrap();
        let phase = meta["numeric_phases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|phase| phase["reflected_maps"].is_array())
            .unwrap();
        let [map] = phase["reflected_maps"].as_array().unwrap().as_slice() else {
            panic!("one selected map")
        };
        assert_eq!(map["bank_elements"], 40);
        assert_eq!(meta["input_words"], 13);
        assert_eq!(meta["output_words"], 6);
        let mut args = vec![
            phase["header"].as_u64().unwrap(),
            map["site"].as_u64().unwrap(),
        ];
        for name in ["r", "y", "n"] {
            let port = meta["inputs"]
                .as_array()
                .unwrap()
                .iter()
                .find(|p| {
                    mech_engine::decode_source_input_name(p["name"].as_str().unwrap()).as_deref()
                        == Some(name)
                })
                .unwrap();
            args.push(port["input_offset"].as_u64().unwrap());
        }
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("entry.o"), object).unwrap();
        let worker = temp
            .path()
            .join(format!("worker{}", std::env::consts::EXE_SUFFIX));
        let link = Command::new(std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()))
            .current_dir(temp.path())
            .args(["--edition=2024", "-C", "link-arg=entry.o", "-o"])
            .arg(&worker)
            .arg(root.join("tests/support/compact_reflected_map.rs"))
            .output()
            .unwrap();
        assert!(
            link.status.success(),
            "{}",
            String::from_utf8_lossy(&link.stderr)
        );
        let run = Command::new(worker)
            .args(args.iter().map(u64::to_string))
            .output()
            .unwrap();
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    }
}

#[test]
fn compact_row_generators_require_two_nonescaping_views_of_the_same_row() {
    let config =
        NativeCompilerConfiguration::capture([("MECH_COMPACT_SOURCE_WORK".into(), "1".into())]);
    let catalog = mech_stdlib::source_catalog();
    let filter = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/polybench/deriche.mec"
    ));
    // Each pass still has the same two source kernels. The second projection
    // now gathers a column, so both roots must use ordinary compact execution.
    let column = filter.replace("#Anticausal([image[i,j]", "#Anticausal([image[j,i]");
    assert_ne!(filter, column);
    for (source, expected_roots) in [(filter, 2), (column.as_str(), 0)] {
        for artifact in super::artifacts(source) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, true, None,
            )
            .unwrap();
            let roots = meta["closed_row_generators"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            assert_eq!(roots.len(), expected_roots);
            for root in roots {
                let [left, right] = root["borrowed_row_maps"].as_array().unwrap().as_slice() else {
                    panic!("expected both source projections");
                };
                assert_eq!(left["matrix_value"], right["matrix_value"]);
                assert_ne!(left["entry"], right["entry"]);
                assert_ne!(left["map_output_value"], right["map_output_value"]);
                assert_eq!(left["cells_per_row"], 64);
                assert_eq!(right["cells_per_row"], 64);
                assert_eq!(root["destination_shape"], serde_json::json!([64,64]));
            }
        }
    }
}

#[test]
fn compact_projection_stack_map_requires_every_read_to_stay_inside_the_consumer() {
    let config =
        NativeCompilerConfiguration::capture([("MECH_COMPACT_SOURCE_WORK".into(), "1".into())]);
    let catalog = mech_stdlib::source_catalog();
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/polybench/gramschmidt.mec"
    ));
    // The ordinary producer is still required when the new state independently
    // reads its result after all three matrix updates have completed.
    let later_use = source.replace(
        ":Pivot(next-a, next-r, next-q, k + 1u64)",
        ":Pivot(next-a, next-r, next-q, k + ((column[1u64] > 0.0)? | true => 1u64 | false => 2u64))",
    );
    assert_ne!(source, later_use);
    for (text, private) in [(source, true), (later_use.as_str(), false)] {
        for artifact in super::artifacts(text) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, true, None,
            )
            .unwrap();
            let transitions = meta["projection_transitions"].as_array().map(Vec::as_slice).unwrap_or(&[]);
            if private {
                let [transition] = transitions else { panic!("expected source projection"); };
                let map = &transition["preceding_stack_map"];
                assert_eq!(map["bytes"], 160);
                assert_eq!(map["after"], transition["projection"]);
                assert_ne!(map["entry"], map["after"]);
            } else {
                assert!(transitions.iter().all(|t| t["preceding_stack_map"].is_null()));
            }
        }
    }
}

#[test]
fn compact_pointwise_results_can_take_a_finished_collection_owner_at_last_use() {
    let source = "xs := values<[f64]:1,17>\nfresh := [xs[i] + 2.0 | i <- 1u64..=17u64]\nscaled := fresh / divisor<f64>\nscaled\n";
    let catalog = mech_stdlib::source_catalog();
    let config = NativeCompilerConfiguration::capture([]);
    for (program, expected) in [
        (source.to_owned(), Some(0)),
        (source.replace("fresh / divisor<f64>", "divisor<f64> / fresh"), Some(1)),
        (source.replace("fresh / divisor<f64>", "fresh * divisor<f64>"), Some(0)),
        (source.replace("\nscaled\n", "\n(fresh, scaled)\n"), None),
        (source.replace("fresh /", "xs /"), None),
    ] {
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let reuses = ["pointwise_division_reuse", "pointwise_matrix_reuse"]
                .into_iter()
                .flat_map(|key| meta[key].as_array().into_iter().flatten())
                .map(|site| site["operand"].as_u64().unwrap())
                .collect::<Vec<_>>();
            assert_eq!(reuses, expected.into_iter().collect::<Vec<_>>(), "{program}");
        }
    }
}

#[test]
fn private_gather_rows_require_the_same_owner_lanes_and_exact_state_reentry() {
    let source = r#"#RowSums(xs<[f64]:1,7>, keys<[u64]:1,42>) => <[f64]:1,7>
  | :Start
  | :Row(out<[f64]:1,7>, i<u64>)
  | :Term(out<[f64]:1,7>, i<u64>, q<u64>, total<f64>)
  | :Done(out<[f64]:1,7>).
#RowSums(xs, keys) -> :Start
  :Start -> {
    empty := [0.0 | j <- 1u64..=7u64]
  } -> :Row(empty, 1u64)
  :Row(out, i)
    | i <= 7u64 -> :Term(out, i, 1u64, 1.5)
    | * -> :Done(out)
  :Term(out, i, q, total)
    | q <= 6u64 -> {
        k := keys[(i - 1u64) * 6u64 + q]
        term := xs[i] * xs[k + 1u64]
      } -> :Term(out, i, q + 1u64, total - term)
    | * -> {
        ~next := out
        next[i] = total
      } -> :Row(next, i + 1u64)
  :Done(out) => out.
#RowSums(xs<[f64]:1,7>, keys<[u64]:1,42>)
"#;
    let config = NativeCompilerConfiguration::capture([]);
    let catalog = mech_stdlib::source_catalog();
    for (program, terms) in [
        (source.to_owned(), Some(6)),
        (source.replace("q <= 6u64", "q <= 4u64"), Some(4)),
        (source.replace("next[i]", "next[q]"), None),
        (source.replace(":Row(next, i + 1u64)", ":Row(next, i + 2u64)"), None),
        (source.replace("q <= 6u64", "q <= 5u64"), None),
        (source.replace("1,42", "1,41"), None),
        (source.replace("i <= 7u64", "i <= 8u64"), None),
    ] {
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let folds = meta["ordered_float_range_folds"].as_array().unwrap();
            assert_eq!(folds.len(), 1, "{program}");
            let cycle = &folds[0]["private_row_cycle"];
            if let Some(terms) = terms
                && cfg!(all(target_arch = "aarch64", target_endian = "little"))
            {
                assert_eq!(cycle["last"], 7, "{program}");
                assert_eq!(cycle["terms"], terms, "{program}");
                assert_eq!(cycle["stores"].as_array().unwrap().len(), 1);
            } else {
                assert!(cycle.is_null(), "{program}");
            }
        }
    }
}

#[test]
fn compact_indexed_folds_require_one_key_and_an_invariant_carrier() {
    let source = r#"#Accumulate(xs<[f64]:1,8>, ys<[f64]:1,8>, keys<[u64]:1,32>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>) => <(f64, f64, u64, [f64]:1,3)>
  | :Start
  | :Carry(payload<[f64]:1,3>, row<u64>, q<u64>, upper<u64>, a<f64>, b<f64>)
  | :Done(a<f64>, b<f64>, q<u64>, payload<[f64]:1,3>).
#Accumulate(xs, ys, keys, point, start, end, sx, sy, scale) -> :Start
  :Start -> {
    payload := [scale | i <- 1u64..=3u64]
  } -> :Carry(payload, point, start, end, sx, sy)
  :Carry(payload, row, q, upper, a, b)
    | q >= upper -> :Done(a, b, q, payload)
    | * -> {
        k := keys[(row - 1u64) * 4u64 + q]
        dx := xs[row] - xs[k + 1u64]
        dy := ys[k + 1u64] - ys[row]
        term := scale / (dx * dx + dy * dy)
      } -> :Carry(payload, row, q + 1u64, upper, a + term * dx, b - term * dy)
  :Done(a, b, q, payload) => (a, b, q, payload).
#Accumulate(xs<[f64]:1,8>, ys<[f64]:1,8>, keys<[u64]:1,32>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>)
"#;
    let config = NativeCompilerConfiguration::capture([]);
    let catalog = mech_stdlib::source_catalog();
    for (program, expected) in [
        (source.to_owned(), true),
        (
            source.replace("keys[(row - 1u64)", "keys[(point - 1u64)"),
            true,
        ),
        (source.replace("ys<[f64]:1,8>", "ys<[f64]:1,5>"), true),
        (source.replace("q >= upper", "q >= 5u64"), true),
        (
            source.replace("q >= upper", "q >= 5u64").replace("ys<[f64]:1,8>", "ys<[f64]:1,5>"),
            true,
        ),
        (source.replace("q >= upper", "q >= 7u64"), true),
        (
            source.replace("q >= upper", "q >= 9u64").replace(
                "dy := ys[k + 1u64] - ys[row]",
                "dy := (ys[k + 1u64] - ys[row]) + xs[q]",
            ),
            true,
        ),
        (source.replace("q >= upper", "q >= 34u64"), true),
        (source.replace("ys[k + 1u64]", "ys[k + 2u64]"), false),
        (
            source.replace("ys[k + 1u64]", "ys[keys[(row - 1u64) * 3u64 + q] + 1u64]"),
            false,
        ),
        (
            source.replace("payload, row, q + 1u64", "payload, row + 1u64, q + 1u64"),
            false,
        ),
        (
            source.replace("payload, row, q + 1u64", "payload, row, q + 2u64"),
            false,
        ),
    ] {
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                // The phase observer disables indexed runs to preserve every source visit.
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let folds = meta["ordered_float_range_folds"]
                .as_array()
                .map_or(&[][..], |v| v.as_slice());
            assert_eq!(folds.len(), usize::from(expected), "{program}");
            if expected {
                assert_eq!(folds[0]["indexed_stride"], 4);
                let shortest = if program.contains("ys<[f64]:1,5>") {
                    5
                } else {
                    8
                };
                assert_eq!(folds[0]["key_extent"], shortest);
                let rows = if program.contains("q >= 5u64") {
                    Some(shortest)
                } else if program.contains("q >= 7u64") || program.contains("q >= 9u64") {
                    Some(7)
                } else {
                    None
                };
                assert_eq!(folds[0]["entry_checked_rows"].as_u64(), rows, "{program}");
                assert_eq!(folds[0]["streams"], 3);
                assert_eq!(folds[0]["accumulators"], 2);
            }
        }
    }
}

const REDUCE_RANGES: &str = r#"#ReduceRanges(xs<[f64]:1,8>, ys<[f64]:1,8>, lengths<[u64]:1,4>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>) => <(f64, f64, u64)>
  | :Group(g<u64>, a<f64>, b<f64>)
  | :Items(g<u64>, k<u64>, stop<u64>, a<f64>, b<f64>)
  | :Done(a<f64>, b<f64>, g<u64>).
#ReduceRanges(xs, ys, lengths, point, start, end, sx, sy, scale) -> :Group(start, sx, sy)
  :Group(g, a, b)
    | g >= 4u64 -> :Done(a, b, g)
    | * -> {
        active := g < end
        low := g * 2u64 + 1u64
        high := (active? | true => low + lengths[g + 1u64] | false => low)
      } -> :Items(g, low, high, a, b)
  :Items(g, k, stop, a, b)
    | k >= stop -> :Group(g + 1u64, a, b)
    | xs[k] == xs[point] -> :Items(g, k + 1u64, stop, a, b)
    | * -> {
        dx := xs[point] - xs[k]
        dy := ys[k] - ys[point]
        term := scale / (dx * dx + dy * dy)
      } -> :Items(g, k + 1u64, stop, a + term * dx, b - term * dy)
  :Done(a, b, g) => (a, b, g).
#WithPayload(xs<[f64]:1,8>, ys<[f64]:1,8>, lengths<[u64]:1,4>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>) => <(f64, f64, u64, [f64]:1,3)>
  | :Start
  | :Done(a<f64>, b<f64>, g<u64>, payload<[f64]:1,3>).
#WithPayload(xs, ys, lengths, point, start, end, sx, sy, scale) -> :Start
  :Start -> {
    (a, b, g) := #ReduceRanges(xs, ys, lengths, point, start, end, sx, sy, scale)
    payload := [scale | i <- 1u64..=3u64]
  } -> :Done(a, b, g, payload)
  :Done(a, b, g, payload) => (a, b, g, payload).
#WithPayload(xs<[f64]:1,8>, ys<[f64]:1,8>, lengths<[u64]:1,4>, point<u64>, start<u64>, end<u64>, sx<f64>, sy<f64>, scale<f64>)
"#;

#[test]
fn compact_range_clipping_requires_a_complete_grid_and_an_infallible_empty_arm() {
    let grid = REDUCE_RANGES.replace("g >= 4u64", "g >= 6u64").replace(
        r#"        active := g < end
        low := g * 2u64 + 1u64
        high := (active? | true => low + lengths[g + 1u64] | false => low)"#,
        r#"        row := end + g / 3u64
        col := point + g % 3u64
        active := row > 0u64 && col > 0u64 && row <= 2u64 && col < 3u64
        slot := (active? | true => (row - 1u64) * 2u64 + col | false => 1u64)
        low := (slot - 1u64) * 2u64 + 1u64
        high := (active? | true => low + lengths[slot] | false => low)"#,
    );
    let config = NativeCompilerConfiguration::capture([]);
    let catalog = mech_stdlib::source_catalog();
    for (program, expected) in [
        (grid.clone(), Some(2)),
        (grid.replace("g >= 6u64", "g >= 5u64"), None),
        (grid.replace("g % 3u64", "g % 2u64"), None),
        (grid.replace("lengths[slot]", "lengths[g + 1u64]"), None),
        (grid.replace("false => low)", "false => low + 1u64)"), None),
        (grid.replace("false => 1u64)", "false => 0u64)"), None),
        (
            grid.replace("false => low)", "false => lengths[1u64])"),
            None,
        ),
        (grid.replace("row > 0u64 && col", "row > 0u64 || col"), None),
    ] {
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let folds = meta["ordered_float_range_folds"].as_array().unwrap();
            assert_eq!(folds.len(), 1, "{program}");
            assert_eq!(folds[0]["clipped_rank"].as_u64(), expected, "{program}");
        }
    }
}

#[test]
fn adjacent_span_cycles_require_the_full_handoff_and_unchanged_owners() {
    let source = r#"#Adjacent(xs<[i64]:1,12>, ys<[i64]:1,12>, step<u64>, start<u64>, mode<u64>) => <([i64]:1,12, [i64]:1,12, u64)>
  | :Init
  | :Outer(a<[i64]:1,12>, b<[i64]:1,12>, w<u64>, f<u64>)
  | :Reflect(a<[i64]:1,12>, b<[i64]:1,12>, w<u64>, f<u64>, k<u64>)
  | :Pick(a<[i64]:1,12>, b<[i64]:1,12>, w<u64>, f<u64>, k<u64>, l<u64>, h<u64>)
  | :Stop(a<[i64]:1,12>, b<[i64]:1,12>, next<u64>).
#Adjacent(xs, ys, step, start, mode) -> :Init
  :Init
    | mode == 0u64 -> :Outer([xs[i] | i <- 1u64..=12u64], [ys[j] | j <- 1u64..=12u64], step, start)
    | * -> :Outer(xs, ys, step, start)
  :Outer(a, b, w, f)
    | w >= 8u64 -> :Stop(a, b, f)
    | f > 12u64 -> :Stop(a, b, f)
    | * -> :Reflect(a, b, w, f, f)
  :Reflect(a, b, w, f, k)
    | k < f + w * 2u64 -> {
        mid := f + w
        last := f + w * 2u64 - 1u64
        from := (k < mid? | true => k | false => last - (k - mid))
        ~tmp := b
        tmp[k] = a[from]
      } -> :Reflect(a, tmp, w, f, k + 1u64)
    | * -> :Pick(a, b, w, f, f, f, f + w * 2u64 - 1u64)
  :Pick(a, b, w, f, k, l, h)
    | k < f + w * 2u64 -> {
        right := b[h] <= b[l]
        cell := (right? | true => b[h] | false => b[l])
        low := (right? | true => l | false => l + 1u64)
        high := (right? | true => h - 1u64 | false => h)
        ~tmp := a
        tmp[k] = cell
      } -> :Pick(tmp, b, w, f, k + 1u64, low, high)
    | * -> :Outer(a, b, w, k)
  :Stop(a, b, next) => (a, b, next).
#Adjacent(xs<[i64]:1,12>, ys<[i64]:1,12>, step<u64>, start<u64>, mode<u64>)
"#;
    let config = NativeCompilerConfiguration::capture([]);
    let catalog = mech_stdlib::source_catalog();
    for (program, expected) in [
        (source.to_owned(), true),
        (
            source
                .replace("i64", "u64")
                .replace("b[h] <= b[l]", "b[h] > b[l]"),
            true,
        ),
        (
            source.replace(":Reflect(a, b, w, f, f)", ":Reflect(a, b, w, f, 1u64)"),
            false,
        ),
        (
            source.replace("w, f, f, f, f +", "w, f, f, 1u64, f +"),
            false,
        ),
        (
            source.replace("w, f, f, f, f +", "w, f, f, f, 1u64 +"),
            false,
        ),
        (
            source.replace(":Outer(a, b, w, k)", ":Outer(b, a, w, k)"),
            false,
        ),
        (
            source.replace(":Outer(a, b, w, k)", ":Outer(a, b, w, k + 1u64)"),
            false,
        ),
        (
            source.replace(":Outer(a, b, w, k)", ":Outer(a, b, w, l)"),
            false,
        ),
        (
            source.replace(":Outer(a, b, w, k)", ":Outer(a, b, w + 1u64, k)"),
            false,
        ),
    ] {
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let cycles = meta["adjacent_span_cycles"]
                .as_array()
                .map_or(&[][..], |v| v.as_slice());
            assert_eq!(cycles.len(), usize::from(expected), "{program}");
            if expected {
                assert_eq!(cycles[0]["last"], 12);
                assert_eq!(cycles[0]["maximum_width"], 6);
                assert_eq!(
                    cycles[0]["copy_entry"],
                    meta["mirrored_copy_runs"][0]["entry"]
                );
                assert_eq!(
                    cycles[0]["selection_entry"],
                    meta["ordered_selection_runs"][0]["entry"]
                );
            }
        }
    }
}

#[test]
fn compact_range_producers_must_round_trip_every_cursor_and_accumulator() {
    let source = REDUCE_RANGES;
    let config = NativeCompilerConfiguration::capture([]);
    let catalog = mech_stdlib::source_catalog();
    for (program, expected) in [
        (source.to_owned(), true),
        (
            source.replace("low := g * 2u64 + 1u64", "low := g * 2u64 + point"),
            true,
        ),
        (
            source.replace("Items(g, low, high, a, b)", "Items(g, low, high, b, a)"),
            false,
        ),
        (
            source.replace("Group(g + 1u64, a, b)", "Group(g + 1u64, b, a)"),
            false,
        ),
        (
            source.replace("Group(g + 1u64, a, b)", "Group(g + 2u64, a, b)"),
            false,
        ),
        (
            source.replace(
                "Items(g, low, high, a, b)",
                "Items(g + 1u64, low, high, a, b)",
            ),
            false,
        ),
        (source.replace("k >= stop", "k > stop"), false),
    ] {
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let folds = meta["ordered_float_range_folds"]
                .as_array()
                .map_or(&[][..], |v| v.as_slice());
            let composed = folds
                .iter()
                .filter(|v| !v["outer_trip_limit"].is_null())
                .collect::<Vec<_>>();
            assert_eq!(composed.len(), usize::from(expected), "{program}");
            if expected {
                assert_eq!(composed[0]["outer_trip_limit"], 4);
                assert_eq!(composed[0]["accumulators"], 2);
                assert_eq!(composed[0]["streams"], 2);
            }
        }
    }
}

#[test]
fn compact_fold_branches_require_a_pure_comparison_tree() {
    let config = NativeCompilerConfiguration::capture([]);
    let catalog = mech_stdlib::source_catalog();
    for (guard, count) in [
        ("xs[k] == xs[point] && ys[k] == ys[point]", 2),
        ("xs[k] != xs[point] || ys[k] < ys[point]", 2),
        ("xs[k] >= xs[point] && ys[k] <= ys[point] && a > sx", 3),
        ("xs[k] == xs[point] && ys[k] == ys[point] || a < sx", 0),
        ("xs[k] + xs[point] > a && ys[k] == ys[point]", 0),
    ] {
        let program = REDUCE_RANGES.replace("xs[k] == xs[point]", guard);
        for artifact in super::artifacts(&program) {
            let (_, meta) = emit_compact_closed_object_with_configuration_for_diagnostic(
                &artifact, &catalog, &config, false, None,
            )
            .unwrap();
            let [fold] = meta["ordered_float_range_folds"]
                .as_array()
                .unwrap()
                .as_slice()
            else {
                panic!("expected one ordered fold for {guard}");
            };
            assert_eq!(fold["outer_trip_limit"], 4);
            assert_eq!(fold["direct_comparisons"], count, "{guard}");
        }
    }
}
