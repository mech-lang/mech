//! Standalone closed numeric application linked by mech build.
#[allow(dead_code, reason = "standalone objects use only the runtime services selected by their plans")]
#[allow(unused_imports, reason = "standalone objects use a subset of the shared runtime reexports")]
mod compact_runtime;
use compact_runtime::{Heap, NativeStatus, OwnerStorage};
use std::{collections::BTreeMap, ffi::c_void, hint::black_box, time::Instant};

#[derive(Clone, Copy)]
#[allow(dead_code, reason = "generated layouts construct only the scalar and matrix variants present in this object")]
enum Kind {
    Matrix,
    F64,
    I64,
    U64,
}
include!("layout.rs");

fn read_inputs(text: &str) -> Result<Vec<Vec<u64>>, String> {
    let mut lines = BTreeMap::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        if let Some(name) = fields.next() {
            if lines.insert(name, fields).is_some() {
                return Err(format!("duplicate input {name}"));
            }
        }
    }
    let mut arrays = Vec::new();
    for &(name, kind, _, rows, cols) in INPUTS {
        let mut fields = lines
            .remove(name)
            .ok_or_else(|| format!("missing input {name}"))?;
        let invalid = || format!("invalid shape, value or length for {name}");
        let count = match kind {
            Kind::Matrix => {
                for extent in [rows, cols] {
                    if fields.next().and_then(|s| s.parse::<usize>().ok()) != Some(extent) {
                        return Err(invalid());
                    }
                }
                rows.checked_mul(cols).ok_or_else(invalid)?
            }
            _ => 1,
        };
        let mut array = Vec::new();
        for field in fields {
            if array.len() == count {
                return Err(invalid());
            }
            let word = match kind {
                Kind::Matrix | Kind::F64 => {
                    // IEEE intermediates do not relax the public input contract.
                    let value = field.parse::<f64>().map_err(|_| invalid())?;
                    if !value.is_finite() {
                        return Err(invalid());
                    }
                    value.to_bits()
                }
                Kind::I64 => field.parse::<i64>().map_err(|_| invalid())? as u64,
                Kind::U64 => field.parse::<u64>().map_err(|_| invalid())?,
            };
            array.push(word);
        }
        if array.len() != count {
            return Err(invalid());
        }
        arrays.push(array);
    }
    if !lines.is_empty() {
        return Err("unknown input".into());
    }
    Ok(arrays)
}

fn bind_words(arrays: &[Vec<u64>]) -> [u64; INPUT_WORDS] {
    let mut input = [0; INPUT_WORDS];
    for (&(_, kind, at, rows, cols), values) in INPUTS.iter().zip(arrays) {
        if matches!(kind, Kind::Matrix) {
            let cells = values.len() as u64;
            input[at..at + 6].copy_from_slice(&[
                values.as_ptr() as u64,
                cells,
                cells,
                rows as u64,
                cols as u64,
                0,
            ]);
        } else {
            input[at] = values[0];
        }
    }
    input
}

// This path has no heap or retained owners. The call creates its own
// exclusive result storage. Refusal discards unpublished bytes and
// re-enters the ordinary checked packet on the original input loans.
#[cfg(compact_direct_result)]
#[inline(never)]
fn direct(arrays: &[Vec<u64>], start: Option<Instant>, show: bool) -> bool {
    let input = bind(arrays);
    let mut data = std::mem::MaybeUninit::<[u64; RESULT_CELLS]>::uninit();
    // SAFETY: the emitted shape certificate covers the complete array.
    // The private result cannot alias the input packet or any input loan.
    let status = unsafe {
        mech_compact_f64_group_into_v1(
            black_box(input.as_ptr()),
            black_box(data.as_mut_ptr().cast()),
            RESULT_CELLS as u64,
        )
    };
    if status.status != 0 {
        return false;
    }
    let elapsed = start.map(|s| s.elapsed());
    // SAFETY: success implies every cell was initialized by the entry.
    let mut cells = unsafe { data.assume_init_ref() }.as_slice();
    if show {
        for &(r, c) in RESULT_SHAPES {
            let (matrix, rest) = cells.split_at(r * c);
            print!("{r} {c}");
            for &cell in matrix {
                print!(" {}", f64::from_bits(cell));
            }
            println!();
            cells = rest;
        }
    }
    if let Some(duration) = elapsed {
        eprintln!("whole {:.17e}", duration.as_secs_f64());
    }
    true
}

