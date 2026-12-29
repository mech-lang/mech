"""Check segmented-prefix proofs against independent checked prefix values and the previous compiler."""
from argparse import ArgumentParser
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from pathlib import Path
import json
import shutil

from recover_workers import REPOSITORY, read, run, write
from verify_grouped_add_runs import HARNESS as GROUP_PROBE
from verify_range_replay import INJECT

@dataclass(frozen=True)
class Case:
    name: str
    width: int
    inverted: bool = False
    lag: int = 1
    shifted: bool = False
    clear: bool = False

    @property
    def admitted(self):
        return self.lag == 1 and not self.shifted and not self.clear

    def source(self):
        origin = "i" if self.shifted else "(i - 1u64)"
        condition = f"{origin} % {self.width}u64"
        previous = f"values[i - {self.lag}u64]"
        sum_expr = f"{previous} + values[i]" if self.inverted else f"values[i] + {previous}"
        def replacement(expression):
            return """{
        ~next := values
        next[i] = """ + expression + """
      } -> :Scan(next, old, i + 1u64)"""
        seed = replacement("0u64") if self.clear else ":Scan(values, old, i + 1u64)"
        update = replacement(sum_expr)
        if self.inverted:
            guard, first, second = "!=", update, seed
        else:
            guard, first, second = "==", seed, update
        return f"""first-arm(i<u64>) => (flag<bool>) :=
  flag := {condition} {guard} 0u64.

#Prefix(values<[u64]:1,12>, old<[u64]:1,12>, start<u64>, mode<u64>) => <([u64]:1,12, [u64]:1,12)>
  | :Start
  | :Scan(values<[u64]:1,12>, old<[u64]:1,12>, i<u64>)
  | :Done(values<[u64]:1,12>, old<[u64]:1,12>).
#Prefix(values, old, start, mode) -> :Start
  :Start
    | mode == 0u64 -> :Scan([values[j] | j <- 1u64..=12u64], old, start)
    | * -> :Scan(values, old, start)
  :Scan(values, old, i)
    | i >= 12u64 -> :Done(values, old)
    | first-arm(i) -> {first}
    | * -> {second}
  :Done(values, old) => (values, old).
#Prefix(values<[u64]:1,12>, old<[u64]:1,12>, start<u64>, mode<u64>)
"""

CASES = (
    Case("thirds", 3), Case("inverted", 5, inverted=True),
    Case("aligned",4), Case("wide",8), Case("full",11),
    Case("pairs", 2), Case("long", 19), Case("lag", 3, lag=2),
    Case("wrong-origin", 3, shifted=True), Case("clear-seed", 3, clear=True),
)

HARNESS = GROUP_PROBE.split("fn check(")[0] + r"""
fn check(start: u64, bad: usize, length: u64, owner: u64, mode: u64, deny: usize) {
    let mut data = [19, 22, 13, 15, 61, 19, 70, 58, 42, 74, 15, 78];
    if bad == 13 { data[0] = u64::MAX / WIDTH + 1; }
    else if bad == 14 {data.fill(u64::MAX / WIDTH);}
    else if bad > 0 { data[bad - 1] = u64::MAX; }
    let spare = [4, 56, 21, 64, 3, 6, 8, 18, 5, 11, 1, 2];
    let mut heap = Heap::new();
    let input = if owner == 0 { borrowed(&data, length) } else { owned(&mut heap, &data, length) };
    let saved = if owner == 2 { input } else { borrowed(&spare, 12) };
    let mut packet = [0; INPUT_WORDS];
    packet[VALUES..VALUES + 6].copy_from_slice(&input);
    packet[OLD..OLD + 6].copy_from_slice(&saved);
    packet[START] = start;
    packet[MODE] = mode;
    let mut output = [u64::MAX; 12];
    ALLOCATION.store(0, SeqCst);
    DENY_AT.store(deny, SeqCst);
    let status = unsafe { SYMBOL((&mut heap as *mut Heap).cast(), packet.as_ptr(), output.as_mut_ptr()) };
    DENY_AT.store(0, SeqCst);
    let attempts = ALLOCATION.load(SeqCst);
    let mut expected = data;
    let valid = (|| {
        if mode == 0 && length != 12 { return None; }
        for i in start..=11u64 {
            let seed = i.checked_sub(ANCHOR)? % WIDTH == 0;
            if seed && !CLEAR { continue; }
            if i == 0 || i > length { return None; }
            let n = (i - 1) as usize;
            expected[n] = if seed { 0 } else {
                let previous = n.checked_sub(LAG)?;
                expected[n].checked_add(expected[previous])?
            };
        }
        Some(())
    })().is_some();
    let trace = (start, bad, length, owner, mode, deny, status.status, status.origin);
    let mut visible = vec![];
    if status.status == 0 {
        assert!(valid, "{trace:?}");
        let n = if mode == 0 { 12 } else { length as usize };
        let unchanged = if owner == 2 { &data[..length as usize] } else { &spare };
        for (view, want) in output.chunks_exact(6).zip([&expected[..n], unchanged]) {
            assert_eq!(view[1], want.len() as u64, "{trace:?}");
            assert!(view[2] >= view[1] && view[3] * view[4] == view[1]);
            let got = unsafe { std::slice::from_raw_parts(view[0] as *const u64, want.len()) };
            assert_eq!(got, want, "{trace:?}");
            visible.extend_from_slice(got);
        }
    } else {
        assert!(!valid || (deny != 0 && attempts >= deny), "{trace:?}");
        assert_eq!(output, [u64::MAX; 12], "{trace:?}");
    }
    println!("{trace:?} {attempts} {} {} {} {} {visible:?}", heap.counters.payload_requests,
        heap.counters.initialized_bytes_copied, heap.counters.zeroed_bytes, heap.counters.live_payload_bytes);
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}
fn main() {
    let mut cases: Vec<(u64, usize, u64)> = (0..=13).map(|x| (x, 0, 12)).collect();
    cases.extend((1..=14).map(|x| (1, x, 12)));
    cases.extend([(u64::MAX, 0, 12), (6, 7, 12), (4, 4, 12), (2, 0, 7),
                  (1, 0, 10), (11, 0, 10), (7, 0, 11), (12, 0, 8)]);
    for (start, bad, length) in cases {
        for owner in [0, 1, 2] {
            for mode in [0, 1] {
                for deny in [0, 1, 2] { check(start, bad, length, owner, mode, deny); }
            }
        }
    }
}
"""

