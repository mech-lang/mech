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


def check(driver, source, rows, expected, scans, *, excess=0, scalar=False, invalid=False):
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
        if excess or invalid:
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
    # Source error after several speculative appends must still be reported.
    check(driver, BATCH.replace("4u64))", "256u64))"), repeated, [], combined, excess=1)
    # An observable change in either one's append or the other's
    # tie path must decline the fused schedule.
    check(driver, BATCH.replace("append(saved, i)", "append(saved, 2u64)"),
          repeated, [2] * len(kept) + [wins[-1]], [])
    check(driver, BATCH.replace("false => best", "false => i"), repeated,
          kept + [len(repeated)], [])
    print("Original and decoded checked scans passed")


if __name__ == "__main__":
    if not __debug__:
        raise SystemExit("enable assertions for checked scans")
    main(Path(sys.argv[1]).resolve())