fn invoke(arrays: &[Vec<u64>], mode: Option<&str>, show: bool) -> Result<(), String> {
    #[cfg(compact_direct_result)]
    let timing = mode.filter(|_| show);
    #[cfg(not(compact_direct_result))]
    let timing = mode;
    let whole = timing == Some("whole");
    let start = whole.then(Instant::now);
    #[cfg(compact_direct_result)]
    if mode != Some("entry") && direct(arrays, start, show) {
        return Ok(());
    }
    let input = bind(arrays);
    let mut storage = OwnerStorage::default();
    let mut heap = Heap::with_owner_storage(&mut storage);
    let mut output = [u64::MAX; OUTPUT_WORDS];
    let start = if timing == Some("entry") {
        Some(Instant::now())
    } else {
        start
    };
    // SAFETY: the linked object and layout were generated together. Input
    // arrays are immutable and outlive the complete loan. Outputs and the
    // invocation heap are exclusive and separate from every input.
    let status = unsafe {
        active_entry(
            (&mut heap as *mut Heap<'_>).cast(),
            black_box(input.as_ptr()),
            black_box(output.as_mut_ptr()),
        )
    };
    let mut elapsed = start.map(|t| t.elapsed()).unwrap_or_default();
    if status.status != 0 {
        return Err(format!(
            "native failure {} at origin {}",
            status.status, status.origin
        ));
    }
    for &(kind, at) in OUTPUTS {
        let word = output[at];
        if matches!(kind, Kind::Matrix) {
            let count = output[at + 1];
            let (rows, cols) = (output[at + 3], output[at + 4]);
            if rows.checked_mul(cols) != Some(count)
                || count > output[at + 2]
                || count > isize::MAX as u64 / 8
                || (count != 0 && (word == 0 || word % 8 != 0))
            {
                return Err("invalid matrix result".into());
            }
            if show {
                print!("{rows} {cols}");
                if count != 0 {
                    // SAFETY: a successful entry returns a checked typed view
                    // into a live input or allocation owned by this heap.
                    let cells =
                        unsafe { std::slice::from_raw_parts(word as *const u64, count as usize) };
                    for &cell in cells {
                        print!(" {}", f64::from_bits(cell));
                    }
                }
                println!();
            }
        } else if show {
            match kind {
                Kind::F64 => println!("{}", f64::from_bits(word)),
                Kind::U64 => println!("{word}"),
                Kind::I64 => println!("{}", word as i64),
                Kind::Matrix => unreachable!(),
            }
        }
    }
    let cleanup = whole.then(Instant::now);
    drop(heap);
    drop(storage);
    if let Some(t) = cleanup {
        elapsed += t.elapsed();
    }
    if let Some(mode) = timing {
        eprintln!("{mode} {:.17e}", elapsed.as_secs_f64());
    }
    Ok(())
}

// A zero-initialized allocation followed by a read-only walk, matching
// the reference cache preparation. Explicitly filling a reserved Vec
// adds an entire dirty working set immediately before the native call.
fn walk_cache(count: usize) -> Result<(), String> {
    if count == 0 {
        return Ok(());
    }
    let layout = std::alloc::Layout::array::<f64>(count).map_err(|e| e.to_string())?;
    // SAFETY: nonzero layout, checked size. An all-zero word is +0.0.
    // Vec takes the global allocation with the original size and alignment.
    let data = unsafe { std::alloc::alloc_zeroed(layout) }.cast::<f64>();
    if data.is_null() {
        return Err("unable to allocate cache buffer".into());
    }
    let cache = black_box(unsafe { Vec::from_raw_parts(data, count, count) });
    let mut sum = 0.0;
    for value in black_box(&cache) {
        sum += *value;
    }
    black_box(sum);
    Ok(())
}

fn main() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let usage = "usage: APPLICATION INPUT_FILE [entry|whole [CACHE_BYTES]]";
    if args.is_empty() || args.len() > 3 {
        return Err(usage.into());
    }
    let mode = args.get(1).map(String::as_str);
    if !matches!(mode, None | Some("entry" | "whole")) {
        return Err(usage.into());
    }
    let text = std::fs::read_to_string(&args[0]).map_err(|e| e.to_string())?;
    let arrays = read_inputs(&text)?;
    if mode.is_some() {
        // Only a caller with a direct result needs to select between two
        // entries during warm-up. Packet calls do no timing in this pass.
        #[cfg(compact_direct_result)]
        invoke(&arrays, mode, false)?;
        #[cfg(not(compact_direct_result))]
        invoke(&arrays, None, false)?;
        if let Some(bytes) = args.get(2) {
            let n = bytes.parse::<usize>().map_err(|_| usage)? / 8;
            walk_cache(n)?;
        }
    }
    invoke(&arrays, mode, true)
}
