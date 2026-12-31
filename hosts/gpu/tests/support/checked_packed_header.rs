//! Replay the production packed-header helpers independently of checked admission.
use super::*;

fn words(input: &[u32]) -> Data {
    Data::Matrix(
        input
            .iter()
            .copied()
            .map(Data::U32)
            .collect::<Vec<_>>()
            .into(),
    )
}

fn row(value: &Data) -> Vec<u32> {
    let Data::Matrix(values) = value else {
        panic!("expected U32 row: {value:?}");
    };
    values
        .iter()
        .map(|value| {
            let Data::U32(word) = value else {
                panic!("expected U32: {value:?}");
            };
            *word
        })
        .collect()
}

fn read_header(snapshot: &Data, codes: &[u32], case: &str) -> (usize, usize, usize) {
    let Data::Tuple(fields) = snapshot else {
        panic!("{case}: expected header tuple");
    };
    let [
        frequencies,
        items,
        Data::U64(count),
        Data::U64(literals),
        Data::U64(distances),
    ] = fields.as_ref()
    else {
        panic!("{case}: wrong header tuple");
    };
    let (count, literals, distances) = (*count as usize, *literals as usize, *distances as usize);
    let widths: Vec<_> = codes.iter().map(|code| code >> 16).collect();
    assert_eq!(widths.len(), 320, "{case}");
    assert!(widths.iter().all(|&width| width <= 15), "{case}");

    // Compute the two trimmed prefixes from their last nonzero widths.
    let trimmed = |slice: &[u32], minimum: usize| {
        slice
            .iter()
            .rposition(|&width| width != 0)
            .map_or(minimum, |i| (i + 1).max(minimum))
    };
    assert_eq!(literals, trimmed(&widths[..288], 257), "{case}");
    assert_eq!(distances, trimmed(&widths[288..], 1), "{case}");
    let logical: Vec<_> = widths[..literals]
        .iter()
        .chain(&widths[288..288 + distances])
        .copied()
        .collect();

    // Construct the expected tokens per maximal run. The decoding check
    // below verifies the expansion and the earlier literal for symbol 16.
    let mut expected = Vec::new();
    let encode = |symbol: u32, extra: u32| symbol | extra << 5;
    let mut start = 0;
    while start != logical.len() {
        let width = logical[start];
        let end = start + logical[start..].iter().take_while(|&&w| w == width).count();
        let mut remaining = (end - start) as u32;
        if width == 0 {
            while remaining >= 11 {
                let size = remaining.min(138);
                expected.push(encode(18, size - 11));
                remaining -= size;
            }
            if remaining >= 3 {
                expected.push(encode(17, remaining - 3));
                remaining = 0;
            }
        } else {
            expected.push(width);
            remaining -= 1;
            while remaining >= 3 {
                let size = remaining.min(6);
                expected.push(encode(16, size - 3));
                remaining -= size;
            }
        }
        expected.extend(std::iter::repeat_n(width, remaining as usize));
        start = end;
    }
    let items = row(items);
    assert_eq!(items.len(), 320, "{case}");
    assert_eq!(count, expected.len(), "{case}");
    assert!(count <= logical.len(), "{case}");
    assert_eq!(&items[..count], expected.as_slice(), "{case}");
    assert!(items[count..].iter().all(|&unused| unused == 0), "{case}");

    let mut decoded = Vec::new();
    let mut histogram = vec![0; 19];
    for &item in &items[..count] {
        assert!(item <= 4082, "{case}");
        let symbol = item & 31;
        let extra = item >> 5;
        histogram[symbol as usize] += 1;
        let (width, size) = match symbol {
            literal @ 0..=15 if extra == 0 => (literal, 1),
            16 if extra <= 3 => (
                *decoded.last().filter(|&&last| last != 0).unwrap(),
                3 + extra,
            ),
            17 if extra <= 7 => (0, 3 + extra),
            18 if extra <= 127 => (0, 11 + extra),
            _ => panic!("{case}: invalid token {item}"),
        };
        decoded.extend(std::iter::repeat_n(width, size as usize));
    }
    assert_eq!(decoded, logical, "{case}");
    assert_eq!(row(frequencies), histogram, "{case}");
    assert_eq!(
        histogram.iter().copied().sum::<u32>() as usize,
        count,
        "{case}"
    );
    (count, literals, distances)
}

