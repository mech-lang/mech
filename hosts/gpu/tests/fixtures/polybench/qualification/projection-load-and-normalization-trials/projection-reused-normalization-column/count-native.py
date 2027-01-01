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

def stack_store_probe(site):
    if site["group"] != "matrix store":
        return []
    match = re.fullmatch(r"([dq])\d+, \[x(\d+)(?:, x(\d+)(?:, lsl #(\d+))?)?\]", site["args"])
    assert match, site
    width, base, index, shift = match.groups()
    def original(number, temporary):
        offsets = {"15": 16, "16": 0, "17": 8}
        if number in offsets:
            return [f"ldr {temporary}, [sp, #{offsets[number]}]"], temporary
        return [], "x"+number
    instructions = ["str x15, [sp, #16]"]
    setup, base = original(base, "x16")
    instructions.extend(setup)
    if index is not None:
        setup, index = original(index, "x17")
        instructions.extend(setup)
        instructions.append(f"add x16, {base}, {index}, lsl #{shift or 0}")
    elif base != "x16":
        instructions.append(f"mov x16, {base}")
    instructions.extend([
        "add x17, sp, #160", "sub x16, x16, x17",
        "lsr x17, x16, #13", "cbnz x17, 1f",
        "lsr x16, x16, #3",
        "adrp x17, _polybench_stack_writes@PAGE",
        "add x17, x17, _polybench_stack_writes@PAGEOFF",
        "mov w15, #1", "strb w15, [x17, x16]",
    ])
    if width == "q":
        instructions.extend(["add x16, x16, #1", "strb w15, [x17, x16]"])
    instructions.extend(["1:", "ldr x15, [sp, #16]"])
    return instructions


def alignment_probe(site, index):
    if not site["group"].startswith("bank vector"):
        return []
    assert site["op"] in ("ldr", "ldur", "str", "stur"), site
    match = re.fullmatch(r"q\d+, \[x(\d+)(?:, (?:x(\d+)(?:, lsl #(\d+))?|#(-?(?:0x[0-9a-f]+|\d+))))?\]", site["args"])
    assert match, site
    base, subscript, shift, immediate = match.groups()
    slots = {"16": 0, "17": 8}
    if base in slots:
        insns = [f"ldr x16, [sp, #{slots[base]}]"]
    else:
        insns = [f"mov x16, x{base}"]
    if subscript is not None:
        if subscript in slots:
            insns.append(f"ldr x17, [sp, #{slots[subscript]}]")
            subscript = "17"
        insns.append(f"add x16, x16, x{subscript}, lsl #{shift or 0}")
    if immediate:
        insns.append(f"add x16, x16, #{int(immediate, 0) % 16}")
    insns.extend([
        "and x16, x16, #0xf", "cbz x16, 1f",
        "adrp x16, _polybench_unaligned@PAGE",
        "add x16, x16, _polybench_unaligned@PAGEOFF",
        f"ldr x17, [x16, #{8*index}]",
        "add x17, x17, #1",
        f"str x17, [x16, #{8*index}]",
        "1:",
    ])
    return insns


def generate(out, descriptors):
    source=[".text",".p2align 2"]
    for i,site in enumerate(descriptors):
        label=f"_polybench_count_{i}"
        source.extend([f".globl {label}",f".no_dead_strip {label}",f"{label}:",
            "sub sp, sp, #160","stp x16,x17,[sp]","adrp x16,_polybench_hits@PAGE",
            "add x16,x16,_polybench_hits@PAGEOFF",f"ldr x17,[x16,#{8*i}]","add x17,x17,#1",
            f"str x17,[x16,#{8*i}]", *stack_store_probe(site), *alignment_probe(site, i),
            "ldp x16,x17,[sp]","add sp,sp,#160",f".long 0x{site['word']:08x}",
            f".globl {label}_return",f"{label}_return:","nop"])
    (out/"counts.S").write_text("\n".join(source)+"\n")
    (out/"report.c").write_text(
        '#include <inttypes.h>\n#include <stdio.h>\n'
        +f'uint64_t polybench_hits[{len(descriptors)}], polybench_unaligned[{len(descriptors)}];\n'
        +'uint8_t polybench_stack_writes[1025];\n'
        +'__attribute__((destructor)) static void report(void) {\n'
        +f' for (unsigned i=0;i<{len(descriptors)};i++)\n'
        +'  fprintf(stderr,"site %u %" PRIu64 "\\n",i,polybench_hits[i]);\n'
        +f' for (unsigned i=0;i<{len(descriptors)};i++)\n'
        +'  fprintf(stderr,"unaligned %u %" PRIu64 "\\n",i,polybench_unaligned[i]);\n'
        +' for(unsigned i=0;i<1025;i++) if(polybench_stack_writes[i]) fprintf(stderr,"stack %u\\n",8*i);\n}\n')
    invoke(out,"clang","-c","counts.S","-o","counts.o")
    invoke(out,"clang","-c","report.c","-o","report.o")

def run_counts(form, out, subject, sites):
    out.mkdir(parents=True,exist_ok=False)
    obj=form/"entry.o"
    ops=disassemble(obj)
    desc=[]
    for pc, group in sorted(sites.items()):
        op=ops[pc]
        # Only position-independent instructions are replayed in the counting stubs.
        assert op["op"] in {"ldr","ldur","fsub","fsub.2d","str","stur","fdiv","sub","cmp","mov.16b",
                             "fdiv.2d","fsqrt","fsqrt.2d","fcmge.2d","bsl.16b","fmul","fmul.2d","fmul.d","fmul.s","lsl","lsr","asr","msub","fadd","fadd.2d","add","movi.2d",
                             "mul","madd","ldp","stp","orr","mov","and.16b","cmeq.2d","ld1r.2d","uzp1.2d","uzp2.2d","zip1.2d","zip2.2d","dup.2d","orr.16b","umaxp.4s","fcmp"}, (hex(pc),op)
        if op["op"] in ("ldr","ldur","str","stur","ldp","stp"):
            assert "[" in op["args"] and "pc" not in op["args"], (hex(pc), op, group)
        desc.append({"object_offset":pc,"group":group,**op})
    generate(out,desc)
    command = ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg="+str(obj),
               "-C","link-arg="+str(out/"counts.o"),"-C","link-arg="+str(out/"report.o"),form/"main.rs","-o","linked"]
    invoke(out, *qualify.compact_runtime_link(command, obj))
    addresses={n:int(a,16) for a,n in re.findall(r"(?m)^([a-f0-9]+) [a-zA-Z] (\S+)$",subprocess.check_output(["nm","-n",out/"linked"],text=True))}
    label="_"+subject
    profile_start=addresses[label]
    object_start=MACH["symbol"](out,str(obj),subject)
    text=(out/"linked").read_bytes()
    modified=bytearray(text)
    touched=[]
    for i,d in enumerate(desc):
        at=profile_start+d["object_offset"]-object_start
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
    unaligned={int(i):int(n) for i,n in re.findall(rb"unaligned (\d+) (\d+)",actual.stderr)}
    assert len(unaligned)==len(desc)
    assert all(count%2==0 for count in hits.values())
    for i,d in enumerate(desc):
        d["hits_two_calls"]=hits[i]
        d["hits_per_call"]=hits[i]//2
        assert unaligned[i]%2==0 and unaligned[i]<=hits[i]
        d["unaligned_per_call"]=unaligned[i]//2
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