def probe(case, driver, form, folder, target):
    folder.mkdir(parents=True)
    (folder / "main.mec").write_text(case.source())
    inputs = {"start":{"u64":1}, "mode":{"u64":0}}
    for name in ("values","old"):
        inputs[name] = dict(shape=[1,12], element="u64", values=list(range(12)))
    write(folder / "inputs.json", inputs)
    selector = "emit-compact" if form == "original" else "emit-compact-decoded"
    response = json.loads(run([str(driver), "main.mec", "inputs.json", "0", selector + "=entry.o"],
                              folder, "compile"))
    assert response["status"] == "ok", response
    metadata = read(folder / "entry.metadata.json")
    runs = metadata.get("segmented_prefix_runs", [])
    if target and case.admitted:
        assert len(runs) == 1 and runs[0]["segment_width"] == case.width and runs[0]["last"] == 11, (case, runs)
    else:
        assert not runs, (case, runs)
    assert metadata["output_words"] == 12
    code = HARNESS.replace("SYMBOL", metadata["symbol"]).replace("INPUT_WORDS", str(metadata["input_words"]))
    code = code.replace("WIDTH", str(case.width)).replace("ANCHOR", str(int(not case.shifted)))
    code = code.replace("LAG", str(case.lag)).replace("CLEAR", str(case.clear).lower())
    for port in metadata["inputs"]:
        label = bytes.fromhex(port["name"].removeprefix("mech-source-input-")).decode().upper()
        code = code.replace(label, str(port["input_offset"]))
    (folder / "probe.rs").write_text(code)
    shutil.copytree(REPOSITORY / "hosts/gpu/src/native_artifact/compact_runtime", folder / "compact_runtime")
    runtime = folder / "compact_runtime/mod.rs"
    text = runtime.read_text()
    site = text.index("        if stride == 0 || alignment == 0", text.index("fn allocate_numeric_scratch<"))
    runtime.write_text(text[:site] + INJECT + text[site:])
    run(["rustc", "--edition=2024", "-O", "-C", "link-arg=entry.o", "probe.rs", "-o", "probe"], folder, "link")
    lines = run(["./probe"], folder, "execute").splitlines()
    assert len(lines) == 648, len(lines)
    write(folder / "outcomes.json", lines)
    return lines

def compare(before, after, out, case, form):
    name = f"{case.name}/{form}"
    baseline = probe(case, before, form, out / name / "before", True)
    candidate = probe(case, after, form, out / name / "after", True)
    if baseline != candidate:
        raise AssertionError((name, next((a, b) for a, b in zip(baseline, candidate) if a != b)))
    print(name, len(candidate), "identical checked outcomes", flush=True)
    return name, len(candidate)

if __name__ == "__main__":
    cli = ArgumentParser(description=__doc__)
    for name in ("before", "after", "out"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    jobs = [(case, form) for case in CASES for form in ("original", "decoded")]
    with ThreadPoolExecutor(max_workers=3) as pool:
        counts = dict(pool.map(lambda item: compare(args.before.resolve(), args.after.resolve(),
                                                   args.out, *item), jobs))
    write(args.out / "results.json", counts)