fn evaluate(
    jit: &JitProgramArtifact,
    artifact: &ProgramArtifact,
    output: usize,
    fields: &[(&str, Data)],
) -> Data {
    let memory = ManagedMemoryBudget::new(64 * 1024 * 1024);
    let arguments = inputs(artifact, fields, &memory);
    let mut values = vec![None; artifact.outputs().len()];
    let mut policy = limits();
    // This independent JIT uses the generic per-operation work meter.
    // The checked production admission bound is asserted separately.
    policy.execution.max_work = 1_000_000_000_000;
    jit.evaluate_into(&arguments, &mut values, policy, &memory)
        .unwrap();
    values[output]
        .as_ref()
        .unwrap()
        .canonical_data_draft()
        .unwrap()
}

#[test]
fn packed_header_tokens_decode_to_all_logical_widths() {
    let source = format!(
        "{}
header-probe(codes<[u32]>) => (out<([u32],[u32],u64,u64,u64)>) :=
  header := block-prepare-packed-header(codes)
  out := (header.freqs, header.items, header.num-items, header.num-litlen-syms, header.num-offset-syms).
header-probe(codes<[u32]>)
",
        huffman_tree_definitions()
    );
    let mut cases = vec![
        ("minimum".to_owned(), [0; 320]),
        (
            "alternating".to_owned(),
            std::array::from_fn(|i| if i % 2 == 0 { 1 } else { 15 }),
        ),
    ];
    let mut crossing = [0; 320];
    crossing[252..257].fill(7);
    crossing[288..293].fill(7);
    crossing[293] = 8;
    cases.push(("crossing".to_owned(), crossing));
    for size in [1, 2, 3, 10, 11, 138, 139] {
        let mut widths = [1; 320];
        widths[3..3 + size].fill(0);
        cases.push((format!("zero/{size}"), widths));
    }
    for size in [1, 2, 3, 4, 6, 7, 8] {
        let mut widths = [2; 320];
        widths[5..5 + size].fill(15);
        cases.push((format!("nonzero/{size}"), widths));
    }
    let (programs, output) = embedded_artifacts(&source);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        for (name, widths) in &cases {
            let codes: Vec<_> = widths
                .iter()
                .enumerate()
                .map(|(i, &width)| (width << 16) | ((i as u32 * 19) & 0xffff))
                .collect();
            let data = evaluate(&jit, &artifact, output, &[("codes", words(&codes))]);
            let bounds = read_header(&data, &codes, &format!("{form}/{name}"));
            match name.as_str() {
                "minimum" => assert_eq!(bounds, (2, 257, 1)),
                "alternating" => assert_eq!(bounds, (320, 288, 32)),
                "crossing" => {
                    assert_eq!((bounds.1, bounds.2), (257, 6));
                    let Data::Tuple(fields) = &data else {
                        unreachable!()
                    };
                    let items = row(&fields[1]);
                    assert!(items[..bounds.0].contains(&(16 | 3 << 5)));
                }
                _ => {}
            }
        }
    }
}

