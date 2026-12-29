"""Link sampled MD Grid PCs to the matched workers' instruction words."""
from pathlib import Path
import re
import subprocess
import sys
from profile_radix_hot_paths import OBJDUMP
from recover_workers import digest, read, write

stem=sys.argv[1]
profile=Path(stem+"-md-grid-profile")
matched=read(Path(stem+"-matched/plan.json"))["actors"]["entry"]
receipt=read(profile/"results.json")

def words(text):
    items=re.findall(r"(?m)^[ \t]*([a-f0-9]+):[ \t]+([a-f0-9]{8})[ \t]+(\S+)",text)
    base=int(items[0][0],16)
    stop=max(i for i,(_,_,op) in enumerate(items) if op.startswith("ret"))+1
    return {int(address,16)-base:raw for address,raw,_ in items[:stop]}

out={}
for size,row in receipt.items():
    case=matched["md-grid/"+size]
    folder=profile/size
    assert digest(folder/"entry.o")==row["object_sha256"]==digest(Path(case["B"]["path"])/"entry.o")
    summary={}
    for label,actor,symbol,asm in (("mech","B","mech_compact_closed_v2","mech-entry.asm"),("clang","C","md","c-profile.asm")):
        timed=Path(case[actor]["path"])/case[actor]["binary"]
        assert digest(timed)==case[actor]["binary_sha256"]
        native=words(subprocess.check_output([OBJDUMP,"-d","--disassemble-symbols=_"+symbol,timed],text=True))
        sampled=words((folder/asm).read_text())
        assert set(native)==set(sampled)
        touched=[pc for pc in native if native[pc]!=sampled[pc]]
        if actor=="C":
            assert not touched
        counts=[]
        for period in (173,277):
            s=row["samples"][f"{label}-{period}"]
            stream=folder/(f"samples-{period}.txt" if actor=="B" else f"clang-{period}.samples")
            hits=[(int(n),int(pc)) for n,pc in re.findall(r"(?m)^1 (\d+) (\d+) ",stream.read_text())]
            nonmatching=sum(n for n,pc in hits if pc in touched)
            assert sum(n for n,pc in hits if pc in sampled)==s["symbols"]["entry"]
            counts.append(dict(entry_share=s["symbols"]["entry"]/sum(s["symbols"].values()),
                               stack_share=s["stack_samples"]/s["symbols"]["entry"],
                               different_samples=nonmatching))
        summary[label]=dict(matching_words=len(native)-len(touched),total_words=len(native),profiles=counts)
    out[size]=summary
    print(size,summary)
write(profile/"timed-word-audit.json",out)
