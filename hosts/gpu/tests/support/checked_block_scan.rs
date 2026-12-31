//! Execute the frozen match-cache transitions independently of checked admission.
use super::{
    Data, JitProgramArtifact, Json, NativeCompilationReport, NativeCompileLimits,
    NativeCompilerConfiguration, artifacts, call_with_limits, embedded_artifacts, limits,
};
use mech_gpu::native_artifact::emit_checked_compact_library_object;

const ENCODER: &str = include_str!("../../../../libraries/mechdeflate/mechdeflate.mec");
const WITNESS: &str = include_str!("../fixtures/native/deflate-block-scan-witness.mec");

fn source(entry: &str) -> String {
    let (definitions, _) = ENCODER
        .split_once("\n// Near-optimal backward path search")
        .expect("frozen per-block and cache carry definitions");
    format!(
        "{definitions}\n{WITNESS}\nscan-witness-{entry}(input<[u8]>, offset<u64>, requested<u64>)\n"
    )
}

fn resource_value(inventory: &Json, field: &Json, input_lengths: [u64; 2]) -> u64 {
    let root = field.as_u64().unwrap() as usize;
    let mut values: Vec<u64> = Vec::new();
    for record in inventory["expressions"].as_array().unwrap().iter().take(root + 1) {
        let fields = record.as_array().unwrap();
        let [op, a, b]: [u64; 3] = std::array::from_fn(|i| fields[i].as_u64().unwrap());
        let read = |i: u64| values[i as usize];
        let value = match op {
            0 => a,
            1 => {
                assert_eq!(b, 5);
                input_lengths[a as usize]
            }
            2 => read(a).checked_add(read(b)).unwrap(),
            3 => read(a).checked_mul(read(b)).unwrap(),
            4 => read(a).min(read(b)),
            5 => read(a).max(read(b)),
            6 => read(a) / b,
            7 => read(a).saturating_sub(b),
            _ => panic!("unknown production resource operation {op}"),
        };
        values.push(value);
    }
    values[root]
}

fn tuple(words: &[u64]) -> Data {
    Data::Tuple(
        words
            .iter()
            .copied()
            .map(Data::U64)
            .collect::<Vec<_>>()
            .into(),
    )
}

#[test]
fn checked_block_scan_executes_cache_and_progress_witnesses() {
    let mut policy = limits();
    // The inclusive cursor visits the filter at 262144 before it finishes.
    policy.library.max_output_elements = Some(262_145);
    let repeated = [65_u8; 270];
    let (programs, output) = embedded_artifacts(&source("advance"));
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        for (name, len, history, after) in [
            ("bypass-four-bytes", 11, 2, [8, 0, 0, 0, 65_535]),
            ("unchanged-pointer-old-cache", 12, 0, [8, 0, 0, 0, 65_535]),
            ("short-match-at-five", 12, 1, [8, 0, 0, 1, 3]),
            (
                "short-and-long-appended",
                12,
                2,
                [8, 4, (4 << 32) | (5 << 16) | 7, 2, 5],
            ),
            (
                "capped-258",
                270,
                2,
                [8, 257, (257 << 32) | (258 << 16) | 7, 2, 258],
            ),
        ] {
            let result = call_with_limits(
                &jit,
                &artifact,
                output,
                &repeated[..len],
                7,
                history,
                policy,
            )
            .unwrap();
            assert_eq!(result, tuple(&after), "{form}/{name}");
            println!("per-block JIT {form}/{name} = {after:?}");
        }
    }
    let (programs, output) = embedded_artifacts(&source("reuse"));
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        let result = call_with_limits(&jit, &artifact, output, &repeated, 7, 2, policy).unwrap();
        assert_eq!(result, tuple(&[9, 256, (258 << 16) | 1]), "{form}/reuse");
        println!("per-block JIT {form}/reconstructed reuse: {result:?}");
    }
    let (programs, output) = embedded_artifacts(&source("skip-tail"));
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        for (len, from, incoming, after) in [
            (8, 7, 0, [8, 0, 2]),
            (8, 7, 1, [8, 0, 2]),
            (270, 13, 257, [14, 256, 2]),
        ] {
            let result = call_with_limits(
                &jit, &artifact, output, &repeated[..len], from, incoming, policy,
            ).unwrap();
            assert_eq!(result, tuple(&after), "{form}/skip-tail/N={len}/c={incoming}");
        }
    }
    let (programs, output) = embedded_artifacts(&source("carry"));
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        for (changed, expected) in [(0, [0, 8, 11, 22]), (1, [2, 7, 33, 44])] {
            let result = call_with_limits(
                &jit, &artifact, output, &repeated[..8], 8, changed, policy,
            ).unwrap();
            assert_eq!(result, tuple(&expected), "{form}/carry/{changed}");
        }
    }
    let boundary = [
        ("boundary", 7, 2, tuple(&[12, 5, 0o43210])),
        ("block", 7, 2, Data::U64(12)),
        ("rewind", 8, 7, tuple(&[8, 7, 2, 1])),
    ];
    for (name, offset, requested, expected) in boundary {
        let (programs, output) = embedded_artifacts(&source(name));
        for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
            let jit =
                JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
            let result = call_with_limits(
                &jit,
                &artifact,
                output,
                &repeated[..12],
                offset,
                requested,
                policy,
            )
            .unwrap();
            assert_eq!(result, expected, "{form}/{name}");
            println!("per-block JIT {form}/{name} = {result:?}");
        }
    }
}