#[test]
fn packed_header_tokens_consume_canonical_and_degenerate_code_rows() {
    let source = format!(
        "{}
header-build(frequencies<[u32]>, literal-only<bool>) => (out<([u32],([u32],[u32],u64,u64,u64))>) :=
  initialized := [huff-get32(frequencies, ordinal) | ordinal <- 0u64..=320u64, ordinal < 320u64]
  built := optimal-build-parse-codes(initialized, deflate-table-permutation, deflate-table-reversed, literal-only)
  header := built.precode
  out := (built.tallied.codewords, (header.freqs, header.items, header.num-items, header.num-litlen-syms, header.num-offset-syms)).
header-build(frequencies<[u32]>, literal-only<bool>)
",
        huffman_tree_definitions()
    );
    let mut single = [0; 320];
    single[287] = 9;
    single[319] = 5;
    let mut normal = single;
    normal[0] = 31;
    normal[256] = 16;
    normal[288] = 8;
    normal[302] = 3;
    let (programs, output) = embedded_artifacts(&source);
    for (form, artifact) in ["source", "decoded"].into_iter().zip(programs) {
        let jit = JitProgramArtifact::compile(&artifact, &mech_stdlib::source_catalog()).unwrap();
        for (case, frequencies, literals_only) in [
            ("empty", [0; 320], false),
            ("single", single, false),
            ("normal", normal, false),
            ("literal-only", normal, true),
        ] {
            let data = evaluate(
                &jit,
                &artifact,
                output,
                &[
                    ("frequencies", words(&frequencies)),
                    ("literal-only", Data::Bool(literals_only)),
                ],
            );
            let Data::Tuple(values) = &data else {
                panic!("{form}/{case}: {data:?}")
            };
            let [codes, header] = values.as_ref() else {
                panic!("{form}/{case}: {data:?}")
            };
            let codes = row(codes);
            let (_, literals, distances) = read_header(header, &codes, &format!("{form}/{case}"));
            match case {
                "empty" => assert_eq!((literals, distances), (257, 2)),
                "single" => assert_eq!((literals, distances), (288, 32)),
                "normal" => {
                    assert_eq!((literals, distances), (288, 32));
                    assert!(codes[..288].iter().any(|word| word >> 16 > 1));
                    assert!(codes[288..].iter().any(|word| word >> 16 > 1));
                }
                "literal-only" => {
                    assert_eq!(distances, 2);
                    assert_eq!(&codes[288..290], &[65536, 65537]);
                    assert!(codes[290..].iter().all(|&word| word == 0));
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn checked_packed_header_binds_tokens_to_run_progress_and_initialized_rows() {
    let source = packed_header_frontier();
    for (form, artifact) in ["source", "decoded"]
        .into_iter()
        .zip(embedded_artifacts(&source).0)
    {
        let (_, tables) = decision(&artifact);
        let [region] = tables["huffman_header_runs"].as_array().unwrap().as_slice() else {
            panic!("{form}: {tables}");
        };
        assert_eq!(region["consumed"], true, "{form}: {region}");
        assert_eq!(region["search_consumed"], true, "{form}: {region}");
        let proof = &region["proof"];
        assert_eq!(proof["literal_bounds"], json!([257, 288]));
        assert_eq!(proof["distance_bounds"], json!([1, 32]));
        assert_eq!(proof["logical_width_bounds"], json!([258, 320]));
        assert_eq!(proof["maximum_width"], 15);
        assert_eq!(proof["visits"], json!([0, 321, 0]));
        assert_eq!(proof["search"]["visits_per_header"], json!([0, 320, 0]));
        assert_eq!(proof["search"]["terminal_may_read"], true);
        assert_eq!(proof["maximum_first_width_reads"], 320);
        assert_eq!(proof["maximum_frequency_reads"], 320);
        assert_eq!(proof["maximum_replacements"], 640);
        assert_eq!(proof["maximum_replacement_copy_bytes"], 433_920);
        assert_eq!(proof["maximum_item"], 4082);
        assert_eq!(proof["terminal_token_effects"], 0);
        assert_eq!(proof["initializers"][0]["yields"], 19);
        assert_eq!(proof["initializers"][1]["yields"], 320);
        let [precode] = tables["huffman_header_precode"]
            .as_array()
            .unwrap()
            .as_slice()
        else {
            panic!("{form}: {tables}");
        };
        assert_eq!(precode["consumed"], true, "{form}: {precode}");
        assert_eq!(precode["proof"]["visits"], json!([0, 0, 16]));
        assert_eq!(precode["proof"]["result_bounds"], json!([4, 19]));
        assert_eq!(precode["proof"]["maximum_row_reads"], 30);
    }
    let original_step =
        "out := (next-freqs, next-items, next-count, start + consumed, limit, width).";
    let original_backedge = "block-packed-header-runs(codes, literals, number, next-freqs, next-items, next-count, next-start, limit, width)";
    for (name, from, to) in [
        (
            "stalled",
            "consumed := huff-minimum(remaining, maximum)",
            "consumed := 0u64",
        ),
        (
            "overshoot",
            original_step,
            "out := (next-freqs, next-items, next-count, start + consumed + 1u64, limit, width).",
        ),
        ("symbol", "(18u64, 11u64, 138u64)", "(19u64, 11u64, 138u64)"),
        (
            "item",
            "huff-set32(items, number, item)",
            "huff-set32(items, number + 1u64, item)",
        ),
        ("width", ", nonzero, 65537u32)", ", nonzero, 1048577u32)"),
        (
            "row",
            original_backedge,
            "block-packed-header-runs(codes, literals, number, freqs, next-items, next-count, next-start, limit, width)",
        ),
        (
            "endpoint",
            original_backedge,
            "block-packed-header-runs(codes, literals, number, next-freqs, next-items, next-count, next-start, end, width)",
        ),
        (
            "cached-width",
            original_backedge,
            "block-packed-header-runs(codes, literals, number, next-freqs, next-items, next-count, next-start, limit, value)",
        ),
        (
            "extra-write",
            original_step,
            "replaced := huff-set32(next-freqs, 1u64, 9u32)\n  out := (replaced, next-items, next-count, start + consumed, limit, width).",
        ),
    ] {
        let mutated = source.replace(from, to);
        assert_ne!(mutated, source, "{name}");
        for (form, artifact) in ["source", "decoded"]
            .into_iter()
            .zip(embedded_artifacts(&mutated).0)
        {
            let (_, tables) = decision(&artifact);
            let [region] = tables["huffman_header_runs"].as_array().unwrap().as_slice() else {
                panic!("{name}/{form}: {tables}");
            };
            assert_eq!(region["status"], "refused", "{name}/{form}: {region}");
        }
    }
}

#[test]
fn checked_header_widening_requires_a_zero_terminal_arm() {
    let source = packed_header_frontier();
    for (case, from, to) in [
        (
            "frequency",
            "bits/wrapping-add(freq-start, sym)) | false => 0u32",
            "bits/wrapping-add(freq-start, sym)) | false => 1u32",
        ),
        (
            "permutation",
            "huff-get8(permutation, number - 1u64) | false => 0u8",
            "huff-get8(permutation, number - 1u64) | false => 1u8",
        ),
    ] {
        assert_eq!(source.matches(from).count(), 1, "{case}");
        let changed = source.replace(from, to);
        for (form, artifact) in ["source", "decoded"]
            .into_iter()
            .zip(embedded_artifacts(&changed).0)
        {
            let (_, tables) = decision(&artifact);
            if case == "frequency" {
                assert_eq!(
                    tables["phase_gathers"][0]["status"], "refused",
                    "{form}: {tables}"
                );
            } else {
                assert_eq!(
                    tables["huffman_header_runs"][0]["consumed"], true,
                    "{form}: {tables}"
                );
                assert!(
                    tables["huffman_header_precode"].is_null(),
                    "{form}: {tables}"
                );
            }
        }
    }
}

#[test]
fn checked_precode_trim_requires_a_bounded_permutation() {
    let source = packed_header_frontier();
    let invalid = source.replace(
        "deflate-table-permutation := [16u8 17u8 18u8",
        "deflate-table-permutation := [16u8 17u8 19u8",
    );
    assert_ne!(invalid, source);
    for (form, artifact) in ["source", "decoded"]
        .into_iter()
        .zip(embedded_artifacts(&invalid).0)
    {
        let (_, tables) = decision(&artifact);
        assert_eq!(
            tables["huffman_header_runs"][0]["consumed"], true,
            "{form}: {tables}"
        );
        assert!(
            tables["huffman_header_precode"].is_null(),
            "{form}: {tables}"
        );
    }
}

#[test]
fn checked_header_pricing_preserves_rank_and_read_only_row_lineage() {
    let source = packed_header_frontier().replace(
        "size := sequence/length(build.tallied.codewords)",
        "size := block-price-precode(build.precode.freqs, build.precode.codewords, deflate-table-precode-extra, 0u64, 0u64)",
    );
    for (form, artifact) in ["source", "decoded"]
        .into_iter()
        .zip(embedded_artifacts(&source).0)
    {
        let (_, tables) = decision(&artifact);
        let [price] = tables["huffman_header_prices"]
            .as_array()
            .unwrap()
            .as_slice()
        else {
            panic!("{form}: {tables}");
        };
        assert_eq!(price["consumed"], true, "{form}: {price}");
        let proof = &price["proof"];
        assert_eq!(proof["symbols"], json!([0, 19]));
        assert_eq!(proof["visits"], 20);
        assert_eq!(proof["maximum_reads"], 57);
        assert_eq!(proof["terminal_reads"], 0);
        let reads = proof["reads"].as_array().unwrap();
        assert_eq!(
            reads
                .iter()
                .map(|read| read["element_bytes"].as_u64().unwrap())
                .collect::<Vec<_>>(),
            [4, 4, 1]
        );
        assert!(
            reads
                .iter()
                .all(|read| read["physical_selectors"] == json!([1, 19]))
        );
    }

    let original = "block-price-precode(freqs, words, extras, sym + 1u64, next)";
    for (name, from, to) in [
        (
            "stalled",
            original,
            "block-price-precode(freqs, words, extras, sym, next)",
        ),
        (
            "substituted-row",
            original,
            "block-price-precode(words, words, extras, sym + 1u64, next)",
        ),
        (
            "terminal-read",
            "frequency := (more? | true => huff-word(huff-get32(freqs, sym)) | false => 0u64)",
            "frequency := huff-word(huff-get32(freqs, sym))",
        ),
    ] {
        let changed = source.replace(from, to);
        assert_ne!(changed, source, "{name}");
        for (form, artifact) in ["source", "decoded"]
            .into_iter()
            .zip(embedded_artifacts(&changed).0)
        {
            let (_, tables) = decision(&artifact);
            assert!(
                tables["huffman_header_prices"].is_null(),
                "{name}/{form}: {tables}"
            );
        }
    }
}
