"""Diagnostic timing slices for the published Gram–Schmidt Object and exact complete-call control."""
import hashlib
from itertools import permutations
import json
from pathlib import Path
import random
import re
import runpy
import shutil
from statistics import median
import struct
import subprocess
import sys

HERE = Path(__file__).resolve().parent
SCRATCH = HERE.parents[1]
sys.path.insert(0, str(SCRATCH / "atax-four-producer-rows"))
native = runpy.run_path(str(SCRATCH / "atax-four-producer-rows/count-native.py"))
planfile = HERE.parent / "final/assembled/plan.json"

def digest(path):
    with Path(path).open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()

def write(path, value):
    with path.open("x") as f:
        json.dump(value, f, indent=2)
        f.write("\n")

def call(*words, cwd=HERE):
    return subprocess.check_output(list(map(str,words)), cwd=cwd, text=True)

def fingerprint(actor):
    p = Path(actor["argv"][0])
    assert digest(p) == actor["sha256"]
    return p

def symbols(image):
    return {name:int(pc,16) for pc,name in re.findall(
        r"(?m)^([a-f0-9]+) [A-Za-z] (\S+)$",call("nm", "-n", image))}

def make_probe(original):
    root=HERE/"probe"
    root.mkdir()
    for name in ("entry.o","main.rs","automatic.rs","packets.rs"):
        shutil.copyfile(original.parent/name,root/name)
    shutil.copytree(original.parent/"compact_runtime",root/"compact_runtime")
    source=root/"automatic.rs"
    text=source.read_text()
    marker='    let status = allocations.track(|| unsafe {\n        active_entry('
    assert text.count(marker)==1
    text=text.replace(marker,"    let entry_start = timed.then(Instant::now);\n"+marker)
    marker="    let compute = seconds(start);\n    inspect_status"
    assert text.count(marker)==1
    text=text.replace(marker,"    let entry = seconds(entry_start);\n"+marker)
    marker='        println!("sample {:.17e}", (compute + cleanup).as_secs_f64());'
    assert text.count(marker)==1
    text=text.replace(marker, marker+'''
        println!("adapter {} {} {}", compute.saturating_sub(entry).as_nanos(),
            entry.as_nanos(), cleanup.as_nanos());''')
    source.write_text(text)
    obj=root/"entry.o"
    asm=call("xcrun","llvm-objdump","-d","-r",obj)
    site = lambda symbol,kind: int(re.search(
        rf"(?m)^\s*([0-9a-f]+):\s+ARM64_RELOC_{kind}\s+_{symbol}$",asm).group(1),16)
    allocation = site("mech_compact_allocate_inline_f64_output_group","GOT_LOAD_PAGE21")
    phase = site("mech_compact_numeric_5","BRANCH26")
    region = native["disassemble"](obj)
    allocator, = [a for a in range(allocation,allocation+64,4) if region[a]["op"]=="blr"]
    assert region[phase]["op"]=="bl"
    base=symbols(obj)["_mech_compact_closed_v2"]
    markers={"entry":base+4,"allocation_start":allocator-4,"allocation_end":allocator+4,
             "phase_start":phase-4,"phase_end":phase+4}
    for address in list(markers.values())[1:]:
        assert region[address]["op"] in {"mov","ldr","ldur","str","stur","cmp","add"}, region[address]
    expected={key:(address-base,region[address]["word"]) for key,address in markers.items()}
    program=[".text",".p2align 2"]
    for i, (offset,word) in enumerate(expected.values()):
        name="_pb_mark_"+str(i)
        program.extend((f".globl {name}", f".no_dead_strip {name}", f"{name}:",
            "sub sp, sp, #160", "stp x16, x17, [sp]", "isb", "mrs x17, cntvct_el0",
            "adrp x16, _pb_ticks@PAGE", "add x16, x16, _pb_ticks@PAGEOFF",
            f"str x17, [x16, #{8*i}]", "ldp x16, x17, [sp]", "add sp, sp, #160",
            f".long 0x{word:08x}",f".globl {name}_return",f"{name}_return:", "nop"))
    (root/"marks.s").write_text("\n".join(program)+"\n")
    (root/"ticks.c").write_text('''#include <inttypes.h>
#include <stdint.h>
#include <stdio.h>
uint64_t pb_ticks[5];
__attribute__((destructor)) static void print_ticks(void) {
    uint64_t hz;
    __asm__ volatile("mrs %0, cntfrq_el0" : "=r"(hz));
    fprintf(stderr, "ticks %" PRIu64, hz);
    for (unsigned i = 0; i < 5; ++i)
        fprintf(stderr, " %" PRIu64, pb_ticks[i]);
    fprintf(stderr, "\\n");
}
''')
    call("clang","-c","marks.s","-o","marks.o",cwd=root)
    call("clang","-c","ticks.c","-o","ticks.o",cwd=root)
    link=json.loads((original.parent/"qualification.json").read_text())["link"]
    assert link[-3:]==["main.rs","-o","worker"]
    call(*link[:-3],"-C","link-arg=marks.o","-C","link-arg=ticks.o",
         "main.rs","-o","linked",cwd=root)
    baseline=(root/"linked").read_bytes()
    text=bytearray(baseline)
    names=symbols(root/"linked")
    base=names["_mech_compact_closed_v2"]
    touched=[]
    for i, (offset,word) in enumerate(expected.values()):
        current=base+offset
        start=names[f"_pb_mark_{i}"]
        end=names[f"_pb_mark_{i}_return"]
        s=native["fileoffset"](text,current)
        t=native["fileoffset"](text,end)
        assert struct.unpack_from("<I",text,s)[0]==word
        assert struct.unpack_from("<I",text,t)[0]==0xd503201f
        struct.pack_into("<I",text,s,native["jump"](current,start))
        struct.pack_into("<I",text,t,native["jump"](end,current+4))
        touched.extend((s,t))
    marked=root/"marked"
    marked.write_bytes(text)
    marked.chmod(0o755)
    for place in touched:
        text[place:place+4]=baseline[place:place+4]
    assert baseline==text
    call("codesign","--force","--sign","-",marked)
    return root,expected

