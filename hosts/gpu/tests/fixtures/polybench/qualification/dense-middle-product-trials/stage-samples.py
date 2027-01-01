"""Attribute PC samples by reached reduction-loop ranges and report unknown work."""
from collections import Counter
from pathlib import Path
import json
import re
import subprocess
from common import SCRATCH, HERE, write

def locate(path):
    got = subprocess.check_output(["nm","-n",path],text=True)
    return {name:int(at,16) for at,name in re.findall(r"(?m)^([0-9a-f]+) [tT] (\S+)$",got)}

records={}
for selection,folder,study,role,body in (
    ("selected","current-selected-3mm-profile","paired-right-product-continuation","baseline","packed"),
    ("paired","paired-right-warm-profile","paired-right-product-continuation","packed","paired_right"),
    ("carried","carried-middle-warm-profile","carried-middle-product","packed","packed"),
):
    root=SCRATCH/folder
    scan=json.loads((root/"summary.json").read_bytes())["3mm"]
    stage_file=SCRATCH/study/"stage-work.json"
    observed=json.loads(stage_file.read_bytes())[role]["blocks"]
    physical=json.loads((SCRATCH/study/"physical-work.json").read_bytes())
    arm=("A" if role=="baseline" else "B")+"-original"
    assert scan["binding"]["mech_object"]==physical[arm]["object_sha256"]
    target=root/"3mm/mech-profile"
    symbols=locate(target)
    start=symbols[f"_mech_compact_f64_products_{body}"]
    # The sampler uses the earliest observed compact entry or arithmetic body.
    prefix=min(a for name,a in symbols.items() if name in {
        "_mech_compact_f64_products","_mech_compact_f64_products_packed",
        "_mech_compact_f64_products_paired_right","_mech_compact_closed_dynamic","_mech_compact_closed_v2",
    })
    end=start+physical[arm]["arithmetic"]["code_bytes"]
    counts={}
    for period in (127,223):
        hits=Counter()
        for row in (root/f"3mm/mech-{period}.txt").read_text().splitlines():
            if row.startswith("logical "):
                continue
            stage,count,pc,lr,name=row.split(" ",4)
            if stage!="1":
                continue
            at=prefix+int(pc)
            hits["entry samples"]+=int(count)
            if not start<=at<end:
                continue
            hits["reached arithmetic samples"]+=int(count)
            matches={block["stage"] for block in observed.values()
                     if block["loop_head_offset"]<=at-start<block["block_end_offset"]}
            assert len(matches)<=1,(selection,at,matches)
            if matches:
                hits[matches.pop()]+=int(count)
        counts[str(period)]=hits
    records[selection]={"object_sha256":scan["binding"]["mech_object"],"samples_by_period":counts}
write(HERE/"stage-samples.json",records)
print(json.dumps(records,indent=2))
