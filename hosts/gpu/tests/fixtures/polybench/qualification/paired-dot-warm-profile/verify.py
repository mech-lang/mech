"""Check the live code bytes and reproduce PC counts for the paired-dot profile."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import tarfile

folder = Path(__file__).resolve().parent
read = lambda name: json.loads((folder/name).read_bytes())
sha = lambda data: hashlib.sha256(data).hexdigest()
with tarfile.open(folder/"raw.tar.gz") as package:
    index = read("files.json")
    members = {m.name: package.extractfile(m).read() for m in package.getmembers() if m.isfile()}
    assert {name: sha(value) for name,value in members.items()} == index
summary = read("summary.json")
loop_data = read("loop-reach.json")["cases"]
for name, variants in summary["cases"].items():
    for arm, data in variants.items():
        label = f"{name}/{arm}/"
        assert sha(members[label+"entry.o"]) == data["from_scored_object"]
        linked = members[label+"linked-code.bin"]
        assert sha(linked) == data["loaded_code_sha256"]
        regions = loop_data[name][arm]["original"]["reach"]
        covered = set().union(*(set(loop["body_pcs"]) for loop in regions))
        ops = {}
        for m in re.finditer(r"(?m)^\s*([0-9a-f]+):\s+[0-9a-f]{8}\s+(\S+)([^\n]*)",
                             members[label+"disassembly.txt"].decode()):
            ops[int(m[1],16)] = (m[2],m[3])
        counts = Counter()
        for region in regions:
            for pc in region["body_pcs"]:
                op, args = ops[pc]
                if op.startswith(("ld1r","dup")):
                    counts[op] += region["iterations"]
                if op.startswith(("ldr","ldur","ldp","str","stur","stp")) and "[sp" in args:
                    counts["frame_memory"] += region["iterations"]
        assert dict(counts) == data["steady_blocks_weighted_by_reach"]
        for period, wanted in data["cases"].items():
            assert members[label+period+".bin"] == linked
            start, size = data["kernel_pc"], data["kernel_size"]
            observed = Counter()
            for line in members[label+period+".txt"].decode().splitlines():
                stage, hits, pc, _, symbol = line.split()
                if int(stage) != 1:
                    continue
                n, pc = int(hits), int(pc)
                observed["all"] += n
                if start <= pc < start + size:
                    observed["kernel"] += n
                if pc in covered:
                    observed["dot"] += n
                    observed["insn/"+ops[pc][0]] += n
                if pc < 0:
                    observed["external/"+symbol] += n
            assert wanted == dict(observed)
print("Verified eight matching live-code captures, both complete numerical images and all PC counts.")
