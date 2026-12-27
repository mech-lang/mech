"""Exercise checked indexed scans in original and decoded compact objects."""
import json
import runpy
import shutil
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


def check(driver, source, rows, expected, scans, *, excess=0, scalar=False):
    inputs = dict(P=dict(shape=[len(rows), len(rows[0])], values=[x for row in rows for x in row]),
                  count=dict(u64=len(rows) + excess))
    shapes = [] if scalar else [[1, len(expected)]]
    with tempfile.TemporaryDirectory() as directory:
        tmp = Path(directory)
        src = tmp / "scan.mec"
        src.write_text(source)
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
        case = dict(inputs=inputs, expected=expected)
        (tmp / "packets.rs").write_text(API["packets"](case, meta, shapes))
        shutil.copyfile(API["WORKER"], tmp / "main.rs")
        shutil.copytree(API["RUNTIME"], tmp / "compact_runtime")
        command = ["rustc", "--edition=2024", "-C", "link-arg=entry.o", "main.rs", "-o", "worker"]
        subprocess.run(API["compact_runtime_link"](command, tmp / "entry.o"), cwd=tmp, check=True)
        proc = subprocess.run([tmp / "worker", "check"], text=True, capture_output=True, cwd=tmp)
        if excess:
            assert proc.returncode != 0 and "failed at source origin" in proc.stderr, proc
        else:
            assert proc.returncode == 0, proc
            assert API["validation"](proc.stdout, len(expected), False)["actual"]["shapes"] == shapes


def main(driver):
    keep = "stable-filter"
    best = "indexed-extremum"
    check(driver, FILTER, ROWS, [1, 4, 7], [keep, keep])
    check(driver, FILTER.replace("<- ids", "<- [ids, ids]"), ROWS, [1, 4, 7] * 2, [keep, keep])
    check(driver, FILTER, [(*r, 4.) for r in ROWS], [1, 4, 7], [keep, keep])
    check(driver, FILTER, ROWS, [1, 4, 7], [keep, keep], excess=1)
    check(driver, SELECT, ROWS, [4], [keep, best], scalar=True)
    check(driver, SELECT.replace(">= top", "<= top"), ROWS, [5], [keep, best], scalar=True)
    check(driver, SELECT.replace(">= top", "< top"), ROWS, [2], [keep, best], scalar=True)
    # Even a single changed state component must prevent recurrence fusion.
    check(driver, SELECT.replace("false => best", "false => i"), ROWS, [7], [keep], scalar=True)
    check(driver, ORDER, ROWS, [5, 3], ["lexicographic-extrema"])
    print("Original and decoded checked scans passed")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions for checked scans")
    main(Path(sys.argv[1]).resolve())