#[test]
fn checked_block_scan_keeps_unproved_cache_payload_and_cursor_closed() {
    let compile_limits: NativeCompileLimits = serde_json::from_str(include_str!(
        "../../../../libraries/mechdeflate/native-compile-limits.json"
    ))
    .unwrap();
    let configuration = NativeCompilerConfiguration::capture([]);
    let cases = [
        ("frozen", ENCODER.to_owned(), true, true, true, true),
        (
            "unknown-cache",
            ENCODER.replace(
                "entry := ((next-pointer > pointer)? | true => bt-word32(next-cache[next-pointer])",
                "entry := ((next-pointer > pointer)? | true => bt-word32(cache[next-pointer])",
            ),
            true,
            false,
            false,
            false,
        ),
        (
            "hoisted-cache-read",
            ENCODER.replace(
                "entry := ((next-pointer > pointer)? | true => bt-word32(next-cache[next-pointer])",
                "cache-word := next-cache[next-pointer]\n  entry := ((next-pointer > pointer)? | true => bt-word32(cache-word)",
            ),
            true,
            false,
            false,
            false,
        ),
        (
            "mismatched-row-pointer",
            ENCODER.replace(
                "bt-search-after(tables, next-cache, next-ptr, input",
                "bt-search-after(tables, cache, next-ptr, input",
            ),
            true,
            true,
            true,
            false,
        ),
        (
            "mismatched-write-slot",
            ENCODER.replace(
                "next[bits/wrapping-add(ptr, 1u64)] = bt-pack-entry",
                "next[bits/wrapping-add(ptr, 2u64)] = bt-pack-entry",
            ),
            true,
            true,
            true,
            false,
        ),
        (
            "over-limit-match",
            ENCODER.replace(
                "bt-put-entry(cache, cache-ptr, extended, bits/wrapping-sub",
                "bt-put-entry(cache, cache-ptr, extended + 1u64, bits/wrapping-sub",
            ),
            true,
            true,
            true,
            true,
        ),
        (
            "wide-payload",
            ENCODER.replace(
                "bits/shift-left-wrap(best, 16u64)",
                "bits/shift-left-wrap(best, 48u64)",
            ),
            true,
            true,
            false,
            true,
        ),
        (
            "wide-reused-payload",
            ENCODER.replace(
                "bits/or(offset, bits/shift-left-wrap(extended, 16u64))",
                "bits/or(offset, bits/shift-left-wrap(extended, 40u64))",
            ),
            true,
            true,
            true,
            true,
        ),
        (
            "stalled-cursor",
            ENCODER.replace(
                "next-position := bits/wrapping-add(position, 1u64)\n  after-pointer",
                "next-position := position\n  after-pointer",
            ),
            false,
            false,
            false,
            false,
        ),
    ];
    for (case, source, has_cursor, has_read, has_packing, has_latest) in cases {
        assert_eq!(source == ENCODER, case == "frozen", "{case}");
        for (form, artifact) in ["source", "decoded"]
            .into_iter()
            .zip(artifacts(&source).0)
        {
            let mut report = NativeCompilationReport::default();
            let result = emit_checked_compact_library_object(
                &artifact,
                &mech_stdlib::source_catalog(),
                &configuration,
                compile_limits,
                "block_scan_witness",
                Some(&mut report),
            );
            let report = report.json(&Json::Null);
            let tables = &report["checked_admission_inventory"]["nested_byte_tables"];
            let first = &tables["first_outstanding"];
            let scan = &tables["scanned_cursors"]["14"];
            if case == "frozen" {
                assert!(result.is_ok(), "{form} failed: {:?}", result.err());
                assert_eq!(tables["whole_entry"]["source_certificate"], "closed_row_scan");
            } else {
                assert!(result.is_err(), "{case}/{form} emitted a checked object");
                assert_eq!(first["backedge"], serde_json::json!([501, 500]), "{case}/{form}");
            }
            assert_eq!(scan.is_object(), has_cursor, "{case}/{form}");
            assert_eq!(scan["cache_read"].is_object(), has_read, "{case}/{form}");
            assert_eq!(scan["packing"].is_object(), has_packing, "{case}/{form}");
            assert_eq!(scan["latest_write"].is_object(), has_latest, "{case}/{form}");
            if case == "over-limit-match" {
                assert!(scan["match_lengths"].is_null(), "{case}/{form}");
                assert!(scan["first_unproved_match_length"].is_u64(), "{case}/{form}");
            }
            if case == "wide-reused-payload" {
                assert!(scan["reused_payload"].is_null(), "{case}/{form}");
                assert!(scan["first_unproved_reused_payload"].is_u64(), "{case}/{form}");
                assert!(scan["skip_transition"].is_null(), "{case}/{form}");
            }
            if case == "frozen" {
                // Pin both sides of the sampler read and its guard in the current
                // production graph. Cache setup precedes these sites.
                assert_eq!(
                    tables["regions"][0]["proof"]["downstream"]["consuming_read_sites"],
                    serde_json::json!([460])
                );
                let reduction = &tables["reductions"][0]["proof"];
                assert_eq!(reduction["read"], 460, "{form}");
                assert_eq!(reduction["known_row_length"], 256, "{form}");
                assert_eq!(reduction["work"]["maximum_reads"], 256, "{form}");
                assert_eq!(scan["header_write"]["site"], 2119);
                let latest = &scan["latest_write"];
                assert_eq!(latest["cache_lane"], 1);
                assert_eq!(scan["header_write"]["returned_cache_lane"], 1);
                assert_eq!(scan["match_lengths"]["maximum"], 258);
                assert_eq!(scan["match_lengths"]["writes"], serde_json::json!([887, 1275]));
                assert_eq!(latest["child_tails"], serde_json::json!([16]));
                let writes = latest["writes"].as_object().unwrap();
                assert_eq!(writes.keys().map(String::as_str).collect::<Vec<_>>(), ["1275", "887"]);
                // Selector IDs are SSA values. Pin the two values and connect them
                // to the actual indexed writes in the resource proof below.
                assert_eq!(writes["1275"]["selector"], 2133, "{form}");
                assert_eq!(writes["887"]["selector"], 1888, "{form}");
                let reuse = &scan["reused_payload"];
                assert_eq!(reuse["payload_bits"], 32, "{form}");
                assert_eq!(reuse["maximum_length"], 258, "{form}");
                assert_eq!(reuse["maximum_offset"], 32_767, "{form}");
                let transition = &scan["skip_transition"];
                assert_eq!(transition["edge"], serde_json::json!([2183, 2506]), "{form}");
                assert_eq!(transition["maximum_count"], 257, "{form}");
                assert_eq!(transition["requires_current_position_before_input_length"], true, "{form}");
                assert_eq!(transition["requires_incoming_count_within_remaining_input"], true, "{form}");
                assert_eq!(transition["requires_incoming_count_at_most"], 257, "{form}");
                assert_eq!(transition["zero_word"], true, "{form}");
                assert_eq!(scan["nonzero_continuation"], serde_json::json!([2183, 2506]));
                let production = &scan["production"];
                let ordinary = &production["ordinary"];
                assert_eq!(ordinary["zero_edge"], serde_json::json!([2181, 2184]));
                assert_eq!(ordinary["exclusive_pointer_bound"], 1_500_000);
                assert_eq!(ordinary["position_limit"], 2186);
                let caller = &production["caller"];
                assert_eq!(caller["public_minimum_length"], 8);
                assert_eq!(caller["initial_position"], 0);
                assert_eq!(caller["initial_skip"], 0);
                assert_eq!(caller["initial_pointer"], 0);
                assert_eq!(caller["initial_block_begin"], 0);
                assert_eq!(caller["reentry_uses_tail_next_position"], true);
                assert_eq!(caller["maximum_end_guard"], 336);
                let allocation = &production["allocation"];
                assert_eq!(allocation["initializer"]["collection"], 1);
                assert_eq!(allocation["initializer"]["cursor"], 2);
                assert_eq!(allocation["triangular_bound"], true);
                // The linear ceiling still saturates at 5839. The actual allocation
                // also takes the smaller triangular bound through 514 positions.
                let cap = allocation["capacity_cap"].as_u64().unwrap();
                let step = allocation["records_per_position"].as_u64().unwrap();
                let position_cap = allocation["position_cap"].as_u64().unwrap();
                assert_eq!(allocation["first_fixed_length"], 5839);
                assert_eq!(allocation["maximum_product"], 1_542_000);
                let append = &production["append_budget"];
                assert_eq!(append["long_backedge"], serde_json::json!([940, 939]));
                assert_eq!(append["initial_best_length"], 3);
                assert_eq!(append["maximum_match_records"], 256);
                assert_eq!(append["maximum_fresh_advance"], 257);
                assert_eq!(append["maximum_skipped_advance"], 1);
                assert_eq!(append["fixed_fresh_reserved_endpoint"], cap);
                let rewind = &production["rewind_header_walk"];
                assert_eq!(rewind["backedge"], serde_json::json!([2547, 2546]));
                assert_eq!(rewind["header_read"], 2577);
                assert_eq!(rewind["match_count_mask"], 65_535);
                assert_eq!(rewind["maximum_match_count"], 256);
                assert_eq!(rewind["terminal_preserves_pointer"], true);
                assert_eq!(rewind["requires_checkpoint_within_header_suffix"], true);
                let carry = &production["block_carry"];
                assert_eq!(carry["checkpoint_write"], 2334);
                assert_eq!(carry["changed_under_limit"], serde_json::json!([2198]));
                assert_eq!(carry["carry_backedge"], serde_json::json!([8258, 8257]));
                assert_eq!(carry["carry_read"], 8280);
                assert_eq!(carry["carry_write"], 8295);
                assert_eq!(carry["reset_pointer"], 0);
                assert_eq!(carry["scan_position_is_distinct_from_block_end"], true);
                assert_eq!(production["entry_premises_discharged"], true);
                let work = &production["cursor_work"];
                assert_eq!(work["advances_per_input_byte"], 1);
                assert_eq!(work["rewind_groups_per_input_byte"], 1);
                assert_eq!(work["carry_entries_per_input_byte"], 257);
                let rebase = &production["match_table_rebase"];
                assert_eq!(rebase["cursor_backedge"], serde_json::json!([541, 539]));
                assert_eq!(rebase["initialized_elements"], 262_144);
                assert_eq!(rebase["visits_per_rebase"], 262_145);
                assert_eq!(rebase["maximum_materialized_bytes"], 524_288);
                assert_eq!(rebase["schedule"]["first_slide_cap"], 32_768);
                assert_eq!(rebase["schedule"]["outer_keeps_next_slide"], true);
                for (length, expected) in [(8, 2056), (5838, 1_500_366), (5839, 1_500_513), (6000, 1_500_513)] {
                    assert_eq!(cap.min(step * length.min(position_cap)), expected, "{form}/N={length}");
                }
                let resources = &tables["production_resources"]["14"];
                let extents = &resources["extents"];
                assert_eq!(extents["table_bytes"], 524_288);
                let loops = resources["loops"].as_array().unwrap();
                let visits = |header: u64, length| {
                    let region = loops.iter().find(|region| region["header"] == header).unwrap();
                    resource_value(resources, &region["invocation_visits"], [length, 0])
                };
                for (length, cache, slides) in [
                    (8, 29, 0), (514, 131_842, 0), (515, 132_355, 0),
                    (5838, 1_500_366, 0), (5839, 1_500_513, 0),
                    (6000, 1_500_513, 0), (32_768, 1_500_513, 0), (32_769, 1_500_513, 1),
                ] {
                    assert_eq!(resource_value(resources, &extents["cache_bytes"], [length, 0]), 4 * cache);
                    assert_eq!(resource_value(resources, &extents["rebases"], [length, 0]), slides);
                    assert_eq!(resource_value(resources, &extents["carried_entries"], [length, 0]), 257 * length);
                    assert_eq!(visits(500, length), length);
                    assert_eq!(visits(539, length), 262_145 * slides);
                    assert_eq!(visits(2546, length), 2 * length);
                    assert_eq!(visits(2847, length), 2 * length);
                    assert_eq!(visits(8257, length), 258 * length);
                }
                for (header, maximum) in [
                    (939, 300), (1451, 300), (1026, 33), (1574, 33), (1045, 259), (1593, 259),
                ] {
                    let region = loops.iter().find(|region| region["header"] == header).unwrap();
                    assert_eq!(region["visits"]["domain"], "per_activation", "{form}/{header}");
                    assert_eq!(region["visits"]["maximum"], maximum, "{form}/{header}");
                }
                let effects = resources["effects"].as_array().unwrap();
                let effect = |site: u64| {
                    &effects.iter().find(|effect| effect["site"] == site).unwrap()["proven_extent"]
                };
                for site in [887, 1275] {
                    let write = &writes[&site.to_string()];
                    let record = effects.iter().find(|e| e["site"] == site).unwrap();
                    assert_eq!(record["effect"]["operation"], "MatrixIndexedReplace", "{form}/{site}");
                    assert_eq!(record["effect"]["operands"][1], write["word"], "{form}/{site}");
                    assert_eq!(record["effect"]["operands"][2], write["selector"], "{form}/{site}");
                    assert_eq!(effect(site)["selector"]["value"], write["selector"], "{form}/{site}");
                }
                let carry_loop = loops.iter().find(|r| r["header"] == 8257).unwrap();
                assert_eq!(carry_loop["latch"], 8258, "{form}");
                for (site, access) in [(8280, "certified-read"), (8295, "certified-replacement")] {
                    let record = effects.iter().find(|e| e["site"] == site).unwrap();
                    assert_eq!(record["parent"], carry_loop["id"], "{form}/{site}");
                    assert_eq!(effect(site)["access"], access, "{form}/{site}");
                }
                let extent = effect(24);
                assert_eq!(extent["element_bytes"], 1);
                assert_eq!(resource_value(resources, &extent["maximum_copy_bytes"], [0, 9]), 10);
                assert_eq!(resource_value(resources, &extent["result_extent"], [0, 9]), 14);
                let stored = effect(83);
                assert_eq!(resource_value(resources, &stored["maximum_total_span_bytes"], [7, 9]), 7);
                assert_eq!(resource_value(resources, &stored["maximum_copy_bytes"], [7, 9]), 28);
                let projection = effect(99);
                assert_eq!(projection["access"], "row-projection");
                assert_eq!(resource_value(resources, &projection["maximum_initialized_extent"], [7, 9]), 28);
                let sample = effect(418);
                assert_eq!(sample["selector_upper_bound"], 256);
                assert_eq!(resource_value(resources, &sample["maximum_copy_bytes"], [8, 9]), 256);
                let sampled_length = effect(453);
                assert_eq!(sampled_length["access"], "row-metadata");
                assert_eq!(resource_value(resources, &sampled_length["initialized_extent"], [8, 9]), 256);
                let consuming = effect(460);
                assert_eq!(consuming["access"], "guarded-row-read");
                assert_eq!(consuming["guard"], 455);
                assert_eq!(resource_value(resources, &consuming["initialized_extent"], [8, 9]), 256);
                let table_length = effect(605);
                assert_eq!(table_length["element_bytes"], 2);
                assert_eq!(resource_value(resources, &table_length["initialized_extent"], [8, 9]), 262_144);
                for site in [631, 635, 641, 645] {
                    let read = effect(site);
                    assert_eq!(read["access"], "guarded-row-read", "{form}/{site}");
                    assert_eq!(read["guard"], 626, "{form}/{site}");
                    assert_eq!(resource_value(resources, &read["initialized_extent"], [8, 9]), 8);
                }
                assert_eq!(loops.len(), 83, "{form}");
                assert_eq!(effects.len(), 653, "{form}");
                for (header, proof) in [
                    (3091, "parse_passes"), (3180, "parse_path"), (3296, "cache_group"),
                    (3400, "path_lengths"), (3605, "path_tally"), (6750, "observation_snapshot"),
                    (7407, "precode_lengths"), (7513, "precode_items"),
                    (7649, "payload"), (7839, "partial_literals"),
                ] {
                    let region = loops.iter().find(|region| region["header"] == header).unwrap();
                    assert!(region[proof].is_object(), "{form}/{header}/{proof}");
                }
                let transfers = resources["ownership"]["frames"]["transfers"].as_array().unwrap();
                assert_eq!(transfers.len(), 1817, "{form}");
                assert_eq!(transfers.iter().filter(|t| t["role"] == "row_view").count(), 40);
                for transfer in transfers {
                    assert!(transfer["unresolved"].is_null(), "{form}/{transfer}");
                    assert!(transfer["from"].is_object(), "{form}/{transfer}");
                    let offsets = transfer["descriptor_offsets"].as_array().unwrap();
                    assert_eq!(offsets.len(), 2, "{form}/{transfer}");
                    assert!(offsets.iter().all(Json::is_u64), "{form}/{transfer}");
                }
                assert!(resources["first_unresolved_ownership"].is_null(), "{form}");
                assert!(resources["source_gap"].is_null(), "{form}: {}", resources["source_gap"]);
                assert!(resources["first_unresolved_effect"].is_null(), "{form}");
                assert_eq!(scan["count_update"]["fresh_subtract"], 2131);
                assert_eq!(scan["count_update"]["reuse_subtract"], 2139);
                assert_eq!(scan["step"], 2164);
                assert_eq!(scan["returned_cursor_fields"], serde_json::json!([4]));
            }
            println!("per-block planner {form}/{case} accepted={} first={first}", result.is_ok());
        }
    }
}

