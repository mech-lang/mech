//! Test-only observation of frames before resource accounting. Read the
//! emitted Mach-O object separately to recover retained definitions, padding
//! and direct calls for fixtures with no indirect calls or stack arguments.
use cranelift_module::{FuncId, Module};
use cranelift_object::object::{
    File, Object, ObjectSection, ObjectSymbol, RelocationFlags, RelocationTarget,
    macho::ARM64_RELOC_BRANCH26,
};
use std::collections::{BTreeMap, BTreeSet};

pub struct RawFrame {
    pub name: String,
    pub locals: u64,
    pub align: u64,
    pub len: u64,
}

#[derive(Default)]
pub struct Trace {
    pub emitted: Vec<RawFrame>,
    pub admission: Option<super::NativeCodeFootprint>,
}

pub fn observe_limit(usage: super::NativeCodeFootprint) {
    FRAMES.with(|frames| {
        if let Some(trace) = &mut *frames.borrow_mut() {
            trace.admission = Some(usage);
        }
    });
}

thread_local! {
    static FRAMES: std::cell::RefCell<Option<Trace>> = const { std::cell::RefCell::new(None) };
}

pub fn capture<T>(compile: impl FnOnce() -> T) -> (T, Trace) {
    FRAMES.with(|frames| {
        assert!(frames.replace(Some(Trace::default())).is_none());
        (compile(), frames.take().unwrap())
    })
}

pub fn record(module: &dyn Module, id: FuncId, context: &cranelift_codegen::Context) {
    FRAMES.with(|frames| {
        if let Some(records) = &mut *frames.borrow_mut() {
            let buffer = &context.compiled_code().unwrap().buffer;
            records.emitted.push(RawFrame {
                name: module
                    .declarations()
                    .get_function_decl(id)
                    .name
                    .clone()
                    .unwrap(),
                locals: u64::from(buffer.frame_layout().unwrap().frame_to_fp_offset),
                align: u64::from(buffer.alignment).max(module.isa().symbol_alignment()),
                len: buffer.data().len() as u64,
            });
        }
    });
}

pub struct Observed {
    pub roots: BTreeSet<String>,
    pub calls: BTreeMap<String, BTreeSet<String>>,
    pub frames: BTreeMap<String, u64>,
    pub text: u64,
    pub unpadded: u64,
}

pub fn read(bytes: &[u8], trace: &Trace) -> Observed {
    // A retry reuses export names in a fresh module. Only its latest
    // definitions can appear in the returned object.
    let raw: BTreeMap<_, _> = trace.emitted.iter().map(|f| (f.name.as_str(), f)).collect();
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
        let RawFrame {
            locals, align, len, ..
        } = *raw[name.as_str()];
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
            "compiled symbol={name} offset={offset} len={len} align={align} sp_to_fp={locals}"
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
        assert!(at + 4 <= start + raw[caller.as_str()].len);
        // Only BL transfers here. The saved return address belongs to the
        // callee prologue, with no additional push at the call site.
        let branch = u32::from_le_bytes(text[at as usize..at as usize + 4].try_into().unwrap());
        assert_eq!(branch >> 26, 0b100101);
        let target = symbol.name().unwrap().strip_prefix('_').unwrap();
        calls
            .entry(caller.clone())
            .or_default()
            .insert(target.to_owned());
    }
    Observed {
        roots,
        calls,
        frames,
        text: end,
        unpadded,
    }
}
