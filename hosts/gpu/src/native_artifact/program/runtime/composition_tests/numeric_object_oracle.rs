//! Read the native object returned by the public API. Both fixtures use
//! only direct product adapters with one layer of local calls, no workers,
//! no recursion and no writable stack arguments.
use crate::native_artifact::{
    NativeCompileError, NativeCompileLimits, emit_compact_numeric_object_with_limits,
    program::compact::PreparedObject,
};
use cranelift_object::object::{
    File, Object, ObjectSection, ObjectSymbol, RelocationFlags, RelocationTarget,
    macho::ARM64_RELOC_BRANCH26,
};
use std::collections::{BTreeMap, BTreeSet};

const ORDINARY: &str = "mech_compact_closed_v2";
const DIRECT: &str = "mech_compact_f64_into_v1";
const MATH: &str = "mech_compact_f64_products";
const REPLAY: &str = "mech_compact_closed_dynamic";

#[derive(Debug, Eq, PartialEq)]
struct Usage {
    entries: BTreeMap<String, u64>,
    text: u64,
    unpadded: u64,
}

fn measure(bytes: &[u8], raw: &BTreeMap<String, (u64, u64, u64)>, wide: bool) -> Usage {
    let object = File::parse(bytes).unwrap();
    let section = object.section_by_name("__text").unwrap();
    let text = section.data().unwrap();
    let mut symbols = BTreeMap::new();
    let mut roots = BTreeSet::new();
    for sym in object
        .symbols()
        .filter(|s| s.section_index() == Some(section.index()))
    {
        let name = sym.name().unwrap().strip_prefix('_').unwrap().to_owned();
        if sym.is_global() {
            roots.insert(name.clone());
        }
        assert!(
            symbols
                .insert(sym.address() - section.address(), name)
                .is_none()
        );
    }
    let mut end = 0u64;
    let mut unpadded = 0u64;
    let mut frames = BTreeMap::new();
    for (&offset, name) in &symbols {
        let (locals, align, len) = raw[name];
        // Mach-O has no symbol lengths. Check placement against the actual
        // compiled lengths, including padding before the following function.
        assert_eq!(offset, end.next_multiple_of(align));
        end = offset + len;
        unpadded += len;
        let body = &text[offset as usize..end as usize];
        // The frame offset begins below the saved fp/lr pair. Check for
        // stp x29, x30, [sp, #-16]! after any pointer authentication.
        assert!(
            body.chunks_exact(4)
                .take(2)
                .any(|word| word == 0xa9bf7bfdu32.to_le_bytes())
        );
        frames.insert(name.clone(), locals + 16);
        eprintln!(
            "numeric symbol={name} offset={offset} len={len} align={align} sp_to_fp={locals}"
        );
    }
    assert_eq!(end, section.size());
    let mut calls = BTreeMap::<String, BTreeSet<String>>::new();
    for (at, reloc) in section.relocations() {
        let RelocationTarget::Symbol(id) = reloc.target() else {
            continue;
        };
        let symbol = object.symbol_by_index(id).unwrap();
        if symbol.section_index() != Some(section.index()) {
            continue;
        }
        assert!(matches!(
            reloc.flags(),
            RelocationFlags::MachO {
                r_type: ARM64_RELOC_BRANCH26,
                ..
            }
        ));
        let (start, caller) = symbols.range(..=at).last().unwrap();
        assert!(at + 4 <= start + raw[caller].2);
        // Only BL transfers here. The saved return address belongs to the
        // callee prologue, with no additional push at the call site.
        let branch = u32::from_le_bytes(text[at as usize..at as usize + 4].try_into().unwrap());
        assert_eq!(branch >> 26, 0b100101);
        let target = symbol.name().unwrap().strip_prefix('_').unwrap();
        assert!(roots.contains(caller) && !roots.contains(target));
        calls
            .entry(caller.clone())
            .or_default()
            .insert(target.to_owned());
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
        text: end,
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
                PreparedObject::with_raw_frames(|| {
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
                let cap = raw[MATH].0 + 16 - 1;
                assert!(raw[ORDINARY].0 + 16 <= cap);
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
