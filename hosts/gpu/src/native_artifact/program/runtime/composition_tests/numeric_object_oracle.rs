//! Read the native object returned by the public API. Both fixtures use
//! only direct product adapters with one layer of local calls, no workers,
//! no recursion and no writable stack arguments.
use crate::native_artifact::{
    NativeCompileError, NativeCompileLimits, emit_compact_numeric_object_with_limits,
    program::footprint::raw_frames::{self, Observed, Trace},
};
use std::collections::BTreeMap;

const ORDINARY: &str = "mech_compact_closed_v2";
const DIRECT: &str = "mech_compact_f64_into_v1";
const MATH: &str = "mech_compact_f64_products";
const REPLAY: &str = "mech_compact_closed_dynamic";

#[derive(Debug, Eq, PartialEq)]
struct Usage {
    entries: BTreeMap<String, u64>,
    frames: BTreeMap<String, u64>,
    text: u64,
    unpadded: u64,
}

fn measure(bytes: &[u8], raw: &Trace, wide: bool) -> Usage {
    let Observed {
        roots,
        calls,
        frames,
        text,
        unpadded,
    } = raw_frames::read(bytes, raw);
    for (caller, targets) in &calls {
        assert!(roots.contains(caller));
        assert!(targets.is_disjoint(&roots));
    }
    assert!(calls[ORDINARY].contains(MATH) && calls[ORDINARY].contains(REPLAY));
    assert!(calls[DIRECT].contains(MATH) && !calls[DIRECT].contains(REPLAY));

    if wide {
        assert!(frames[MATH] > frames[ORDINARY]);
        assert!(calls[ORDINARY].contains("mech_compact_f64_products_packed"));
    } else {
        assert!(frames[REPLAY] > frames[MATH]);
    }
    let mut entries = BTreeMap::new();
    for root in roots {
        let largest = calls[&root]
            .iter()
            .map(|target| frames[target])
            .max()
            .unwrap();
        let peak = frames[&root] + largest;
        eprintln!("numeric entry={root} calls={:?} peak={peak}", calls[&root]);
        entries.insert(root, peak);
    }
    Usage {
        entries,
        frames,
        text,
        unpadded,
    }
}

impl Usage {
    fn stack(&self) -> u64 {
        *self.entries.values().max().unwrap()
    }

    fn check(&self, metadata: &serde_json::Value, limits: NativeCompileLimits) {
        assert!(self.stack() <= limits.max_stack_bytes, "{self:?}");
        assert!(self.text <= limits.max_code_bytes, "{self:?}");
        assert_eq!(metadata["code_bytes"], self.text);
        assert_eq!(metadata["stack_bytes"], self.stack());
        assert_eq!(
            metadata["entry_stack_bytes"],
            serde_json::json!(self.entries)
        );
    }
}

#[test]
fn public_product_limits_cover_emitted_symbols_and_compiled_frames() {
    let catalog = mech_stdlib::source_catalog();
    for (wide, source) in [
        // Packed arithmetic has its own frame above the ordinary adapter.
        (
            true,
            "a := A<[f64]>\nb := B<[f64]>\nc := C<[f64]>\nd := D<[f64]>\ne := a ** b\nf := c ** d\ne ** f\n",
        ),
        // No product temporaries. This time dynamic replay is larger.
        (false, "A<[f64]> ** B<[f64]>\n"),
    ] {
        let mut first = None;
        for image in super::artifacts(source) {
            let compile = |limits| {
                raw_frames::capture(|| {
                    emit_compact_numeric_object_with_limits(
                        &image,
                        &catalog,
                        std::iter::empty(),
                        limits,
                    )
                })
            };
            let limits = NativeCompileLimits::default();
            let (baseline, raw) = compile(limits);
            let (bytes, metadata) = baseline.unwrap();
            let usage = measure(&bytes, &raw, wide);
            usage.check(&metadata, limits);
            assert!(usage.text > usage.unpadded);
            let mut cases = Vec::new();
            let stack = usage.stack();
            let code = usage.text;
            for (dimension, required) in [("stack_bytes", stack), ("code_bytes", code)] {
                for cap in [required - 1, required, required + 1] {
                    cases.push((dimension, required, cap));
                }
            }
            cases.push(("code_bytes", code, usage.unpadded));
            if wide {
                // Permit the wrapper but exclude even the smaller arithmetic body.
                let cap = usage.frames[MATH] - 1;
                assert!(usage.frames[ORDINARY] <= cap);
                cases.push(("stack_bytes", stack, cap));
            }
            if let Some(previous) = first.replace(usage) {
                assert_eq!(first.as_ref(), Some(&previous));
            }
            for (dimension, required, cap) in cases {
                let mut limits = limits;
                if dimension == "code_bytes" {
                    limits.max_code_bytes = cap;
                } else {
                    limits.max_stack_bytes = cap;
                }
                let (outcome, raw) = compile(limits);
                match outcome {
                    Err(NativeCompileError::Limit {
                        dimension: name,
                        required: need,
                        limit,
                    }) => {
                        assert_eq!((name, need, limit), (dimension, required, cap));
                        assert!(cap < required);
                    }
                    Err(other) => panic!("unexpected refusal: {other:?}"),
                    Ok((bytes, metadata)) => measure(&bytes, &raw, wide).check(&metadata, limits),
                }
            }
        }
    }
}
