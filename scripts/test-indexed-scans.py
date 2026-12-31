"""Exercise checked indexed scans in original and decoded compact objects."""
import json
import runpy
import shutil
import struct
import subprocess
import sys
import tempfile
from collections import Counter
from pathlib import Path

API = runpy.run_path(str(Path(__file__).with_name("qualify-polybench-compact-call.py")))
ROWS = [(1., 1.), (-4., 7.), (5., -5.), (3., 1.), (-4., 7.), (5., -5.), (1., 1.)]
FILTER = """p := P<[f64]>
n := count<u64>
ids := [i | i <- 1u64..=n, p[i,1u64] >= p[1u64,1u64]]
[i | i <- ids, p[i,2u64] + p[i,1u64] > p[1u64,1u64]]
"""
SELECT = """p := P<[f64]>
#Choose(ids<[u64]:1,_>) => <u64>
  | :Scan(j<u64>, best<u64>, top<f64>)
  | :Done(result<u64>).
#Choose(ids) -> :Scan(1u64, 1u64, 0.0)
  :Scan(j, best, top)
    | j <= sequence/length(ids) -> {
        i := ids[j]
        score := p[i,1u64] * p[i,2u64]
        take := score >= top
        next := (take? | true => i | false => best)
        high := (take? | true => score | false => top)
      } -> :Scan(j + 1u64, next, high)
    | * -> :Done(best)
  :Done(result) => result.
n := count<u64>
#Choose([i | i <- 1u64..=n, p[i,1u64] >= -9.0])
"""
ORDER = """p := P<[f64]>
lt(a<u64>, b<u64>) => <bool> :=
  p[a,1u64] < p[b,1u64] || (p[a,1u64] == p[b,1u64] && p[a,2u64] < p[b,2u64]).
#Find(n<u64>) => <[u64]:1,_>
  | :Scan(i<u64>, lo<u64>, hi<u64>)
  | :Done(pair<[u64]:1,_>).
#Find(n) -> :Scan(2u64, 1u64, 1u64)
  :Scan(i, lo, hi)
    | i <= n -> {
        a := (lt(lo, i)? | true => lo | false => i)
        b := (lt(hi, i)? | true => i | false => hi)
      } -> :Scan(i + 1u64, a, b)
    | * -> :Done([k | k <- [lo, hi], k > 0u64])
  :Done(pair) => pair.
#Find(count<u64>)
"""


# Stable selection and minimum cost in the same pass. The winning
# row need not pass the filter.
BATCH = """+> sequence
p := P<[f64]>
#Offers(ids<[u64]:1,_>) => <[u64]:1,_>
  | :Scan(j<u64>, best<u64>, low<f64>, saved<[u64]:1,_>)
  | :Done(result<[u64]:1,_>).
#Offers(ids) -> :Scan(1u64, 1u64, 1000.0, sequence/with-capacity(0u64, 4u64))
  :Scan(j, best, low, saved)
    | j <= sequence/length(ids) -> {
        i := ids[j]
        cost := p[i,1u64] * p[i,2u64]
        take := cost <= low
        pick := (take? | true => i | false => best)
        score := (take? | true => cost | false => low)
        out := (cost > 1.0? | true => sequence/append(saved, i) | false => saved)
      } -> :Scan(j + 1u64, pick, score, out)
    | * -> :Done(sequence/append(saved, best))
  :Done(result) => result.
n := count<u64>
#Offers([i | i <- 1u64..=n])
"""


U32 = """p := P<[u32]>
value(k<u32>) => (x<f64>) :=
  integer := k<u64>
  x := integer<f64>."""