def cells(stdout):
    rows = [s for s in stdout.splitlines() if not s.startswith(("sample ","adapter "))]
    assert "call warm 0 0" in rows and "call actual 0 0" in rows
    assert len([r for r in rows if r.startswith("word ")])==4200
    return rows

def read_sample(log):
    return float(next(row for row in log.splitlines() if row.startswith("sample ")).split()[1])*1e9

def execute(path, role, expected):
    p = subprocess.run([path,"whole"],check=True,text=True,capture_output=True)
    assert cells(p.stdout)==expected
    data={"total":read_sample(p.stdout)}
    if role in ("uncounted","marked"):
        binding,entry,cleanup=map(int,next(row for row in p.stdout.splitlines() if row.startswith("adapter ")).split()[1:])
        data.update(binding=binding,entry=entry,cleanup=cleanup)
    if role=="marked":
        freq,*ticks=map(int,next(row for row in p.stderr.splitlines() if row.startswith("ticks ")).split()[1:])
        assert len(ticks)==5 and 0 < ticks[0] < ticks[-1] and all(b>=a for a,b in zip(ticks,ticks[1:]))
        a,b,c,d=(float(y-x)*1e9/freq for x,y in zip(ticks,ticks[1:]))
        data.update(admission=a, allocation=b, seed_and_packet=c, numerical=d,
                    publication=max(0.0,entry-(a+b+c+d)))
    return data

def main():
    build= json.loads(planfile.read_text())["actors"]["whole"]["gramschmidt"]
    selected=fingerprint(build["A"])
    strict=fingerprint(build["C"])
    root,sites=make_probe(selected)
    if "--prepare" in sys.argv:
        return
    ports={"normal":selected,"c":strict,"uncounted":root/"linked","marked":root/"marked"}
    expected={r:cells(call(p,"check" if r=="c" else "whole","check") if r in ("uncounted","marked") else
                      call(p, *("check",) if r=="c" else ("whole","check"))) for r,p in ports.items()}
    assert expected["normal"]==expected["uncounted"]==expected["marked"]
    hashes={r:digest(p) for r,p in ports.items()}
    write(HERE/"actors.json",{"binaries":hashes,"sites":sites,
             "published_plan_sha256":digest(planfile),
             "object_sha256":digest(selected.parent/"entry.o"),
             "probe_object_sha256":digest(root/"entry.o"),
             "trial_purpose":"within-call diagnostic attribution"})
    rng=random.Random("current-gram-projection-phase-attribution")
    order=list(permutations(ports))*2
    rng.shuffle(order)
    records=[]
    with (HERE/"observations.jsonl").open("x") as log:
        for i, seq in enumerate(order):
            stats={}
            for r in seq:
                assert hashes[r]==digest(ports[r])
                stats[r]=execute(ports[r],r,expected[r])
            row={"block":i,"sequence":seq,"phases_ns":stats}
            records.append(row)
            print(json.dumps(row),file=log,flush=True)
    def point(rows):
        def med(role,key):
            return median(r["phases_ns"][role][key] for r in rows)
        c=med("c","total")
        return {
            "normal_over_C":med("normal","total")/c,
            "linked_probe_off_over_normal":med("uncounted","total")/med("normal","total"),
            "marked_over_normal":med("marked","total")/med("normal","total"),
            **{key+"_over_C":med("marked",key)/c for key in (
                "binding","admission","allocation","seed_and_packet","numerical","publication","cleanup")},
        }
    center=point(records)
    boot=[point([rng.choice(records) for _ in records]) for _ in range(6000)]
    report={key:{"ratio":value,
                 "interval95":[sorted(r[key] for r in boot)[i] for i in (149,5849)]}
            for key,value in center.items()}
    write(HERE/"attribution.json",report)
    print(json.dumps(report,indent=2))

if __name__=="__main__":
    main()
