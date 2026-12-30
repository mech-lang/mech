use super::super::{flow::Flow, recipes};
use super::*;
use crate::native_artifact::program::prepare::PreparedNativeProgram;
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::default_libcall_names;
use mech_engine::{CanonicalSourceFrontend, ProgramArtifact};
use mech_syntax::document::{
    AstNode, DocumentId, DocumentSyntax, ParseConfig, Revision, TextSnapshot,
    parse_canonical_document,
};

const SEGMENTS: &str = r#"#Pieces(data<[f64]:1,9>, keys<[u64]:1,9>, samples<[f64]:1,4>, start<u64>, end<u64>) => <f64>
  | :Step(at<u64>, sum<f64>)
  | :Done(sum<f64>).
#Pieces(data, keys, samples, start, end) -> :Step(start, 0.25)
  :Step(at, sum)
    | at < end -> {
        item := data[at + 1u64] * samples[keys[at + 1u64] + 1u64]
      } -> :Step(at + 1u64, sum + item)
    | * -> :Done(sum)
  :Done(sum) => sum.

reduce-row(data<[f64]:1,9>, keys<[u64]:1,9>, samples<[f64]:1,4>, stops<[u64]:1,6>, i<u64>) => (result<f64>) :=
  first := stops[i]
  last := stops[i + 1u64]
  result := #Pieces(data, keys, samples, first, last).

[reduce-row(data<[f64]:1,9>, keys<[u64]:1,9>, samples<[f64]:1,4>, stops<[u64]:1,6>, i) | i <- 1u64..=5u64]
"#;

fn forms(source: &str) -> [ProgramArtifact; 2] {
    let parsed = parse_canonical_document(
        TextSnapshot::new(DocumentId(284), Revision(1), source).unwrap(),
        ParseConfig::default(),
    );
    assert!(parsed.is_strictly_clean(), "{:?}", parsed.diagnostics);
    let artifact = CanonicalSourceFrontend
        .compile_document_with_catalog(
            &DocumentSyntax::cast(parsed.syntax()).unwrap(),
            mech_stdlib::source_catalog(),
        )
        .unwrap()
        .compile_artifact()
        .unwrap();
    let bytes = mech_engine::encode_program_artifact_bytecode_v1(&artifact).unwrap();
    let decoded = mech_engine::decode_program_artifact_bytecode_v1(&bytes).unwrap();
    [artifact, decoded]
}

fn derive(artifact: &ProgramArtifact) -> Option<Fold> {
    let catalog = mech_stdlib::source_catalog();
    let plan =
        mech_engine::native_artifact::lower_native_program_artifact_with_definition_table_limit(
            artifact,
            &catalog,
            u64::MAX,
        )
        .unwrap();
    let prepared = PreparedNativeProgram::prepare(artifact, &catalog, plan).unwrap();
    let plan = prepared.plan();
    let layout = Layout::derive(plan).unwrap();
    let flow = Flow::derive(plan).unwrap();
    let recipes = (0..plan.blocks().len())
        .map(|site| recipes::derive(plan, &layout, site))
        .collect::<Result<Vec<_>, _>>()
        .unwrap();
    let owners = OwnerFlow::derive(plan, &layout, &flow, &recipes).unwrap();
    Fold::derive(plan, &layout, &recipes, &owners, &|_| true, 0)
}

#[test]
fn segmented_fold_requires_matching_cursors_guard_and_ordered_update() {
    for source in [
        SEGMENTS.replace("at < end", "at <= end"),
        SEGMENTS.replace("keys[at + 1u64]", "keys[at + 2u64]"),
        SEGMENTS.replace("sum + item", "item + sum"),
        SEGMENTS.replace(":Step(at + 1u64,", ":Step(at + 2u64,"),
        SEGMENTS.replace("stops[i + 1u64]", "stops[i + 2u64]"),
        SEGMENTS.replace("=> sum.", "=> sum + 1.0."),
    ] {
        for form in forms(&source) {
            assert!(derive(&form).is_none(), "{source}");
        }
    }
}