#[test]
fn checked_block_scan_production_premises_follow_the_public_caller() {
    let limits: NativeCompileLimits = serde_json::from_str(include_str!(
        "../../../../libraries/mechdeflate/native-compile-limits.json"
    )).unwrap();
    for (premise, old, new) in [
        ("ordinary", "(position >= maximum-end) || (pointer >= 1500000u64)", "(position >= maximum-end) && (pointer >= 1500000u64)"),
        ("caller", "stream := optimal-compress-blocks(input, bytes, 0u64, 0u64, tables, cache, nodes, 0u64, 0u64, 0u64,", "stream := optimal-compress-blocks(input, bytes, 0u64, 0u64, tables, cache, nodes, 0u64, 0u64, 1u64,"),
        ("caller", "next-position := collected.next-position", "next-position := collected.block-end"),
        ("caller", "observe-at, next-skip, begin, maximum-end", "observe-at, next-skip, next-position, maximum-end"),
        ("append_budget", "(bt-attach(tables, pending-lt, pending-gt, node), next-cache, next-ptr, pending-lt, pending-gt, node, depth, best-lt, best-gt, extended, new-best, false)", "(bt-attach(tables, pending-lt, pending-gt, node), next-cache, next-ptr, pending-lt, pending-gt, node, depth, best-lt, best-gt, extended, best-length, false)"),
        ("append_budget", "extended, new-best))", "extended, best-length))"),
        ("block_carry", "cache: cache, cache-ptr: 0u64, frequencies: frequencies, fresh-frequencies: fresh-frequencies", "cache: cache, cache-ptr: position, frequencies: frequencies, fresh-frequencies: fresh-frequencies"),
        ("block_carry", "optimal-counter(cache, source + index)", "optimal-counter(cache, index)"),
        ("slide", "next-slide-at := collected.next-slide", "next-slide-at := next-slide"),
        ("rewind_header_walk", "header-at - bits/and(bt-word32(optimal-counter(cache, header-at)), 65535u64)", "header-at - bits/and(bt-word32(optimal-counter(cache, header-at)), 255u64)"),
        ("allocation", "bt-minimum(1500513u64, bits/wrapping-mul(cache-positions, 257u64))", "bt-minimum(1500512u64, bits/wrapping-mul(cache-positions, 257u64))"),
    ] {
        let source = ENCODER.replace(old, new);
        assert_ne!(source, ENCODER);
        for (form, artifact) in ["source", "decoded"]
            .into_iter()
            .zip(embedded_artifacts(&source).0)
        {
            let mut report = NativeCompilationReport::default();
            assert!(emit_checked_compact_library_object(
                &artifact, &mech_stdlib::source_catalog(), &NativeCompilerConfiguration::capture([]),
                limits, "block_scan_mutation", Some(&mut report),
            ).is_err(), "{form}/{old}");
            let report = report.json(&Json::Null);
            let scans = &report["checked_admission_inventory"]["nested_byte_tables"]["scanned_cursors"];
            let scan = &scans["14"];
            assert!(scan["skip_transition"].is_object(), "{form}/{old}: {scan}");
            assert!(scan["production"].is_object(), "{form}/{old}: {scan}");
            if premise == "allocation" {
                // The allocation records the actual initializer. Its relation
                // to the writer is checked by the append budget.
                let proof = &scan["production"];
                assert_eq!(proof["allocation"]["capacity_cap"], 1_500_512, "{form}/{old}");
                assert!(proof["append_budget"].is_null(), "{form}/{old}: {scan}");
                assert_eq!(proof["entry_premises_discharged"], false, "{form}/{old}");
            } else if premise == "slide" {
                let rebase = &scan["production"]["match_table_rebase"];
                assert!(rebase.is_object() && rebase["schedule"].is_null(), "{form}/{old}: {scan}");
                assert_eq!(scan["production"]["entry_premises_discharged"], true);
                let tables = &report["checked_admission_inventory"]["nested_byte_tables"];
                assert!(tables["production_resources"]["14"]["extents"].is_null());
                assert_eq!(tables["first_outstanding"]["reason"],
                           "checked packed-skip scan requires the production match-table rebase schedule");
            } else {
                assert!(scan["production"][premise].is_null(), "{form}/{old}: {scan}");
            }
        }
    }
}
