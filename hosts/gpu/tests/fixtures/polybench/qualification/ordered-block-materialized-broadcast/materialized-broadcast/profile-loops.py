"""Bind the selected 2mm profile to its two quartet reduction loops."""
from collections import Counter
from pathlib import Path
import json
import re
import subprocess

from common import BASE, HERE, SCRATCH, read, sha, write

source = SCRATCH / "current-selected-2mm-profile"
profile = read(source / "summary.json")["2mm"]
fingerprint = read(BASE)["inventory"]["cases"]["2mm"]["original"]["object"]["sha256"]
assert profile["binding"]["mech_object"] == fingerprint == sha(source / "2mm/entry.o")
folder = source / "2mm"
asm = (folder / "mech-arithmetic.asm").read_text()
symbols = {
    name: int(at,16)
    for at, name in re.findall(r"(?m)^([0-9a-f]+) [tT] (\S+)$",
                              subprocess.check_output(["nm","-n",folder/"mech-profile"],text=True))
}
origin = symbols["_mech_compact_f64_products"]
prefix = min(origin, symbols["_mech_compact_closed_v2"], symbols["_mech_compact_closed_dynamic"])
# Only the four-row paths are reached by the standard 16-row input.
# Each range contains a reached bounds branch or ordered arithmetic body.
loops = {"product before scaling": [(0x6fc,0x704),(0x748,0x7a4)],
         "product before final add": [(0x568,0x570),(0x5e0,0x634)]}
for window in loops.values():
    for start,end in window:
        assert asm.count(f"{origin+start:x}:") == 1
        if end != 0x7a4:
            assert asm.count(f"{origin+end:x}:") == 1
work = {}
for period in (127,223):
    counts = Counter()
    for line in (folder/f"mech-{period}.txt").read_text().splitlines():
        if line.startswith("logical "):
            continue
        stage,n,pc,_,symbol = line.split(" ",4)
        if stage!="1":
            continue
        counts["all entry samples"] += int(n)
        if symbol != "mech_compact_f64_products":
            continue
        counts["arithmetic samples"] += int(n)
        offset = prefix+int(pc)-origin
        for label,ranges in loops.items():
            if any(start<=offset<end for start,end in ranges):
                counts[label]+=int(n)
    assert counts["arithmetic samples"] == profile[f"mech-{period}"]["regions"]["arithmetic"]
    work[str(period)]=dict(counts)
    print(period, dict(counts))
write(HERE/"profile-loops.json",{"object_sha256":fingerprint,"ranges":loops,"periods":work})
