"""Exercise fixed and unusual geometry, bounded replay, and ordered outcomes."""
import argparse
import os
import shutil
import struct

from common import *

ENV = {k: v for k, v in os.environ.items() if not k.startswith(("MECH_", "LD_", "DYLD_"))}
ORIGINAL = (FIXTURE/"cholesky.mec").read_text()
RECTANGLE = ORIGINAL.replace("Cholesky", "FactorRectangle").replace(":40,40", ":11,14")
CAPTURE = (RECTANGLE.replace("FactorRectangle", "FactorWithCapture")
           .replace(">, size<u64>)", ">, other<[f64]:11,14>, size<u64>)", 1)
           .replace("#FactorWithCapture(initial, size)", "#FactorWithCapture(initial, other, size)")
           .replace("* a[j,k]", "* other[j,k]")
           .replace("A<[f64]:11,14>, n<u64>", "A<[f64]:11,14>, B<[f64]:11,14>, n<u64>"))
REVERSED = RECTANGLE.replace("a[i,k] * a[j,k]", "a[j,k] * a[i,k]")
OVERLAP = RECTANGLE.replace(
    "next[i,j] = (a[i,j] - total) / a[j,j]",
    "next[i,j] = (a[i,j] - total) / a[j,j]\n        next[i,1u64] = next[i,1u64] + 0.03125",
)
ALTERED_DIAGONAL = RECTANGLE.replace("a[i,i] - total", "a[i,i] + total")
ODD_PITCH = RECTANGLE.replace(":11,14", ":11,13")
TALL = RECTANGLE.replace(":11,14", ":15,12")
LATER_PREFIX = (RECTANGLE
    .replace(":Cell(initial, 1u64, 1u64)",":Cell(initial, 1u64, 5u64)")
    .replace(":Cell(next, i + 1u64, 1u64)",":Cell(next, i + 1u64, 5u64)"))
SOURCES = {
    "mini": (ORIGINAL,40,40,False),
    "rectangle": (RECTANGLE,11,14,False),
    "tall": (TALL,15,12,False),
    "later-prefix": (LATER_PREFIX,11,14,False),
    "altered-diagonal": (ALTERED_DIAGONAL,11,14,False),
    "reversed": (REVERSED,11,14,False),
    "odd-pitch": (ODD_PITCH,11,13,False),
    "overlap": (OVERLAP,11,14,False),
    "captured": (CAPTURE,11,14,True),
}
WORKSPACES = {
    "system": [],
    "bounded": ["65536","32"],
    "record-denial": ["65536","0"],
    "byte-denial": ["128","8"],
}
def bits(value):
    return struct.unpack(">Q", struct.pack(">d", value))[0]

def regular(r,c):
    return [r+2.0 if i==j else (1.0/(1+i+j) if j<r else (j+r)/16.)
            for i in range(r) for j in range(c)]

