use super::*;
use mech_core::ValueDataDraft as Data;
use mech_gpu::native_artifact::NativeCompileLimits;

const SHARED: &str = include_str!("../../../../libraries/mechdeflate/mechdeflate.mec");
const LEVEL6: &str = include_str!("../../../../libraries/mechdeflate/level6.mec");
const LEVEL12_ENTRY: &str = "\ndeflate-compress-into(input<[u8]>, output<[u8]>)\n";
const LEVEL6_ENTRY: &str = "\ndeflate-compress-level6-into(input<[u8]>, output<[u8]>)\n";

fn level6_artifacts(entry: &str) -> ([ProgramArtifact; 2], usize) {
    let shared = SHARED.replace("\r\n", "\n");
    let level6 = LEVEL6.replace("\r\n", "\n");
    let definitions = shared.strip_suffix(LEVEL12_ENTRY).unwrap();
    let level6 = level6.strip_suffix(LEVEL6_ENTRY).unwrap();
    let source = format!("{definitions}\n\n{level6}\n{entry}\n");
    // The CLI assembly retains only shared definitions reachable from L6.
    // Keep all shared definitions for this embedded test and allow more parser work.
    let mut parse = ParseConfig::default();
    parse.limits.fuel *= 2;
    parse.limits.max_events *= 2;
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(0x4c365345), Revision(1), source).unwrap(),
        parse,
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let syntax = DocumentSyntax::cast(parsed.syntax()).unwrap();
    let product = CanonicalSourceFrontend
        .compile_document_with_catalog(&syntax, mech_stdlib::source_catalog())
        .unwrap();
    let result = product
        .document_outputs()
        .iter()
        .rev()
        .find(|output| output.kind == SourceDocumentOutputKind::Program)
        .unwrap()
        .output as usize;
    let artifact = product.compile_artifact().unwrap();
    let bytecode = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytecode).unwrap();
    ([artifact, decoded], result)
}

fn bytes(input: &[u8]) -> Data {
    Data::Matrix(input.iter().copied().map(Data::U8).collect())
}

fn noise(length: usize) -> Vec<u8> {
    let mut state = 0xd0e1_87b3u32;
    (0..length)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            state as u8
        })
        .collect()
}

fn policy() -> NativeProgramExecutionLimits {
    let mut policy = limits();
    // The general JIT charges each possible full history-row copy on
    // every indexed replacement. Keep a finite budget for the 128 KiB cases.
    let work = 1_u64 << 48;
    policy.execution.max_work = work;
    // The instrumented JIT needs 5,387,632 bytes before the first input.
    policy.execution.max_transport_bytes = 8 * 1024 * 1024;
    policy.library.max_output_elements = Some(200_000);
    policy.library.max_compute_work = Some(work);
    policy.library.max_comparison_work = Some(work);
    policy
}

