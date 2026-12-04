"""Bind separately instrumented work counters to the scored artifacts."""
import re
import subprocess
from common import *

arms = {"A": BASE, "B": HERE/"qualified/arm/arm.json"}
scored = {lane: read(path) for lane,path in arms.items()}
records = {}
for side, expected in (("A",7360),("B",3640)):
    work = read(HERE/f"{side}-work.json")
    records[side] = {}
    for form in ("original","decoded"):
        report = work[f"gramschmidt/{form}"]
        case = scored[side]["inventory"]["cases"]["gramschmidt"][form]
        assert case["object"]["sha256"] == report["objects"]["scored"]
        actual = [line for line in report["trace"] if line.startswith("source-work actual ")]
        copies = sum(int(re.search(r"emitted_copy_bytes: (\d+)", line)[1]) for line in actual)
        assert copies == expected, (side,form,copies)
        assert sum(int(re.search(r"phase_calls: (\d+)", line)[1]) for line in actual) == 1
        assert report["full_liveout_transcript_matches"]
        assert report["run"]["storage"] == ["storage 3 16800 0 0 16800"] * 2
        obj = valid(case["object"])
        phase, = read(valid(case["metadata"]))["numeric_phases"]
        assembly = subprocess.check_output(["xcrun","llvm-objdump","-d",f"--disassemble-symbols=_{phase['symbol']}",obj],text=True)
        words = re.findall(r"(?m)^\s*[0-9a-f]+:\s*([0-9a-f]{8})\s",assembly)
        assert len(words)*4 == phase["code_bytes"], (len(words)*4, phase["code_bytes"])
        machine = hashlib.sha256(b"".join(int(word,16).to_bytes(4,"little") for word in words)).hexdigest()
        if side == "B":
            assert phase["projection_seed"]["upper"] is not None
            assert machine == records["A"][form]["numerical_phase_sha256"]
        records[side][form] = {
            "object_sha256": case["object"]["sha256"], "work_object": report["objects"]["observed"],
            "staging_copy_bytes": copies, "logical_reservations": 3, "owned_result_bytes": 16800,
            "numerical_phase_sha256": machine, "numerical_phase_bytes": len(words)*4,
        }
write(HERE/"physical-work.json",records)
print({key: report["original"] for key,report in records.items()},flush=True)