def u32_worker(meta, shape, count, expected):
    # The shared PolyBench worker owns f64 inputs. Bind the packed u32 file
    # to the actual matrix port here and inspect the final u64 row exactly.
    matrix, size = sorted(meta["inputs"], key=lambda p: p["type"]["words"], reverse=True)
    assert matrix["type"]["kind"]["array_element"]["kind"] == dict(
        scalar_bytes=4, signed=False, float=False)
    assert size["type"]["kind"] == dict(scalar_bytes=8, signed=False, float=False)
    assert meta["input_words"] == 7 and meta["output_words"] == 6
    assert list(API["leaves"](meta["output_types"][-1], 0)) == [("U64Matrix", 0)]
    rows, columns = shape
    return f"""#![allow(dead_code, unused_imports)]
mod compact_runtime;
use compact_runtime::{{Heap, NativeStatus}};
use std::ffi::c_void;
unsafe extern "C" {{
    fn mech_compact_closed_v2(heap: *mut c_void, input: *const u64, output: *mut u64) -> NativeStatus;
}}
fn main() {{
    let cells: Vec<_> = include_bytes!("cells.bin").chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap())).collect();
    let len = cells.len() as u64;
    assert_eq!(len, {rows} * {columns});
    let mut input = [0u64; 7];
    let base = {matrix["input_offset"]};
    input[base..base+6].copy_from_slice(&[cells.as_ptr() as u64, len, len, {rows}, {columns}, 0]);
    input[{size["input_offset"]}] = {count};
    let mut output = [0u64; 6];
    let mut heap = Heap::new();
    // The input slice and heap stay live until the exact output check.
    let status = unsafe {{
        mech_compact_closed_v2((&mut heap as *mut Heap).cast(), input.as_ptr(), output.as_mut_ptr())
    }};
    assert_eq!(status.status, 0, "failed at source origin {{}}", status.origin);
    let expected: &[u64] = &{expected};
    let [ptr, n, cap, rows, columns, _] = output;
    assert_eq!((n, rows, columns), (expected.len() as u64, 1, expected.len() as u64));
    assert!(n <= cap);
    if n != 0 {{
        assert!(ptr != 0 && ptr % 8 == 0);
        let actual = unsafe {{ std::slice::from_raw_parts(ptr as *const u64, expected.len()) }};
        assert_eq!(actual, expected);
    }}
    heap.discard_private();
    assert_eq!(heap.counters.live_payload_bytes, 0);
}}
"""


def check(driver, source, rows, expected, scans, *, excess=0, scalar=False, invalid=False, u32=False):
    inputs = dict(P=dict(shape=[len(rows), len(rows[0])], values=[x for row in rows for x in row]),
                  count=dict(u64=len(rows) + excess))
    shapes = [] if scalar else [[1, len(expected)]]
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        src = tmp / "scan.mec"
        src.write_text(source)
        if u32:
            assert not scalar
            cells = tmp / "cells.bin"
            cells.write_bytes(b"".join(struct.pack("<I", x) for x in inputs["P"].pop("values")))
            inputs["P"].update(file=str(cells), packed_le="u32")
        spec = tmp / "inputs.json"
        spec.write_text(json.dumps(inputs))
        for mode, name in (("emit-compact", "entry"), ("emit-compact-decoded", "decoded")):
            obj = tmp / (name + ".o")
            output = subprocess.check_output([driver, src, spec, "0", f"{mode}={obj}"], text=True)
            result = json.loads(output)
            assert result["status"] == "ok", result
            meta = API["read"](Path(result["metadata"]))
            kinds = Counter(s["kind"] for s in meta.get("indexed_scans", []))
            assert kinds == Counter(scans), (kinds, scans)
            assert obj.read_bytes() == (tmp / "entry.o").read_bytes()
        if u32:
            (tmp / "main.rs").write_text(u32_worker(meta, inputs["P"]["shape"], len(rows) + excess, expected))
        else:
            case = dict(inputs=inputs, expected=expected)
            (tmp / "packets.rs").write_text(API["packets"](case, meta, shapes))
            shutil.copyfile(API["WORKER"], tmp / "main.rs")
        shutil.copytree(API["RUNTIME"], tmp / "compact_runtime")
        command = ["rustc", "--edition=2024", "-C", "link-arg=entry.o", "main.rs", "-o", "worker"]
        subprocess.run(API["compact_runtime_link"](command, tmp / "entry.o"), cwd=tmp, check=True)
        proc = subprocess.run([tmp / "worker", "check"], text=True, capture_output=True, cwd=tmp)
        if excess or invalid:
            assert proc.returncode != 0 and "failed at source origin" in proc.stderr, proc
        else:
            assert proc.returncode == 0, proc
            if not u32:
                assert API["validation"](proc.stdout, len(expected), False)["actual"]["shapes"] == shapes


