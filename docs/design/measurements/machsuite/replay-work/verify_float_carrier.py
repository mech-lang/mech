"""Replay ordered floating-point rows with exact output bits and first failures."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil

from recover_workers import read, run, write

PROBE = r'''
fn probe_call(label: &str, heap: &mut Heap<'_>, input: &[u64; INPUT_WORDS]) -> u64 {
    let mut out = [u64::MAX; OUTPUT_WORDS];
    let requests = heap.counters.payload_requests;
    let status = unsafe { active_entry((heap as *mut Heap).cast(), input.as_ptr(), out.as_mut_ptr()) };
    println!("{label} {} {} {}", status.status, status.origin, heap.counters.payload_requests - requests);
    if status.status == 0 {
        let [data, length, capacity, rows, columns, owner] = out;
        assert_eq!(Some(length), rows.checked_mul(columns));
        assert!(data != 0 && owner != 0 && capacity >= length);
        println!("shape {rows} {columns}");
        let live = unsafe { slice::from_raw_parts(data as *const u64, length as usize) };
        for word in live {
            println!("{word:016x}");
        }
    } else {
        assert_eq!(out, [u64::MAX; OUTPUT_WORDS]);
    }
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
    status.status
}

fn float_probe() {
    let mut heap = Heap::new();
    let mut bindings = Bindings::new();
    assert_eq!(probe_call("stock", &mut heap, &bindings.input), 0);
    let row = bindings.arrays[OFFSETS].windows(2).find(|row| row[0] < row[1]).unwrap();
    let first = row[0] as usize;
    for (i, word) in bindings.arrays[WEIGHTS].iter_mut().enumerate() {
        *word = [0.0, -0.0, f64::MIN_POSITIVE, -f64::MIN_POSITIVE, 1.0, -1.0][i % 6].to_bits();
    }
    assert_eq!(probe_call("signed zero and tiny terms", &mut heap, &bindings.input), 0);
    bindings.arrays[WEIGHTS][first] = f64::INFINITY.to_bits();
    probe_call("infinite term", &mut heap, &bindings.input);
    bindings.arrays[WEIGHTS][first] = 0x7ff8_0000_0000_1234;
    probe_call("quiet NaN term", &mut heap, &bindings.input);
    bindings.arrays[WEIGHTS][first] = 1.0f64.to_bits();
    let column = bindings.arrays[COLUMNS][first];
    bindings.arrays[COLUMNS][first] = bindings.arrays[VECTOR].len() as u64;
    assert_ne!(probe_call("bad vector index", &mut heap, &bindings.input), 0);
    bindings.arrays[COLUMNS][first] = u64::MAX;
    assert_ne!(probe_call("column increment overflow", &mut heap, &bindings.input), 0);
    bindings.arrays[COLUMNS][first] = column;
    assert_eq!(probe_call("retry", &mut heap, &bindings.input), 0);
}
'''


def replay(entries, folder):
    folder.mkdir(parents=True)
    for path in ("entry.o", "packets.rs"):
        shutil.copyfile(entries / path, folder / path)
    shutil.copytree(entries / "compact_runtime", folder / "compact_runtime")
    metadata = read(entries / "entry.metadata.json")
    order = [bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode()
             for port in metadata["inputs"]]
    assert set(order) == {"weights", "columns", "offsets", "vector"}
    constants = "\n".join(f"const {name.upper()}: usize = {i};" for i, name in enumerate(order))
    original = (entries / "entry.rs").read_text()
    anchor = '#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main() {'
    assert original.count(anchor) == 1
    probe = original.replace(anchor, anchor + "\n    float_probe();\n    return;")
    (folder / "entry.rs").write_text(probe + "\n" + constants + "\n" + PROBE)
    run(read(entries / "entry-link.json"), folder, "link")
    output = run(["./mech-entry"], folder, "probe")
    (folder / "probe.stdout").write_text(output)
    return output


def verify(before, after, out):
    def verify_one(task):
        size, form = task
        case = Path("spmv") / size / form
        baseline, candidate = [
            replay(path / case, out / size / form / role)
            for path, role in ((before, "parent"), (after, "candidate"))
        ]
        assert candidate == baseline, (size, form)
        print(size, form, "seven exact probe outcomes", flush=True)
        return f"{size}/{form}", dict(probe_count=7)

    cases = [(size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        record = dict(pool.map(verify_one, cases))
    write(out / "results.json", record)


if __name__ == "__main__":
    parser = ArgumentParser(description=__doc__)
    for arg in ("before", "after", "out"):
        parser.add_argument(arg, type=Path)
    args = parser.parse_args()
    verify(args.before.resolve(), args.after.resolve(), args.out.resolve())