fn on_compiler_stack(run: fn()) {
    std::thread::Builder::new()
        .name("mechdeflate-level6".into())
        .stack_size(32 * 1024 * 1024)
        .spawn(run)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn mechdeflate_level6_roundtrips_blocks_and_preserves_prefix() {
    on_compiler_stack(|| {
        // The linked history admits distances below 32,768. Test the last
        // admitted distance and the first excluded one with the same bytes.
        let stored_span = 128 * 1024;
        let match_begin = stored_span - 32 * 1024;
        let mut boundary = noise(stored_span);
        let mut inside_window = boundary.clone();
        inside_window.extend_from_within(match_begin + 1..match_begin + 2_049);
        boundary.extend_from_within(match_begin..match_begin + 2_048);
        // A stored island starts a fresh dictionary for the suffix.
        let mut mixed = b"abcd".repeat(8_192);
        let middle = noise(32_768);
        mixed.extend_from_slice(&middle);
        mixed.extend_from_slice(&[b'x'; 512]);
        mixed.extend_from_slice(&middle[512..2_560]);
        mixed.extend_from_slice(&[b'y'; 512]);
        // The old key at offset 64 can alias offset 65,600 in a wrapped
        // position. The bytes at the newer position cannot extend that match.
        let mut wrapped = vec![b'A'; 65_536];
        wrapped[64..68].copy_from_slice(b"Q7xy");
        wrapped.extend_from_slice(&[b'B'; 4_096]);
        wrapped[66_048..66_052].copy_from_slice(b"Q7xy");
        let cases = [
            ("empty", vec![], 0),
            ("tiny", b"abc".to_vec(), 0),
            ("fixed", b"ABCDx--BCDEFGH--ABCDEFGH".repeat(2), 1),
            ("dynamic", b"Mech Mech Mech ".repeat(2_000), 2),
            ("history at distance 32767", inside_window, 2),
            ("history at distance 32768", boundary, 0),
            ("stored span between compressed spans", mixed, 2),
            ("history position wraps", wrapped, 2),
        ];
        let ([source, decoded], result) =
            level6_artifacts("deflate-compress-level6-into(input<[u8]>, output<[u8]>)");
        let mut reference = Vec::new();
        for (form, artifact) in [("source", source), ("decoded", decoded)] {
            let jit = JitProgramArtifact::compile_with_limits(
                &artifact,
                &mech_stdlib::source_catalog(),
                NativeCompileLimits {
                    max_nodes: 81_920,
                    max_definition_table_bytes: 512 * 1024 * 1024,
                    // The generic JIT includes per-operation instrumentation.
                    // Its full-function test image measures 34,210,956 bytes.
                    max_code_bytes: 40 * 1024 * 1024,
                    ..NativeCompileLimits::default()
                },
            )
            .expect("compile Level 6 with Cranelift");
            let mut streams = Vec::new();
            for (name, raw, kind) in &cases {
                let prefix = b"prior bytes";
                let memory = ManagedMemoryBudget::new(128 * 1024 * 1024);
                let args = inputs(
                    &artifact,
                    &[("input", bytes(raw)), ("output", bytes(prefix))],
                    &memory,
                );
                let aliases = args.clone();
                let mut output = vec![None; artifact.outputs().len()];
                jit.evaluate_into(&args, &mut output, policy(), &memory)
                    .unwrap_or_else(|error| panic!("{form}/{name}: {error:?}"));
                let Data::Matrix(encoded) = output[result]
                    .as_ref()
                    .unwrap()
                    .canonical_data_draft()
                    .unwrap()
                else {
                    panic!("{form}/{name}: expected a byte row")
                };
                let encoded: Vec<u8> = encoded
                    .iter()
                    .map(|cell| match cell {
                        Data::U8(byte) => *byte,
                        _ => panic!("{form}/{name}: expected a byte"),
                    })
                    .collect();
                assert!(encoded.starts_with(prefix), "{form}/{name}");
                let stream = &encoded[prefix.len()..];
                assert_eq!((stream[0] >> 1) & 3, *kind, "{form}/{name}");
                assert_eq!(
                    miniz_oxide::inflate::decompress_to_vec(stream).unwrap(),
                    *raw,
                    "{form}/{name}"
                );
                match *name {
                    "history at distance 32767" => assert_eq!(stream.len(), 131_189, "{form}"),
                    "history at distance 32768" => assert_eq!(stream.len(), 133_135, "{form}"),
                    "stored span between compressed spans" => assert_eq!(stream.len(), 34_930, "{form}"),
                    _ => {}
                }
                assert!(
                    args.iter()
                        .zip(&aliases)
                        .all(|(before, after)| before.shares_frozen_storage(after))
                );
                drop((args, aliases, output));
                assert_eq!(memory.used_bytes(), 0, "{form}/{name}");
                println!("{form}/{name}: {} -> {} bytes", raw.len(), stream.len());
                streams.push(encoded);
            }
            if form == "source" {
                reference = streams;
            } else {
                assert_eq!(streams, reference);
            }
        }
    });
}

#[test]
fn mechdeflate_level6_prefers_a_longer_match_one_byte_ahead() {
    on_compiler_stack(|| {
        let program = "
test-tokens(input<[u8]>) => (out<[u64]>) :=
  length := sequence/length(input)
  history := [0u64 | i <- 0u64..=1023u64]
  tokens := sequence/with-capacity(0u64, length / 3u64)
  sampled := level6-collect-window(input, history, tokens, 0u64, 0u64, 0u64, length, length, 10u64, length, false)
  out := sampled.tokens.
test-tokens(input<[u8]>)
";
        let raw = b"ABCDx--BCDEFGH--ABCDEFGH";
        let (artifacts, result) = level6_artifacts(program);
        for (form, artifact) in ["source", "decoded"].into_iter().zip(artifacts) {
            let jit = JitProgramArtifact::compile_with_limits(
                &artifact,
                &mech_stdlib::source_catalog(),
                NativeCompileLimits {
                    max_nodes: 8_192,
                    ..NativeCompileLimits::default()
                },
            )
            .expect("compile Level 6 match collector with Cranelift");
            let memory = ManagedMemoryBudget::new(16 * 1024 * 1024);
            let args = inputs(&artifact, &[("input", bytes(raw))], &memory);
            let mut output = vec![None; artifact.outputs().len()];
            jit.evaluate_into(&args, &mut output, policy(), &memory)
                .unwrap();
            let Data::Matrix(tokens) = output[result]
                .as_ref()
                .unwrap()
                .canonical_data_draft()
                .unwrap()
            else {
                panic!("{form}: expected the packed token row");
            };
            // ABCD matches at position zero. Deferring leaves the final A
            // literal and matches BCDEFGH from ten bytes before position 17.
            // The small-block collector packs position, distance and length.
            // The writer derives the Huffman slots when it consumes this token.
            let token = (17 << 25) | (10 << 9) | 7;
            assert_eq!(tokens.last(), Some(&Data::U64(token)), "{form}: {tokens:?}");
        }
    });
}