#[test]
fn segmented_fold_preserves_seed_empty_rows_and_checked_indirect_reads() {
    for form in forms(SEGMENTS) {
        let fold = derive(&form).expect("ordered segmented fold");
        assert_eq!(fold.seed, 0.25f64.to_bits());
        let mut module = JITModule::new(
            JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
        );
        let id = fold.define(&mut module).unwrap();
        module.finalize_definitions().unwrap();
        type Entry =
            unsafe extern "C" fn(*mut f64, *const f64, *const u64, *const f64, *const u64) -> u64;
        // The plan has three immutable stream pointers and a table of segment boundaries.
        assert!(matches!(fold.segments, Segments::Offsets(_)));
        assert_eq!((fold.count, fold.terms, fold.length), (5, 9, 4));
        let call: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
        let data = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let samples = [-2.0, 3.0, -1.0, 2.0];
        let keys = [2, 3, 1, 2, 0, 2, 0, 2, 1];
        let stops = [0, 2, 2, 5, 4, 9];
        let run = |keys: &[u64; 9], stops: &[u64; 6]| {
            let mut out = [f64::NAN; 5];
            // All spans have the proved lengths and the output is private.
            let status = unsafe {
                call(
                    out.as_mut_ptr(),
                    data.as_ptr(),
                    keys.as_ptr(),
                    samples.as_ptr(),
                    stops.as_ptr(),
                )
            };
            (status, out)
        };
        let (status, out) = run(&keys, &stops);
        assert_eq!(status, 0);
        assert_eq!(out, [3.25, 0.25, -4.75, 0.25, -10.75]);
        for bad in [4, u64::MAX] {
            let mut broken = keys;
            broken[8] = bad;
            assert_ne!(run(&broken, &stops).0, 0);
        }
        assert_ne!(run(&keys, &[0, 1, 2, 3, 4, u64::MAX]).0, 0);
        assert_eq!(run(&keys, &[u64::MAX; 6]), (0, [0.25; 5]));

        // Exhaust every span, including an unaligned pair and a final
        // singleton. Out-of-range keys in skipped rows must not be read.
        for first in 0..=keys.len() {
            for last in first..=keys.len() {
                let mut ranged = [u64::MAX; 9];
                ranged[first..last].copy_from_slice(&keys[first..last]);
                let bounds = [u64::MAX, first as u64, last as u64, 0, 0, 0];
                let expected =
                    (first..last).fold(0.25, |sum, i| sum + data[i] * samples[keys[i] as usize]);
                let (status, result) = run(&ranged, &bounds);
                assert_eq!(status, 0);
                assert_eq!(result, [0.25, expected, 0.25, 0.25, 0.25]);
                for i in first..last {
                    for invalid in [4, 1u64 << 32, u64::MAX] {
                        ranged[i] = invalid;
                        assert_ne!(run(&ranged, &bounds).0, 0);
                    }
                    ranged[i] = keys[i];
                }
            }
        }
        // Exercise every split of two adjacent rows. In particular,
        // a short second row may put the following pair at an odd row.
        let dot = |range: std::ops::Range<usize>| {
            range.fold(0.25, |sum, i| sum + data[i] * samples[keys[i] as usize])
        };
        for first in 0..=keys.len() {
            for middle in first..=keys.len() {
                for end in middle..=keys.len() {
                    let bounds = [first as u64, middle as u64, end as u64, end as u64, 0, 0];
                    let expected = [dot(first..middle), dot(middle..end), 0.25, 0.25, 0.25];
                    let mut ranged = [u64::MAX; 9];
                    ranged[first..end].copy_from_slice(&keys[first..end]);
                    assert_eq!(run(&ranged, &bounds), (0, expected));
                    for i in first..end {
                        ranged[i] = 1u64 << 32;
                        assert_ne!(run(&ranged, &bounds).0, 0);
                        ranged[i] = keys[i];
                    }
                }
            }
        }
        assert_eq!(
            run(&keys, &[4, 1, 3, 8, 0, 0]),
            (0, [0.25, dot(1..3), dot(3..8), 0.25, 0.25])
        );
        assert_ne!(run(&keys, &[0, 2, u64::MAX, 9, 0, 0]).0, 0);
        assert_ne!(run(&keys, &[0, u64::MAX, 7, 9, 0, 0]).0, 0);
        // Summing the products before the seed would retain 0.25.
        let factors = [1.0e20, -1.0e20, 1.0, -0.0, 0.0, 1.0, -1.0, 2.0, -2.0];
        let ones = [1.0; 4];
        let mut result = [f64::NAN; 5];
        // The four input slices have the exact lengths proved above.
        let status = unsafe {
            call(
                result.as_mut_ptr(),
                factors.as_ptr(),
                keys.as_ptr(),
                ones.as_ptr(),
                [0, 2, 5, 5, 6, 9].as_ptr(),
            )
        };
        assert_eq!(status, 0);
        assert_eq!(result, [0.0, 1.25, 0.25, 1.25, -0.75]);

        // Finite operands can overflow either the product or the sum.
        // Empty segments do neither, even with the same operands.
        let huge = [f64::MAX; 9];
        let mut overflow = |factor: f64, bounds: &[u64; 6]| {
            let values = [factor; 4];
            // The input spans and private output have the proved lengths.
            unsafe {
                call(
                    result.as_mut_ptr(),
                    huge.as_ptr(),
                    keys.as_ptr(),
                    values.as_ptr(),
                    bounds.as_ptr(),
                )
            }
        };
        assert_ne!(overflow(2.0, &[0, 1, 1, 1, 1, 1]), 0);
        assert_ne!(overflow(1.0, &[0, 2, 2, 2, 2, 2]), 0);
        assert_eq!(overflow(2.0, &[0; 6]), 0);
        assert_eq!(result, [0.25; 5]);
    }
}

