from pathlib import Path
from collections import Counter
import re,sys
from attribute_window import decode
from recover_workers import read, write
candidate, base = sys.argv[1:]
report = {}
for stem, member in [(base, "before"), (candidate, "after")]:
    source = Path(stem + "-md-grid-profile")
    guard = ('fcmeq.2d','umaxp.4s','mov.d','cbnz') if member == "before" else ('fcmp','fccmp','b.eq')
    timing = read(Path(candidate + "-proof/results.json"))
    audit = read(source / "timed-word-audit.json")
    stamps = read(source / "results.json")
    for case, verification in timing.items():
        size = case.split("/")[-1]
        folder = source / size
        d = decode((folder/"mech-entry.asm").read_text())
        span = verification[member]
        reached = range(span["head"],span["backedge"]+1,4)
        assert sum(d[site][0] in guard for site in reached) == len(guard)
        results = []
        for period, proof in zip((173,277),audit[size]["mech"]["profiles"],strict=True):
            assert proof["different_samples"] == 0
            samples = Counter()
            for n, at in re.findall(r"(?m)^1 (\d+) (\d+) ", (folder/f"samples-{period}.txt").read_text()):
                if int(at) in d:
                    samples[int(at)] += int(n)
            assert len(samples) > 0
            total = sum(samples.values())
            assert total == stamps[size]["samples"][f"mech-{period}"]["symbols"]["entry"]
            per_guard = {d[site][0]: samples[site] for site in reached if d[site][0] in guard}
            repeat = sum(samples[site] for site in reached)
            results.append(dict(period=period,entry_samples=total,guard_hits=per_guard,guard_share=sum(per_guard.values())/total,
                loop_share=repeat/total,stack_share=proof["stack_share"]))
        report.setdefault(size,{})[member]=results
        print(size,member,"guard",*[f"{row['guard_share']:.1%}" for row in results],"loop",*[f"{row['loop_share']:.1%}" for row in results],flush=True)
write(Path(candidate+"-profile-guard-shares.json"),report)