def variants(m,n,can_own):
    values=regular(m,n)
    full_size=min(m,n)
    if can_own:
        yield "existing-owner",m,n,full_size,values
    yield "complete",m,n,full_size,values
    yield "first-cell",m,n,1,values
    yield "empty-prefix",m,n,0,values
    yield "partial",m,n,max(2,m//2),values
    yield "size-outside",m,n,full_size+1,values
    changed=values[:]
    bad_row=min(3,m-1)
    changed[bad_row*n+bad_row]=-1.0
    yield "nonfinite-late",m,n,full_size,changed
    changed=values[:]
    changed[0]=-0.0
    yield "negative-zero",m,n,max(2,m//2),changed
    changed=values[:]
    changed[0]=float("inf")
    yield "infinite",m,n,full_size,changed
    wrong_rows, wrong_columns = (n,m) if m != n else (m//2,n*2)
    yield "rectangle-refusal",wrong_rows,wrong_columns,0,values
    if m >= 7 and n >= 7:
        overflow = [float(i == j) for i in range(m) for j in range(n)]
        overflow[5*n] = 1e150
        overflow[5*n + 5] = 1e301
        overflow[6*n] = 1e200
        overflow[6*n + 2] = 0.25
        overflow[6*n + 3] = 0.375
        yield "second-pair-overflow",m,n,7,overflow
    if m >= 6 and n >= 6:
        overflow = [float(i == j) for i in range(m) for j in range(n)]
        overflow[5*n] = 1e200
        overflow[5*n + 2] = 0.25
        yield "diagonal-overflow",m,n,6,overflow
        overflow[4*n] = 1e150
        overflow[4*n + 4] = 1e301
        yield "last-offdiagonal-overflow",m,n,6,overflow
    if m >= 11 and n >= 11:
        overflow = [float(i == j) for i in range(m) for j in range(n)]
        overflow[9*n + 8] = 1e150
        overflow[9*n + 9] = 1e301
        overflow[10*n + 6] = 0.125
        overflow[10*n + 7] = 0.25
        overflow[10*n + 8] = 1e200
        yield "late-fourth-cell-overflow",m,n,11,overflow
    yield "recovery",m,n,3,values

def packet(label,r,c,m,values,ports):
    words=[label]
    for name,_,scalar in ports:
        if scalar:
            words.append(f"{m:x}")
            continue
        donor="owned" if name=="A" and label=="existing-owner" else "new"
        payload=values if name=="A" else regular(r,c)
        words.extend([str(r),str(c),donor,*[f"{bits(x):x}" for x in payload]])
    return " ".join(words)

def parse(text):
    result={}
    for line in text.splitlines():
        kind,label,*data=line.split()
        item=result.setdefault(label,{"out":[]})
        if kind=="out":
            item["out"].append(data)
        else:
            assert kind in ("status","storage")
            item[kind]=[int(v) for v in data]
    return result

def main(a):
    output={}
    for recipe,(source,r,c,captured) in SOURCES.items():
        folder=a.out/recipe
        folder.mkdir(parents=True)
        src=folder/"factor.mec"
        src.write_text(source)
        input_file=folder/"inputs.json"
        inputs={"A":{"shape":[r,c],"values":regular(r,c)},"n":{"u64":min(r,c)}}
        if captured:
            inputs["B"]={"shape":[r,c],"values":regular(r,c)}
        write(input_file,inputs)
        output[recipe]={}
        for form in ("original","decoded"):
            unit=folder/form
            unit.mkdir()
            obj=unit/"entry.o"
            variant="emit-compact" if form=="original" else "emit-compact-decoded"
            with (unit/"emit.log").open("wb") as log:
                subprocess.run([a.driver,src,input_file,"0",f"{variant}={obj}"],cwd=REPO,
                               env=ENV,stdout=log,stderr=log,check=True)
            rec=read(obj.with_suffix(".metadata.json"))
            ports=[(bytes.fromhex(p["name"].rsplit("-",1)[1]).decode(),
                    p["input_offset"],p["type"]["words"]==1) for p in rec["inputs"]]
            assert set(n for n,_,_ in ports)==set(inputs)
            spec=", ".join(f"({at}, {str(scalar).lower()})" for _,at,scalar in ports)
            (unit/"layout.rs").write_text(
                f"const INPUT_WORDS: usize = {rec['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {rec['output_words']};\n"
                f"const INPUTS: [(usize, bool); {len(ports)}] = [{spec}];\n")
            shutil.copyfile(HERE/"inputs-host.rs",unit/"main.rs")
            shutil.copytree(RUNTIME,unit/"compact_runtime")
            with (unit/"link.log").open("wb") as log:
                subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                                "-C","link-arg=entry.o","main.rs","-o","worker"],
                               cwd=unit,env=ENV,stdout=log,stderr=log,check=True)
            inherited=[phase["inherited_row_fold_spans"] for phase in rec["numeric_phases"]
                       if "inherited_row_fold_spans" in phase]
            if a.previous and recipe!="captured":
                assert recipe=="overlap" or inherited==[{"0":[r*c,r,c]}], (recipe,form,rec["numeric_phases"])
            prefix=[phase["paired_row_updates"] for phase in rec["numeric_phases"]
                    if "paired_row_updates" in phase]
            if a.previous and recipe in ("mini","rectangle","tall","later-prefix","reversed","odd-pitch","altered-diagonal"):
                assert len(prefix)==1,(recipe,form,rec["numeric_phases"])
            if recipe in ("captured","overlap"):
                assert not prefix,(recipe,form,prefix)
            receipts={}
            for mode,limits in WORKSPACES.items():
                cases=list(variants(r,c,not limits))
                text="\n".join(packet(*variant,ports) for variant in cases)+"\n"
                (unit/f"{mode}.stdin").write_text(text)
                result=subprocess.run([unit/"worker",*limits],input=text,env=ENV,text=True,
                                      capture_output=True)
                observed=unit/f"{mode}.stdout"
                observed.write_text(result.stdout)
                (unit/f"{mode}.stderr").write_text(result.stderr)
                result.check_returncode()
                actual=parse(result.stdout)
                assert set(actual)=={case[0] for case in cases}
                if not limits:
                    for good in ("complete","first-cell","empty-prefix","partial","recovery"):
                        assert actual[good]["status"]==[0,0], (recipe,form,good,actual[good]["status"])
                    assert actual["size-outside"]["status"][0]!=0
                if a.previous:
                    prior=parse((a.previous/recipe/form/observed.name).read_text())
                    for label,value in actual.items():
                        before=prior[label]
                        assert (before["status"],before["out"])==(value["status"],value["out"]), (
                            recipe,form,mode,label,before["status"],value["status"])
                        if limits and label!="rectangle-refusal":
                            assert before["storage"]==value["storage"], (recipe,form,mode,label)
                receipts[mode]={"calls":len(actual),"matches":len(actual) if a.previous else 0,
                                "output_sha256":sha(observed)}
            output[recipe][form]={"inherited":inherited,"shared_prefix":prefix,"object_sha256":sha(obj),"runs":receipts}
            print(recipe,form,inherited,receipts["system"],flush=True)
    write(a.out/"qualification.json",output)

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("driver",type=Path)
    p.add_argument("out",type=Path)
    p.add_argument("--previous",type=Path)
    args = p.parse_args()
    args.driver = args.driver.resolve()
    args.out = args.out.resolve()
    if args.previous:
        args.previous = args.previous.resolve()
    main(args)
