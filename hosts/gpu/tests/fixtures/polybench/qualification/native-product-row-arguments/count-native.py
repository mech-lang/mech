"""Untimed reachability counters for selected non-PC-relative instructions in a linked AArch64 Object."""
import argparse
import re
import struct
from common import *
import runpy

sys.path.insert(0, str(TOOLS))
qualify = __import__("qualify-polybench-compact-call")

MACH=runpy.run_path(str(SCRATCH/"pivot-stencil-next/seidel-attribution/verify.py"))
def invoke(cwd,*args):
    p=subprocess.run(list(map(str,args)),cwd=cwd,capture_output=True)
    if p.returncode:
        sys.stderr.buffer.write(p.stderr);p.check_returncode()
    return p

def disassemble(obj):
    asm=subprocess.check_output(["xcrun","llvm-objdump","-d",obj],text=True)
    found={}
    for m in re.finditer(r"(?m)^\s*([0-9a-f]+):\s+([0-9a-f]{8})\s+(\S+)([^\n]*)", asm):
        found[int(m[1],16)]={"word":int(m[2],16),"op":m[3],"args":m[4].strip()}
    return found

def fileoffset(image,addr):
    pos=32
    for _ in range(struct.unpack_from("<I",image,16)[0]):
        kind,length=struct.unpack_from("<II",image,pos)
        if kind==0x19:
            start,_,offset,filesize=struct.unpack_from("<QQQQ",image,pos+24)
            if start<=addr<start+filesize: return offset+addr-start
        pos+=length
    raise ValueError("unmapped probe")

def jump(at,to):
    delta=to-at
    assert delta%4==0 and -(1<<27)<=delta<1<<27
    return 0x14000000 | (delta//4 & 0x3ffffff)

def generate(out, descriptors):
    source=[".text",".p2align 2"]
    for i,site in enumerate(descriptors):
        label=f"_polybench_count_{i}"
        source.extend([f".globl {label}",f".no_dead_strip {label}",f"{label}:",
            "sub sp, sp, #160","stp x16,x17,[sp]","adrp x16,_polybench_hits@PAGE",
            "add x16,x16,_polybench_hits@PAGEOFF",f"ldr x17,[x16,#{8*i}]","add x17,x17,#1",
            f"str x17,[x16,#{8*i}]",
            "ldp x16,x17,[sp]","add sp,sp,#160",f".long 0x{site['word']:08x}",
            f".globl {label}_return",f"{label}_return:","nop"])
    (out/"counts.S").write_text("\n".join(source)+"\n")
    (out/"report.c").write_text(
        '#include <inttypes.h>\n#include <stdio.h>\n'
        +f'uint64_t polybench_hits[{len(descriptors)}];\n'
        +'uint8_t polybench_stack_writes[2052];\n'
        +'__attribute__((destructor)) static void report(void) {\n'
        +f' for (unsigned i=0;i<{len(descriptors)};i++)\n'
        +'  fprintf(stderr,"site %u %" PRIu64 "\\n",i,polybench_hits[i]);\n'
        +' for(unsigned i=0;i<2052;i++) if(polybench_stack_writes[i]) fprintf(stderr,"stack %u\\n",8*i);\n}\n')
    invoke(out,"clang","-c","counts.S","-o","counts.o")
    invoke(out,"clang","-c","report.c","-o","report.o")

def run_counts(form, out, sites):
    out.mkdir(parents=True,exist_ok=False)
    obj=form/"entry.o"
    ops=disassemble(obj)
    desc=[]
    for pc, (subject, group) in sorted(sites.items()):
        op=ops[pc]
        # Only position-independent instructions are replayed in the counting stubs.
        assert op["op"] in {"ldr","ldur","fsub","fsub.2d","str","stur","fdiv","sub","cmp","mov.16b","fmov",
                             "fdiv.2d","fsqrt","fsqrt.2d","fcmge.2d","bsl.16b","fmul","fmul.2d","fmul.d","fmul.s","lsl","lsr","asr","msub","fadd","fadd.2d","add","movi.2d",
                             "mul","madd","ldp","stp","ldrsw","orr","mov","and.16b","cmeq.2d","ld1r.2d","uzp1.2d","uzp2.2d","zip1.2d","zip2.2d","dup.2d"}, (hex(pc),op)
        if op["op"] in ("ldr","ldur","str","stur","ldp","stp"):
            assert "[" in op["args"] and "pc" not in op["args"], (hex(pc), op, group)
        desc.append({"object_offset":pc,"group":group,"symbol":subject,**op})
    generate(out,desc)
    command = ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg="+str(obj),
               "-C","link-arg="+str(out/"counts.o"),"-C","link-arg="+str(out/"report.o"),form/"main.rs","-o","linked"]
    invoke(out, *qualify.compact_runtime_link(command, obj))
    addresses={n:int(a,16) for a,n in re.findall(r"(?m)^([a-f0-9]+) [a-zA-Z] (\S+)$",subprocess.check_output(["nm","-n",out/"linked"],text=True))}
    subjects={d['symbol'] for d in desc}
    object_starts={sub:MACH['symbol'](out,str(obj),sub) for sub in subjects}
    text=(out/"linked").read_bytes()
    modified=bytearray(text)
    touched=[]
    for i,d in enumerate(desc):
        subject=d["symbol"]
        at=addresses["_"+subject]+d["object_offset"]-object_starts[subject]
        dest=addresses[f"_polybench_count_{i}"]
        return_at=addresses[f"_polybench_count_{i}_return"]
        old=fileoffset(modified,at);back=fileoffset(modified,return_at)
        assert struct.unpack_from("<I",modified,old)[0]==d["word"]
        assert struct.unpack_from("<I",modified,back)[0]==0xd503201f
        struct.pack_into("<I",modified,old,jump(at,dest))
        struct.pack_into("<I",modified,back,jump(return_at,at+4))
        touched.extend([old,back])
    counted=out/"counted"
    counted.write_bytes(modified);counted.chmod(0o755)
    invoke(out,"codesign","--force","--sign","-",counted)
    control=invoke(out,out/"linked"); actual=invoke(out,counted)
    assert control.stdout==actual.stdout==(form/"call.stdout").read_bytes()
    def totals(stderr):
        pairs=re.findall(rb"site (\d+) (\d+)",stderr)
        assert len(pairs)==len(desc)
        return {int(i):int(count) for i,count in pairs}
    assert not any(totals(control.stderr).values())
    hits=totals(actual.stderr)
    assert all(count%2==0 for count in hits.values())
    for i,d in enumerate(desc):
        d["hits_two_calls"]=hits[i]
        d["hits_per_call"]=hits[i]//2
    for f,data in (("counted.stdout",actual.stdout),("counted.stderr",actual.stderr)):
        (out/f).write_bytes(data)
    before=bytearray(modified)
    for where in touched:before[where:where+4]=text[where:where+4]
    assert before==text
    result={"object_sha256":sha(obj),"unmodified_worker_sha256":sha(form/"worker"),
            "instrumented_worker_sha256":sha(counted),"full_output_sha256":hashlib.sha256(actual.stdout).hexdigest(),
            "both_calls_match_uninstrumented_stdout":True,"untouched_text_outside_sites":True,
            "consecutive_identical_calls":2,"timings":0,"sites":desc,
            "matrix_scratch_store_offsets": [int(n) for n in re.findall(rb"stack (\d+)",actual.stderr)]}
    write(out/"counts.json",result)
    return result
