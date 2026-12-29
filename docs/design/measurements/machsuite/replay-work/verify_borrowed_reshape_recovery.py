"""Check reshape recovery at corresponding allocation sites and all bounded sites."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import sys

from recover_workers import read, write
import verify_backprop_cached_publication as recover

a, b, dest = sys.argv[1:]
out = Path(dest)
old = "for deny in [1, 2, 9, 32, 64, count / 2, count - 1, count] {"
assert recover.PROBE.count(old) == 1
recover.PROBE = recover.PROBE.replace(old, "for deny in 1..=36 {")


def summaries(raw):
    words = [line for line in raw.splitlines() if line.startswith("word ")]
    evaluations = [line for line in raw.splitlines() if not line.startswith("word ")]
    assert len(words) == 5251 and len(evaluations) == 75
    pairs = {}
    for evaluation in evaluations:
        *names, status, origin, attempts, requests, size, copied, zeroed, live = evaluation.split()
        pairs[" ".join(names)] = list(map(int, (status, origin, attempts, requests, size, copied, zeroed, live)))
    return words, pairs


def check(case):
    size, form = case
    path = Path("backprop", size, form)
    runs = [recover.replay(Path(stem + "-qualified", path), out / size / form / label)
            for label, stem in (("A", a), ("B", b))]
    before, bounded_a = runs[0]
    after, bounded_b = runs[1]
    assert bounded_a == bounded_b, ("bounded", case)
    precise_a, stats_a = summaries(before)
    precise_b, stats_b = summaries(after)
    assert precise_a == precise_b == summaries(bounded_a)[0]
    assert stats_a["short targets"][:2] == stats_b["short targets"][:2]
    assert stats_a["short targets"][0] != 0
    steps = read(Path("cases", "backprop", size, "typed-inputs.json"))["examples"]["shape"][0]
    assert stats_a["stock"][2:4] == [20 * steps, 20 * steps]
    assert stats_b["stock"][2:4] == [19 * steps, 19 * steps]
    assert stats_a["stock"][4] - stats_b["stock"][4] == 1536 * steps
    assert stats_a["stock"][5:] == stats_b["stock"][5:]
    for site in [*range(1, 12), *range(13, 21)]:
        moved = site - int(site > 12)
        assert stats_a[f"deny {site}"][:2] == stats_b[f"deny {moved}"][:2], (
            case, site, stats_a[f"deny {site}"], stats_b[f"deny {moved}"]
        )
    print(size, form, stats_a["stock"][3], "to", stats_b["stock"][3],
          "requests and exact bounded/allocation-origin recovery", flush=True)
    return "/".join(case), dict(automatic_before=stats_a, automatic_after=stats_b,
                               workspace=summaries(bounded_a)[1], removed_first_step_allocation=12)


with ThreadPoolExecutor(max_workers=3) as pool:
    write(out / "results.json", dict(pool.map(check, [
        (size, form) for size in ("small", "stock", "large") for form in ("original", "decoded")
    ])))
