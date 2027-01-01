"""Verify opposing streams, scalar tails, nonfinite replay, and stable input loans."""
import argparse
import os
import shutil
import struct

from common import *

ORIGINAL=(FIXTURE/"durbin.mec").read_text()
RECTANGLE=ORIGINAL.replace("Durbin","ReflectSmall").replace(":40,1",":7,1").replace("=40u64","=7u64")
SOURCES={
    "mini":(ORIGINAL,40,True),
    "small":(RECTANGLE,7,True),
    "reverse-right":(RECTANGLE.replace("r[k - i] * y[i]","y[i] * r[k - i]"),7,True),
    "forward":(RECTANGLE.replace("r[k - i] * y[i]","r[i] * y[i]"),7,False),
}
ENV={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","LD_","DYLD_"))}
RUNS={"system":[],"bounded":["65536","48"],"record-denial":["65536","0"],
      "byte-denial":["48","12"],"deep-denial":["640","3"]}

def bits(x):
    return struct.unpack(">Q",struct.pack(">d",x))[0]

def payload(n):
    return [0.16 / (i+1) for i in range(n)], [0.01*(i%5 - 2) for i in range(n)]

def inputs(n):
    r,y=payload(n)
    return {"r":{"shape":[n,1],"values":r},"y":{"shape":[n,1],"values":y},"n":{"u64":n}}

def samples(n, owned):
    r,y=payload(n)
    names=[("complete",n),("zero",0),("one",1),("scalar-tail",2),("first-pair",3),
           ("pair-and-tail",4),("partial-even",6),("out-of-range",n+1),("retry",5)]
    if owned:
        names.append(("existing-owner",n))
    for label,count in names:
        yield label,count,r,y,(n,1)
    alt=r[:]
    alt[3]+=0.12
    yield "changed",n,alt,y,(n,1)
    alt=r[:]
    alt[3]=float("inf")
    yield "infinite",n,alt,y,(n,1)
    alt=r[:]
    alt[2]=struct.unpack(">d",bytes.fromhex("fff8000000012345"))[0]
    yield "nan-payload",n,alt,y,(n,1)
    yield "negative-zero",n,[-0.0]*n,y,(n,1)
    yield "same-span",n,r,r,(n,1)
    yield "transposed-shape",0,r,y,(1,n)

def case_text(label,n,r,y,shape,ports):
    fields=[label]
    prior=None
    for port,(name,_,scalar) in enumerate(ports):
        if scalar:
            fields.append(f"{n:x}")
            continue
        if label=="same-span" and prior is not None:
            fields.extend([str(shape[0]),str(shape[1]),str(prior)])
            continue
        prior=port
        backing="owned" if label=="existing-owner" and name=="y" else "new"
        fields.extend([str(shape[0]),str(shape[1]),backing])
        fields.extend(f"{bits(x):x}" for x in (r if name=="r" else y))
    return " ".join(fields)

def parse(text):
    rows={}
    for line in text.splitlines():
        scope,label,*fields=line.split()
        item=rows.setdefault(label,{"out":[]})
        if scope=="out":
            item[scope].append(fields)
        else:
            assert scope in ("status","storage")
            item[scope]=[int(x) for x in fields]
    return rows

def main(args):
    records={}
    for name,(source,n,eligible) in SOURCES.items():
        into=args.out/name
        into.mkdir(parents=True)
        src=into/"source.mec"
        src.write_text(source)
        data=into/"inputs.json"
        write(data,inputs(n))
        records[name]={}
        for form in ("original","decoded"):
            out=into/form
            out.mkdir()
            obj=out/"entry.o"
            mode="emit-compact" if form=="original" else "emit-compact-decoded"
            with (out/"emit.log").open("wb") as log:
                subprocess.run([args.driver,src,data,"0",f"{mode}={obj}"],cwd=REPO,
                               env=ENV,stdout=log,stderr=log,check=True)
            meta=read(obj.with_suffix(".metadata.json"))
            actual_folds=[p["opposing_vector_folds"] for p in meta["numeric_phases"]
                          if "opposing_vector_folds" in p]
            if args.previous:
                assert bool(actual_folds)==eligible,(name,form,meta["numeric_phases"])
            ports=[(bytes.fromhex(p["name"].rsplit("-",1)[1]).decode(),p["input_offset"],
                    p["type"]["words"]==1) for p in meta["inputs"]]
            assert {name for name,_,_ in ports}=={"r","y","n"}
            layout=", ".join(f"({at}, {str(scalar).lower()})" for _,at,scalar in ports)
            (out/"layout.rs").write_text(
                f"const INPUT_WORDS: usize = {meta['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {meta['output_words']};\n"
                f"const INPUTS: [(usize, bool); {len(ports)}] = [{layout}];\n")
            shutil.copyfile(HERE/"inputs-host.rs",out/"main.rs")
            shutil.copytree(RUNTIME,out/"compact_runtime")
            with (out/"link.log").open("wb") as log:
                subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                                "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=out,env=ENV,
                               stdout=log,stderr=log,check=True)
            runs={}
            for kind,limits in RUNS.items():
                variants=list(samples(n,not limits))
                packet_text="\n".join(case_text(*case,ports) for case in variants)+"\n"
                (out/f"{kind}.stdin").write_text(packet_text)
                run=subprocess.run([out/"worker",*limits],input=packet_text,env=ENV,text=True,
                                   capture_output=True)
                logfile=out/f"{kind}.stdout"
                logfile.write_text(run.stdout)
                (out/f"{kind}.stderr").write_text(run.stderr)
                run.check_returncode()
                new=parse(run.stdout)
                assert set(new)=={row[0] for row in variants}
                if not limits:
                    for label in ("complete","scalar-tail","first-pair","pair-and-tail","retry","changed"):
                        assert new[label]["status"]==[0,0],(name,form,kind,label,new[label]["status"])
                    assert new["out-of-range"]["status"][0]!=0
                if args.previous:
                    prior=parse((args.previous/name/form/logfile.name).read_text())
                    assert new==prior,(name,form,kind,[k for k in new if new[k]!=prior[k]])
                runs[kind]={"calls":len(new),"stdout_sha256":sha(logfile)}
            records[name][form]={"folds":actual_folds,"object_sha256":sha(obj),"runs":runs}
            print(name,form,actual_folds,len(runs),flush=True)
    write(args.out/"qualification.json",records)

if __name__=="__main__":
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("driver",type=Path)
    p.add_argument("out",type=Path)
    p.add_argument("--previous",type=Path)
    main(p.parse_args())