def check_u32(driver):
    # An odd stride and keys straddling the sign bit, including a secondary
    # unsigned comparison between two equal maximum primary keys.
    high, limit, exact = 2**31, 2**32 - 1, 2**24
    rows = [(0, 1, 0), (limit, 1, limit), (high + 1, 5, high + 3),
            (limit - 1, limit, limit), (exact, 2, exact + 1), (limit, high - 1, limit - 1),
            (high + 3, 4, high + 1), (1, 17, high + 1), (exact + 3, 5, exact + 1)]
    rank = ORDER.replace("P<[f64]>", "P<[u32]>").replace(",1u64]", ",3u64]")
    check(driver, rank, rows, [1, 4], ["lexicographic-extrema"], u32=True)
    # Two adjacent integers above 2**24 collapse if a load rounds via f32.
    # Exercise both current-row and fixed-row widening, then ordered ties.
    selection = U32 + """
n := count<u64>
ids := [i | i <- 1u64..=n, value(p[i,3u64]) > value(p[i,1u64])]
[i | i <- ids, value(p[i,3u64]) > value(p[5u64,1u64])]
"""
    check(driver, selection, rows, [3, 4, 5, 8], ["stable-filter"] * 2, u32=True)
    # A bounded numerator and denominator do not rule out division by zero.
    quotient = selection.replace("value(p[i,3u64]) > value(p[i,1u64])",
                                 "value(p[i,3u64]) / value(p[i,1u64]) > value(p[i,1u64])")
    check(driver, quotient, rows, [], ["stable-filter"] * 2, u32=True, invalid=True)
    batch = (BATCH.replace("p := P<[f64]>", U32)
             .replace("p[i,1u64] * p[i,2u64]", "value(p[i,3u64]) - value(p[i,1u64])")
             .replace("cost > 1.0", "cost > 0.0").replace("4u64))", "12u64))"))
    check(driver, batch, rows, [3, 4, 5, 8, 9], ["indexed-batch"], u32=True)
    check(driver, batch, rows, [], ["indexed-batch"], excess=1, u32=True)
    # The second lookup depends on this iteration's first lookup. It is
    # neither a captured row nor the loop cursor, so this scan must decline.
    nested = U32 + """
wide(k<u32>) => <u64> := k<u64>.
n := count<u64>
[i | i <- 1u64..=n, value(p[wide(p[i,1u64]),2u64]) > 0.0]
"""
    check(driver, nested, [(1, 0), (1, 9), (2, 0), (2, 4), (4, 0)], [3, 4, 5], [], u32=True)


def filtered_folds(driver):
    # Select positive and negative responses independently. Both
    # stable selections and both folds share one indirect read stream.
    program = """p := P<[f64]>
#Pick(ids<[u64]:1,_>) => <u64>
  | :Scan(j<u64>, best<u64>, top<f64>)
  | :Done(index<u64>).
#Pick(ids) -> :Scan(1u64, 99u64, 0.0)
  :Scan(j, best, top)
    | j <= sequence/length(ids) -> {
        i := ids[j]
        d := p[i,1u64] * p[i,2u64]
        take := d >= top
      } -> :Scan(j + 1u64, (take? | true => i | false => best), (take? | true => d | false => top))
    | * -> :Done(best)
  :Done(index) => index.
ids := [i | i <- 1u64..=count<u64>]
x := [i | i <- ids, p[i,1u64] * p[i,2u64] > 0.0]
[x, [#Pick(x)]]
"""
    scans = ["filter-fold", "filtered-extremum"]
    rows = [(1., 2.), (0., 4.), (-1., 9.), (2., 2.), (-4., -1.), (0., -0.)]
    check(driver, program, rows, [1, 4, 5, 5], scans)
    check(driver, program.replace("d >= top", "d > top"), rows, [1, 4, 5, 4], scans)
    check(driver, program, rows[1:3], [99], scans)
    check(driver, program, rows, [], scans, excess=1)
    check(driver, program, rows + [(1e308, 2.)], [], scans, invalid=True)
    # Opposite directions preserve the first/last winner, even on an odd tail.
    neg = program.split("ids := [i | i <-")[0].split("#Pick", 1)[1]
    neg = ("#Pick" + neg).replace("#Pick", "#Low").replace("d >= top", "d < top")
    both = program.replace("ids := [i | i <-", neg + "ids := [i | i <-").replace(
        "[x, [#Pick(x)]]", """y := [i | i <- ids, p[i,1u64] * p[i,2u64] < 0.0]
[[x, y], [#Pick(x), #Low(y)]]""")
    check(driver, both, rows + [(-1., 9.)], [1, 4, 5, 3, 7, 5, 3], scans * 2)
    # A different seed must execute the actual consumer, and a different
    # formula cannot be paired at all.
    check(driver, program.replace("99u64, 0.0", "99u64, 100.0"), rows, [1, 4, 5, 99], scans)
    check(driver, program.replace("d := p[i,1u64] *", "d := p[i,1u64] +"),
          rows, [1, 4, 5, 4], ["stable-filter", "indexed-extremum"])
    # Store the filtered range in narrower words and widen its elements
    # before subscripting. The winning index still comes from the range.
    packed = ("wide(k<u32>) => <u64> := k<u64>.\n"
              + program.replace("ids := [i | i <- 1u64..=count<u64>]\n", "")
              .replace("x := [i | i <- ids,", "x := [i<u32> | i <- 1u64..=count<u64>,")
              .replace("ids<[u64]", "ids<[u32]").replace("i := ids[j]", "i := wide(ids[j])")
              .replace("[x, [#Pick(x)]]", "[#Pick(x)]"))
    check(driver, packed, rows, [5], scans)
    # Adjacent contiguous generators share rows only if
    # the endpoints and endpoint conventions also agree.
    contiguous = both.replace("ids := [i | i <- 1u64..=count<u64>]\n", "").replace(
        "i <- ids,", "i <- 1u64..=count<u64>,")
    check(driver, contiguous, rows, [1, 4, 5, 3, 5, 3], scans * 2)
    check(driver, contiguous.replace("y := [i | i <- 1u64", "y := [i | i <- 4u64"),
          rows, [1, 4, 5, 5, 99], scans + ["stable-filter", "indexed-extremum"])
    equal = program.replace("d >= top", "d > top").replace("> 0.0]", ">= 0.0]")
    check(driver, equal, rows[1:3], [1, 99], scans)


