"""Match both entry and numerical helper placement and verify the reached code."""
from pathlib import Path
import re
import subprocess
import sys

from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write


trial = sys.argv[1]
baseline = sys.argv[2]
primary = read(Path(trial + "-matched/plan.json"))
proof = read(Path(trial + "-proof/attribution.json"))


def code(binary, symbol):
    listing = subprocess.check_output([OBJDUMP, "-d", "--disassemble-symbols=" + symbol, binary], text=True)
    words = re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+(\S+)", listing)
    until = max(i for i, (_,_,op) in enumerate(words) if op.startswith("ret"))+1
    return int(words[0][0], 16), [w for _,w,_ in words[:until]]


results = {}
for key, evidence in proof.items():
    kernel,size = key.split("/")
    alternate = read(Path(trial + f"-placement-{kernel}-{size}", "plan.json"))
    pairs = {lane+"/primary": primary["actors"][lane][key] for lane in ("entry","whole")}
    pairs.update(alternate["actors"])
    result = {}
    for boundary, actors in pairs.items():
        matched = {}
        for kind, side, parent in (("before","A",baseline),("after","B",trial)):
            actor = actors[side]
            source = Path(actor["path"])
            binary = source / actor["binary"]
            assert digest(binary) == actor["binary_sha256"]
            original = Path(parent + "-qualified", key, "original", "entry.o")
            assert digest(source / "entry.o") == digest(original) == evidence[kind]["object_sha256"]
            symbol = evidence[kind]["symbol"]
            helper, reached = code(binary, symbol)
            assert reached == code(original, symbol)[1]
            matched[side] = dict(entry=actor["entry_address"],helper=helper)
        assert matched["A"] == matched["B"], (key,boundary,matched)
        result[boundary] = matched["A"]
    results[key] = result
    print(key, len(result), "verified entry and helper address pairs", flush=True)
write(Path(trial + "-placement-audit.json"), results)