#[test]
fn fixed_fold_read_ahead_stays_inside_both_linear_spans() {
    for width in 0..=17 {
        for count in 0..=65 {
            let plan = kernel::read_ahead(width, count);
            if !(4..=16).contains(&width) {
                assert_eq!(plan, None);
                continue;
            }
            let stride = width * 8;
            let lead = 512_u64.div_ceil(stride);
            if count < 2 * lead {
                assert_eq!(plan, None);
                continue;
            }
            let (limit, bytes) = plan.expect("long fixed stream");
            assert!(limit >= count / 2 && limit < count);
            assert!((512..512 + stride).contains(&bytes));
            assert_eq!((limit - 1) * stride + bytes, (count - 1) * stride);
            assert_eq!(limit * stride + bytes, count * stride);
        }
    }
}

fn fixed_source(width: usize, rows: usize, length: usize) -> String {
    let cells = width * rows;
    format!(r#"#Block(data<[f64]:{cells},1>, keys<[u64]:{cells},1>, samples<[f64]:{length},1>, first<u64>) => <f64>
  | :Step(at<u64>, sum<f64>)
  | :Done(sum<f64>).
#Block(data, keys, samples, first) -> :Step(first, 0.5)
  :Step(at, sum)
    | at < first + {width}u64 -> {{
        term := data[at] * samples[keys[at] + 1u64]
      }} -> :Step(at + 1u64, sum + term)
    | * -> :Done(sum)
  :Done(sum) => sum.

[#Block(data<[f64]:{cells},1>, keys<[u64]:{cells},1>, samples<[f64]:{length},1>, (i - 1u64) * {width}u64 + 1u64) | i <- 1u64..={rows}u64]
"#)
}

#[test]
fn fixed_folds_visit_each_pending_lane_across_complete_and_partial_masks() {
    type Entry = unsafe extern "C" fn(*mut f64, *const f64, *const u64, *const f64) -> u64;
    for (width, rows) in [(8, 64), (9, 67), (16, 130)] {
        let source = fixed_source(width, rows, 3);
        for form in forms(&source) {
            let fold = derive(&form).expect("immutable fixed row spans");
            let mut module = JITModule::new(
                JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
            );
            let id = fold.define(&mut module).unwrap();
            module.finalize_definitions().unwrap();
            // The proved inputs are three immutable banks and a private
            // result. The module and all their storage outlive the call.
            let call: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
            let mut out = vec![f64::NAN; rows + 1];
            let mut weights = vec![0.0; rows * width];
            let mut keys = vec![0u64; rows * width];
            let samples = [-2.0, 1.0, 3.0];
            for row in 0..rows {
                let start = row * width;
                weights[start..start + 4].copy_from_slice(&[1.0e20, 1.0, -1.0e20, row as f64]);
                keys[start..start + 4].fill(1);
            }
            // Exercise all-empty, all-pending and each individual bit.
            for mode in 0..rows + 2 {
                for row in 0..rows {
                    let at = row * width + 4 + row % (width - 4);
                    let pending = mode == rows || mode == row;
                    weights[at] = if pending { 0.25 } else { 0.0 };
                    keys[at] = if pending { 2 } else { 0 };
                }
                let status = unsafe {
                    call(out.as_mut_ptr(), weights.as_ptr(), keys.as_ptr(), samples.as_ptr())
                };
                assert_eq!(status, 0);
                for (row, &word) in out[..rows].iter().enumerate() {
                    let extra = if mode == rows || mode == row { 0.75 } else { 0.0 };
                    assert_eq!(word.to_bits(), (row as f64 + extra).to_bits());
                }
                assert!(out[rows].is_nan());
                if mode < rows {
                    // A nonzero invalid suffix key must be rejected even
                    // when its weight is positive zero.
                    let last = (mode + 1) * width - 1;
                    weights[last] = 0.0;
                    keys[last] = u64::MAX;
                    let status = unsafe {
                        call(out.as_mut_ptr(), weights.as_ptr(), keys.as_ptr(), samples.as_ptr())
                    };
                    assert_ne!(status, 0);
                    keys[last] = 0;
                }
            }
        }
    }
}

#[test]
fn carried_keys_keep_the_exact_tail_and_fail_at_their_own_row() {
    for (width, rows, length) in [(4usize, 33usize, 7usize), (8, 18, 7), (10, 17, 7), (14, 11, 16384)]
    {
        let cells = width * rows;
        assert!(kernel::read_ahead(width as u64, rows as u64).is_some());
        let source = fixed_source(width, rows, length);
        let samples: Vec<_> = (0..length).map(|i| -2.5 + (i % 9) as f64).collect();
        let mut weights = vec![0.0; cells];
        let mut keys = vec![0; cells];
        for row in 0..rows {
            let active = (row + width / 2) % (width + 1);
            for at in 0..active {
                weights[row * width + at] = [1.0e20, -0.0, -1.0e20, 3.0][(row + at) % 4];
                keys[row * width + at] = ((row * 3 + at + 1) % length) as u64;
            }
        }
        let reference: Vec<_> = (0..rows)
            .map(|row| (row * width..(row + 1) * width).fold(0.5, |sum, at| {
                sum + weights[at] * samples[keys[at] as usize]
            }))
            .collect();

        for form in forms(&source) {
            let fold = derive(&form).expect("immutable fixed row spans");
            assert_eq!(fold.count, rows as u64);
            assert_eq!(fold.terms, cells as u64);
            let mut module = JITModule::new(
                JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names()).unwrap(),
            );
            let id = fold.define(&mut module).unwrap();
            module.finalize_definitions().unwrap();
            type Entry = unsafe extern "C" fn(*mut f64, *const f64, *const u64, *const f64) -> u64;
            // The three inputs and destination have the exact admitted spans.
            let call: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
            let run = |out: &mut [f64], keys: &[u64]| unsafe {
                call(out.as_mut_ptr(), weights.as_ptr(), keys.as_ptr(), samples.as_ptr())
            };
            let mut out = vec![f64::NAN; rows + 1];
            let expect_all = |actual: &[f64], expected: &[f64]| {
                for (value, expected) in actual.iter().zip(expected) {
                    assert_eq!(value.to_bits(), expected.to_bits());
                }
            };
            assert_eq!(run(&mut out, &keys), 0);
            expect_all(&out, &reference);
            assert!(out[rows].is_nan());
            for row in [2, rows - 1] {
                let at = row * width + 1;
                let saved = keys[at];
                for bad in [length as u64, u64::MAX] {
                    keys[at] = bad;
                    out.fill(f64::NAN);
                    assert_ne!(run(&mut out, &keys), 0, "{width} {rows} {at}");
                    // The first two rows finish even when the raw keys of
                    // the following row were already carried into the loop.
                    expect_all(&out[..2], &reference[..2]);
                    assert!(out[row..].iter().all(|value| value.is_nan()));
                }
                keys[at] = saved;
            }
            assert_eq!(run(&mut out, &keys), 0);
            expect_all(&out, &reference);
        }
    }
}

#[test]
fn fixed_fold_preserves_scalar_order_on_either_side_of_the_unroll_limit() {
    for width in [1usize, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 15, 16, 17] {
        let size = width * 3;
        let capacity = size + 3;
        let source = format!(
            r#"#Block(data<[f64]:{size},1>, keys<[u64]:{capacity},1>, samples<[f64]:3,1>, first<u64>) => <f64>
  | :Step(at<u64>, sum<f64>)
  | :Done(sum<f64>).
#Block(data, keys, samples, first) -> :Step(first, 0.5)
  :Step(at, sum)
    | at < first + {width}u64 -> {{
        term := data[at] * samples[keys[at] + 1u64]
      }} -> :Step(at + 1u64, sum + term)
    | * -> :Done(sum)
  :Done(sum) => sum.

[#Block(data<[f64]:{size},1>, keys<[u64]:{capacity},1>, samples<[f64]:3,1>, (i - 1u64) * {width}u64 + 1u64) | i <- 1u64..=3u64]
"#
        );
        for form in forms(&source) {
            let fold = derive(&form).expect("ordered fixed segments");
            assert!(matches!(fold.segments,Segments::Fixed(w) if w==width as u64));
            assert_eq!((fold.count, fold.terms, fold.length), (3, size as u64, 3));
            type Entry = unsafe extern "C" fn(*mut f64, *const f64, *const u64, *const f64) -> u64;
            let compile = |fold: &Fold| {
                let mut module = JITModule::new(
                    JITBuilder::with_flags(&[("opt_level", "speed")], default_libcall_names())
                        .unwrap(),
                );
                let id = fold.define(&mut module).unwrap();
                module.finalize_definitions().unwrap();
                // The fixed segment proof has exactly three immutable inputs.
                let call: Entry = unsafe { std::mem::transmute(module.get_finalized_function(id)) };
                (module, call)
            };
            let (_module, call) = compile(&fold);
            let data = (0..size)
                .map(|i| [1.0e20, 1.0, -1.0e20, 3.0][i % 4])
                .collect::<Vec<_>>();
            let mut keys = (0..size as u64).map(|i| i % 3).collect::<Vec<_>>();
            // Invalid spare keys must never be included in the checked prefix.
            keys.resize(capacity, u64::MAX);
            let samples = [1.0, 2.0, 1.0];
            let mut out = [f64::NAN; 3];
            let run = |out: &mut [f64; 3], keys: &[u64]| {
                // The generated call sees only the proved spans, including the
                // invalid-key check before any indirect dereference.
                assert_eq!(keys.len(), capacity);
                unsafe {
                    call(
                        out.as_mut_ptr(),
                        data.as_ptr(),
                        keys.as_ptr(),
                        samples.as_ptr(),
                    )
                }
            };
            assert_eq!(run(&mut out, &keys), 0);
            for (row, actual) in out.into_iter().enumerate() {
                let expected = (row * width..(row + 1) * width)
                    .fold(0.5f64, |sum, i| sum + data[i] * samples[keys[i] as usize]);
                assert_eq!(actual.to_bits(), expected.to_bits());
            }
            // Distinct factors in both lanes, including repeated keys.
            // Keep the low result of a cancellation and round the product
            // before its addition. A fused multiply-add changes the result.
            for (factors, values) in [
                ([-0.5, 1.0e20, 1.0, -1.0e20], [1.0, 1.0, -1.0]),
                (
                    [-0.5, -1.0, 1.0 + f64::EPSILON, -0.0],
                    [1.0, 1.0, 1.0 - f64::EPSILON],
                ),
                (
                    [f64::from_bits(1), -0.5, f64::MIN_POSITIVE, 2.5],
                    [2.0, -1.0, 3.0],
                ),
                ([0.0, -0.0, 2.0, -4.0], [-0.0, 1.0, 0.25]),
            ] {
                // Deliberately use an eight-byte displacement for the first
                // weight. A full vector or pair never needs extra alignment.
                let varied = (0..size + 1)
                    .map(|i| factors[(i + 3) % 4])
                    .collect::<Vec<_>>();
                let weight = &varied[1..];
                let keys = (0..size)
                    .map(|i| [0, 1, 2, 2, 1, 0][i % 6] as u64)
                    .chain(std::iter::repeat_n(u64::MAX, capacity - size))
                    .collect::<Vec<_>>();
                // The test owns all initialized buffers for the duration
                // of this synchronous call, with a separate output.
                let status = unsafe {
                    call(
                        out.as_mut_ptr(),
                        weight.as_ptr(),
                        keys.as_ptr(),
                        values.as_ptr(),
                    )
                };
                assert_eq!(status, 0);
                for (row, actual) in out.into_iter().enumerate() {
                    let expected = (row * width..(row + 1) * width)
                        .fold(0.5f64, |sum, i| sum + weight[i] * values[keys[i] as usize]);
                    assert_eq!(
                        actual.to_bits(),
                        expected.to_bits(),
                        "width={width}, row={row}"
                    );
                }
            }
            // All-zero records may be folded, but neither an invalid
            // index nor 0 * infinity may be hidden by a zero weight.
            if width >= 8 {
                let mut padded = vec![0.0_f64; size];
                let mut indices = vec![0u64; capacity];
                for row in 0..3 {
                    padded[row * width] = -0.5;
                    indices[row * width..row * width + 4].fill(1);
                }
                let check = |weights: &[f64], ids: &[u64], first: f64| {
                    let mut dst = [f64::NAN; 3];
                    let samples = [first, 1.0, -3.0];
                    // All descriptors retain their exact proved lengths.
                    let status = unsafe {
                        call(
                            dst.as_mut_ptr(),
                            weights.as_ptr(),
                            ids.as_ptr(),
                            samples.as_ptr(),
                        )
                    };
                    (status, dst)
                };
                for first in [
                    -2.0,
                    -0.0,
                    0.0,
                    2.0,
                    f64::MAX,
                    f64::INFINITY,
                    f64::NEG_INFINITY,
                    f64::NAN,
                    f64::from_bits(0x7ff0_0000_0000_1234),
                ] {
                    let (status, values) = check(&padded, &indices, first);
                    // A checked source must refuse a nonfinite result before
                    // publication, even when its zero-weight lanes were folded.
                    assert!(fold.checked);
                    assert_eq!(status == 0, first.is_finite());
                    for value in values {
                        if first.is_finite() {
                            assert_eq!(value.to_bits(), 0.0_f64.to_bits());
                        } else {
                            assert!(value.is_nan());
                        }
                    }
                }
                for at in 4..width {
                    indices[at] = u64::MAX;
                    assert_ne!(check(&padded, &indices, 2.0).0, 0);
                    indices[at] = 0;
                    padded[at] = 0.5;
                    assert_eq!(check(&padded, &indices, 2.0), (0, [1.0, 0.0, 0.0]));
                    padded[at] = 0.0;
                }
            }
            for at in 0..size {
                let old = keys[at];
                for bad in [3, 1_u64 << 32, 1_u64 << 63, u64::MAX] {
                    keys[at] = bad;
                    assert_ne!(run(&mut out, &keys), 0, "width={width} at={at} key={bad}");
                }
                keys[at] = old;
            }
            assert_eq!(run(&mut out, &keys), 0);
            if width >= 8 {
                // Exercise both signs of the first product in a padded
                // suffix with a carry that is still negative zero.
                let mut negative = fold;
                negative.seed = (-0.0_f64).to_bits();
                let (_negative_module, negative_call) = compile(&negative);
                let weights = vec![0.0_f64; size];
                let mut ids = vec![0u64; capacity];
                for row in 0..3 {
                    ids[row * width..row * width + 4].fill(1);
                }
                for first in [
                    -1.0_f64,
                    1.0,
                    -0.0,
                    0.0,
                    f64::MIN,
                    f64::MAX,
                    f64::from_bits(1),
                    -f64::from_bits(1),
                ] {
                    let values = [first, -1.0, 0.0];
                    let status = unsafe {
                        negative_call(
                            out.as_mut_ptr(),
                            weights.as_ptr(),
                            ids.as_ptr(),
                            values.as_ptr(),
                        )
                    };
                    assert_eq!(status, 0);
                    assert_eq!(out.map(f64::to_bits), [(first * 0.0).to_bits(); 3]);
                }
            }
        }
    }
}
