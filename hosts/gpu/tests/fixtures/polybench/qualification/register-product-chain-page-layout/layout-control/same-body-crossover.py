"""Change one linked call target between exact copies of the selected body."""
import hashlib
import json
import os
from pathlib import Path
from random import Random
import re
import runpy
import shutil
from statistics import median
import struct
import subprocess
import sys

here=Path(__file__).resolve().parent
out=here/"identical-bodies"
out.mkdir(exist_ok=True)
tool=runpy.run_path(here/"crossover.py")
env={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
original, alternate=(tool["bodies"]()[role] for role in "AB")
same=here/"same-address"
meta=json.loads((here/"qualified/entry/2mm/original/entry.metadata.json").read_text())
root=meta["automatic_matrix_storage"]["ordinary_entry"]
ordinary="_"+root["symbol"]
old="_mech_compact_f64_products"
new=old+"_register_rows"

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def macho(raw):
    assert raw[:4]==bytes.fromhex("cffaedfe")
    off=32
    sections=[]
    symbols=None
    for _ in range(struct.unpack_from("<I",raw,16)[0]):
        cmd,width=struct.unpack_from("<II",raw,off)
        if cmd==0x19:
            for i in range(struct.unpack_from("<I",raw,off+64)[0]):
                at=off+72+80*i
                names=struct.unpack_from("<16s16s",raw,at)
                addr,size,offset,align,reloc,nreloc=struct.unpack_from("<QQIIII",raw,at+32)
                sections.append((tuple(s.rstrip(b"\0") for s in names),addr,reloc,nreloc))
        if cmd==2:
            symtab,nsym,strtab,nstr=struct.unpack_from("<IIII",raw,off+8)
            symbols=[]
            for i in range(nsym):
                index,_,_,_,value=struct.unpack_from("<IBBHQ",raw,symtab+16*i)
                end=raw.index(0,strtab+index,strtab+nstr)
                symbols.append((raw[strtab+index:end].decode(),value))
        off+=width
    text,=[(addr,reloc,nreloc) for names,addr,reloc,nreloc in sections if names==(b"__text",b"__TEXT")]
    assert symbols
    return symbols,text,symtab

def retain_both_locations(raw):
    symbols,_,symtab=macho(raw)
    changed=bytearray(raw)
    for index,(name,_) in enumerate(symbols):
        if name in {old,new}:
            description=symtab+16*index+6
            flags,=struct.unpack_from("<H",raw,description)
            # Darwin's N_NO_DEAD_STRIP bit retains the uncalled copy.
            struct.pack_into("<H",changed,description,flags | 0x0020)
    return bytes(changed)

def substitute_call(raw):
    syms,(text,reloc,nreloc),_=macho(raw)
    by_name={name:(i,value) for i,(name,value) in enumerate(syms)}
    entry=by_name[ordinary][1]
    old_id=by_name[old][0]
    alternate_id=by_name[new][0]
    changed=bytearray(raw)
    sites=[]
    for i in range(nreloc):
        address,flags=struct.unpack_from("<iI",raw,reloc+8*i)
        address+=text
        # A Mach-O external AArch64 branch relocation uses opcode 2.
        if (flags>>28)!=2 or not flags & (1<<27) or flags & 0xffffff != alternate_id:
            continue
        if entry<=address<entry+root["code_bytes"]:
            struct.pack_into("<I",changed,reloc+8*i+4,(flags & 0xff000000) | old_id)
            sites.append(address-entry)
    call,=sites
    return bytes(changed),call

def addresses(path):
    lines=subprocess.check_output(["nm","-n",path],text=True)
    return {name:int(at,16) for at,name in re.findall(r"(?m)^([0-9a-f]+) [tT] (\S+)$",lines)}

def target(text,start,at):
    ins,=struct.unpack_from("<I",text,at-start)
    assert (ins>>26)==0b100101
    delta=ins & 0x3ffffff
    if delta & 0x2000000:
        delta-=0x4000000
    return at+4*delta

def prepare(lane):
    proxy_dir=here/"same-address"/lane/"B"
    source=(here/"qualified/entry/2mm/original/entry.o").read_bytes()
    assert source.count(alternate)==1
    both=retain_both_locations(source.replace(alternate,original+alternate[len(original):],1))
    redirected,offset=substitute_call(both)
    linked=out/lane
    linked.mkdir()
    for f in ("main.rs","packets.rs","automatic.rs"):
        if (proxy_dir/f).is_file():
            shutil.copyfile(proxy_dir/f,linked/f)
    shutil.copytree(proxy_dir/"compact_runtime",linked/"compact_runtime")
    selected_actors=json.loads((same/lane/"actors.json").read_text())["production"]
    if lane=="whole":
        # Get the exact normal complete-call link used in the measured actor.
        link=json.loads((Path(selected_actors["B"]["argv"][0]).parent/"qualification.json").read_text())["link"]
    else:
        qualification=here/"qualified/entry/qualification.json"
        link=json.loads(qualification.read_text())["cases"]["2mm"]["original"]["link"]
    assert link[-2:]==["-o","worker"]
    artifacts={}
    original_text=None
    for role,body,dest in (("alternate_location",both,new),("original_location",redirected,old)):
        (linked/"entry.o").write_bytes(body)
        subprocess.run(link,cwd=linked,env=env,capture_output=True,check=True)
        actor=linked/role
        (linked/"worker").rename(actor)
        subprocess.run(["codesign","--verify",actor],check=True,capture_output=True)
        start,text=tool["text_section"](actor.read_bytes())
        addr=addresses(actor)
        for name in (old,new):
            at=addr[name]-start
            assert text[at:at+len(original)]==original
        call=addr[ordinary]+offset
        actual=target(text,start,call)
        assert actual==addr[dest]
        if original_text is None:
            original_text=(start,text,call)
        else:
            old_start,old_text,old_call=original_text
            assert start==old_start and call==old_call
            p=call-start
            assert text[:p]==old_text[:p] and text[p+4:]==old_text[p+4:]
        artifacts[role]={"path":str(actor),"sha256":sha(actor),"object_sha256":hashlib.sha256(body).hexdigest(),
                         "branch":hex(call),"target":hex(actual),"body_sha256":hashlib.sha256(original).hexdigest()}
    return linked,selected_actors,artifacts

def experiment(lane,linked,actors,artifacts):
    args={"production":actors["A"]["argv"], "C":actors["C"]["argv"]}
    assert observations_fixed(actors)
    for role, record in artifacts.items():
        args[role]=[record["path"],*actors["B"]["argv"][1:]]
    rng=Random("4cb selected identical products "+lane)
    roles=list(args)
    orders=[]
    for epoch in range(6):
        block=[roles[i:]+roles[:i] for i in range(len(roles))]
        if epoch%2:
            block=[row[::-1] for row in block]
        rng.shuffle(block)
        orders.extend(block)
    write(linked/"actors.json",{"production":actors["A"],"strict_C":actors["C"],"linked":artifacts,"schedule":orders})
    refs={}
    samples=[]
    with (linked/"observations.jsonl").open("w") as receipt:
        for block,order in enumerate(orders):
            times={}
            for role in order:
                elapsed,data=tool["sample"](args[role],role=="C" and lane=="entry")
                group="strict_C" if role=="C" else "Mech"
                assert data==refs.setdefault(group,data)
                times[role]=elapsed
            samples.append(times)
            print(json.dumps({"block":block,"order":order,"seconds":times}),file=receipt,flush=True)
    def compare(a,b):
        def value(rows):
            return median(r[a] for r in rows)/median(r[b] for r in rows)
        draws=sorted(
            100*(value([samples[k+rng.randrange(4)] for k in range(0,24,4) for _ in range(4)])-1)
            for _ in range(20000)
        )
        strict=median(r["C"] for r in samples)
        return {"previous_ratio":median(r[a] for r in samples)/strict,
                "current_ratio":median(r[b] for r in samples)/strict,
                "speedup_percent":100*(value(samples)-1),
                "interval95_percent":[draws[499],draws[19499]]}
    results={a+"-"+b:compare(a,b) for a,b in (
        ("production","original_location"),("production","alternate_location"),
        ("original_location","alternate_location"))}
    write(linked/"results.json",results)
    print(lane,json.dumps(results),flush=True)

def write(path,data):
    path.write_text(json.dumps(data,indent=2)+"\n")

def observations_fixed(actors):
    return all(sha(Path(r["argv"][0]))==r["sha256"] for r in actors.values())

assert len(sys.argv)==2 and sys.argv[1] in {"--prepare","--measure"}
for boundary in ("whole","entry"):
    spec=out/boundary/"prepared.json"
    if sys.argv[1]=="--prepare":
        linked,actors,artifacts=prepare(boundary)
        write(spec,{"actors":actors,"artifacts":artifacts})
        print(boundary,artifacts,flush=True)
    else:
        ready=json.loads(spec.read_text())
        for artifact in ready["artifacts"].values():
            assert sha(Path(artifact["path"]))==artifact["sha256"]
        experiment(boundary, spec.parent,ready["actors"],ready["artifacts"])