def main(driver):
    filtered_folds(driver)
    keep = "stable-filter"
    best = "indexed-extremum"
    check(driver, FILTER, ROWS, [1, 4, 7], [keep, keep])
    check(driver, FILTER.replace("<- ids", "<- [ids, ids]"), ROWS, [1, 4, 7] * 2, [keep, keep])
    check(driver, FILTER, [(*r, 4.) for r in ROWS], [1, 4, 7], [keep, keep])
    check(driver, FILTER, ROWS, [1, 4, 7], [keep, keep], excess=1)
    check(driver, SELECT, ROWS, [4], [keep, best], scalar=True)
    check(driver, SELECT.replace(">= top", "<= top"), ROWS, [5], [keep, best], scalar=True)
    check(driver, SELECT.replace(">= top", "< top"), ROWS, [2], [keep, best], scalar=True)
    # Neither a comparison nor a later state update can hide a failed
    # arithmetic check. All inputs here are finite.
    huge = [(1., 1.), (1e308, 1e308), (2., 3.)]
    check(driver, FILTER, huge, [], [keep, keep], invalid=True)
    check(driver, SELECT, huge, [0], [keep, best], scalar=True, invalid=True)
    # Even a single changed state component must prevent recurrence fusion.
    check(driver, SELECT.replace("false => best", "false => i"), ROWS, [7], [keep], scalar=True)
    check(driver, ORDER, ROWS, [5, 3], ["lexicographic-extrema"])
    bounds = ["lexicographic-extrema"]
    # Interior rows have large secondary keys. Equal primaries, a final
    # replacement, and opposite signed zeros must retain the source tie rule.
    check(driver, ORDER, [(0., 3.), (8., 5.), (4., -99.), (2., 99.), (1., 3.),
                          (-0., 3.), (8., 5.), (3., 4.), (8., 6.)], [6, 9], bounds)
    check(driver, ORDER, [(0., 1.), (-0., 1.), (0., 1.)], [3, 1], bounds)
    check(driver, ORDER, [(5., 1.), (-4., 2.), (0., 9.), (2., -3.)], [2, 1], bounds)
    check(driver, ORDER, ROWS, [5, 3], bounds, excess=1)
    # Ranking offers by price, then quantity, in a wider table. Neither
    # the layout nor the key order matches a two-coordinate input.
    offers = [(42., 5., 90., 11.), (4., 2., 99., 9.), (7., 3., 2., 15.),
              (1., 1., 1., 9.), (0., 6., 0., 12.), (50., 3., 88., 15.)]
    rank = ORDER.replace("#Find", "#Rank").replace(",1u64]", ",4u64]")
    check(driver, rank, offers, [4, 3], bounds)
    check(driver, rank, ROWS, [1, 1], bounds, invalid=True)
    # A secondary test against the wrong primary is not lexicographic.
    wrong = ORDER.replace("p[a,1u64] == p[b,1u64]", "p[a,2u64] == p[b,2u64]")
    check(driver, wrong, ROWS, [5, 3], [])
    check(driver, FILTER.replace("1u64..=n", "3u64..=n"), ROWS, [4, 7], [keep, keep])
    check(driver, FILTER.replace("1u64..=n", "0u64..=n"), ROWS, [], [keep, keep], invalid=True)
    # More than a lookahead of sparse IDs, including an equal winner
    # across groups and a partial group at the end.
    sparse = [(3. if i % 19 == 0 else -10., 4.) for i in range(1024)]
    check(driver, SELECT, sparse, [1008], [keep, best], scalar=True)
    check(driver, SELECT.replace(">= top", "> top"), sparse, [1], [keep, best], scalar=True)
    check(driver, FILTER, sparse, list(range(1, 1025, 19)), [keep, keep])
    # A future invalid ID may be in a prefetch window. It must still
    # produce the original checked failure when its turn arrives.
    check(driver, FILTER.replace("<- ids", "<- [ids, [1025u64]]"), sparse, [],
          [keep, keep], invalid=True)
    # A short last group, growth, ties, and the independent minimum.
    combined = ["indexed-batch"]
    repeated = ROWS * 21
    costs = [x * y for x, y in repeated]
    kept = [i for i, x in enumerate(costs, 1) if x > 1]
    wins = [i for i, x in enumerate(costs, 1) if x == min(costs)]
    check(driver, BATCH, repeated, kept + [wins[-1]], combined)
    check(driver, BATCH.replace("cost <= low", "cost < low"), repeated, kept + [wins[0]], combined)
    check(driver, BATCH.replace("4u64))", "256u64))"), repeated, kept + [wins[-1]], combined)
    check(driver, BATCH, repeated, [], combined, excess=1)
    # Exercise both SIMD lanes and a scalar tail after speculative stores.
    for index in (4, 5, len(repeated) - 1):
        broken = repeated.copy()
        broken[index] = (1e308, 2.)
        check(driver, BATCH, broken, [], combined, invalid=True)
    # Source error after several speculative appends must still be reported.
    check(driver, BATCH.replace("4u64))", "256u64))"), repeated, [], combined, excess=1)
    # Direct scans can start inside the table. Preserve inclusive ties
    # across group boundaries and resume after exhausting each builder.
    direct = (BATCH.replace("ids<[u64]:1,_>", "n<u64>").replace("#Offers(ids)", "#Offers(n)")
              .replace("#Offers([i | i <- 1u64..=n])", "#Offers(n)")
              .replace(":Scan(1u64,", ":Scan(3u64,").replace("sequence/length(ids)", "n")
              .replace("i := ids[j]", "i := j").replace("4u64))", "1u64))"))
    check(driver, direct, repeated, kept + [wins[-1]], combined)
    check(driver, direct, repeated, [], combined, excess=1)
    # The indices can have different widths from the accumulator, whether
    # the scan reads the cursor, a packed u32 vector or a u64 vector.
    def small_output(source):
        return (source.replace("saved<[u64]", "saved<[u32]")
                .replace("with-capacity(0u64", "with-capacity(0u32")
                .replace("append(saved, i)", "append(saved, i<u32>)")
                .replace("sequence/append(saved, best)", "sequence/append([k<u64> | k <- saved], best)"))

    packed = (BATCH.replace("ids<[u64]", "ids<[u32]").replace("i := ids[j]", "k := ids[j]\n        i := k<u64>")
              .replace("#Offers([i |", "#Offers([i<u32> |"))
    for source in (small_output(direct), small_output(BATCH), packed, small_output(packed)):
        check(driver, source, repeated, kept + [wins[-1]], combined)
        check(driver, source, repeated, [], combined, excess=1)
    # The changing builder is not a fixed matrix. Its first read must
    # raise the ordinary bounds error even though the input table is valid.
    changing = small_output(BATCH.replace("p := P<[f64]>", U32).replace(
        "p[i,1u64] * p[i,2u64]", "value(saved[i,1u64]) * value(p[i,2u64])"))
    check(driver, changing, [(1, 2)] * 9, [], [], invalid=True, u32=True)
    # Sparse packed selectors exercise the lookahead and replay after
    # successfully appending several groups, including duplicate winners.
    few = packed.replace("[i<u32> | i <- 1u64..=n]", "[i<u32> | i <- 1u64..=49u64]")
    few = small_output(few.replace("4u64))", "64u64))"))
    check(driver, few, repeated * 4, [i for i in kept if i <= 49] + [47], combined)
    bad = few.replace("[i<u32> | i <- 1u64..=49u64]", "[[i<u32> | i <- 1u64..=49u64], [9999u32]]")
    check(driver, bad, repeated * 4, [], combined, invalid=True)
    # An observable change in either one's append or the other's
    # tie path must decline the fused schedule.
    check(driver, BATCH.replace("append(saved, i)", "append(saved, 2u64)"),
          repeated, [2] * len(kept) + [wins[-1]], [])
    check(driver, BATCH.replace("false => best", "false => i"), repeated,
          kept + [len(repeated)], [])
    check_u32(driver)
    print("Original and decoded checked scans passed")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions for checked scans")
    main(Path(sys.argv[1]).resolve())
