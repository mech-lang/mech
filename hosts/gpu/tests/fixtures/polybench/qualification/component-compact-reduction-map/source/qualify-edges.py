"""Exercise exact selection, operand order, empty axes, and allocation replay."""
import argparse
import os
from pathlib import Path
import shutil
import struct
import subprocess

from common import HERE, REPO, read, sha, write

SOURCE = """+> stats
+> math
x := A<[f64]>
deviations := math/sqrt(stats/sum/{axis}(x * x) / factor<f64>)
choose(v<f64>, bound<f64>, replacement<f64>) => <f64> := ({pred}? | true => {yes} | false => {no})
guarded := [choose(v, threshold<f64>, fill<f64>) | v <- deviations]
scaled := {scale}
{output}
"""
CASES = {
    "columns": ("row", "v <= bound", "replacement", "v", "math/sqrt(factor) * guarded", "scaled", True),
    "rows": ("column", "v > bound", "v", "replacement", "guarded / factor", "scaled", True),
    "unordered": ("row", "bound != v", "replacement", "v", "math/sqrt(factor) - guarded", "scaled", True),
    "observable": ("row", "v <= bound", "replacement", "v", "math/sqrt(factor) * guarded", "(guarded, scaled)", False),
    "arithmetic-arm": ("row", "v <= bound", "replacement + v", "v", "math/sqrt(factor) * guarded", "scaled", False),
}
RUNS = {
    "system": [],
    "bounded": ["8192", "16"],
    "record-denied": ["8192", "2"],
    "byte-denied": ["160", "8"],
    "empty-heap": ["0", "0"],
}
ENV = {key:value for key,value in os.environ.items() if not key.startswith(("MECH_", "DYLD_", "LD_"))}

def bits(value):
    return int.from_bytes(struct.pack(">d",value),"big")

def cases(ports):
    array_index=next(i for i,(name,_,_) in enumerate(ports) if name=="A")
    for label, rows, cols in [
        ("odd-rectangle",3,5),("tall",5,3),("one-column",5,1),("one-row",1,7),
        ("empty-rows",0,5),("empty-columns",5,0),("one-cell",1,1),
        ("nan-payloads",3,5),("unordered-scalar",3,5),("signed-zero",2,3),
        ("exact-threshold",1,3),("owned",3,5),("bad-packet-"+str(array_index),3,5),
        ("retry",1,1),
    ]:
        n=bits(4.0)
        cutoff=bits(0.4)
        fill=bits(-0.25)
        cells=[bits(float((i%7)-3)) for i in range(rows*cols)]
        if label=="nan-payloads":
            n=0xfff8000000002100
            fill=0x7ff8000000012345
            cells=[(0x7ff800000000b610,0x7ff0000000000000,bits(-0.0))[i%3] for i in range(rows*cols)]
        elif label=="unordered-scalar":
            cutoff=0x7ff8000000005a00
        elif label=="signed-zero":
            n=bits(-0.0)
            cutoff=bits(0.0)
            fill=bits(-0.0)
            cells=[bits(-0.0)]*(rows*cols)
        elif label=="exact-threshold":
            n=bits(1.0)
            cutoff=bits(2.0)
            cells=[bits(-2.0),bits(2.0),bits(1.0)]
        scalars={"factor":n,"threshold":cutoff,"fill":fill}
        words=[label]
        for name,_,scalar in ports:
            if scalar:
                words.append(f"{scalars[name]:x}")
            else:
                words.extend([str(rows),str(cols),"owned" if label=="owned" else "new"])
                words.extend(f"{word:x}" for word in cells)
        yield label, rows, cols, " ".join(words)

def parse(text):
    rows={}
    for line in text.splitlines():
        key,label,*payload=line.split()
        item=rows.setdefault(label,{"out":[]})
        if key=="out":
            item["out"].append((int(payload[0]),int(payload[1]),[int(word,16) for word in payload[2:]]))
        else:
            assert key in ("status","storage")
            item[key]=list(map(int,payload))
    return rows

def verify(args):
    cases_seen={}
    for name,(axis,pred,yes,no,scale,output,eligible) in CASES.items():
        case=args.out/name
        case.mkdir(parents=True)
        src=case/(name+".mec")
        src.write_text(SOURCE.format(axis=axis,pred=pred,yes=yes,no=no,scale=scale,output=output))
        inputs=case/"inputs.json"
        write(inputs,{"A":{"shape":[2,3],"values":[1.,2.,3.,4.,5.,6.]},
                      "factor":2.,"threshold":0.4,"fill":-0.25})
        cases_seen[name]={}
        for form in ("original","decoded"):
            out=case/form
            out.mkdir()
            obj=out/"entry.o"
            mode="emit-compact" if form=="original" else "emit-compact-decoded"
            with (out/"emit.log").open("wb") as log:
                subprocess.run([args.driver,src,inputs,"0",f"{mode}={obj}"],cwd=REPO,env=ENV,
                               stdout=log,stderr=log,check=True)
            meta=read(obj.with_suffix(".metadata.json"))
            fused=any("scalar_map_broadcast" in item for item in meta.get("fused_ordered_sums",[]))
            if args.previous:
                assert fused==eligible,(name,form,meta.get("fused_ordered_sums"))
            ports=[(bytes.fromhex(port["name"].rsplit("-",1)[1]).decode("utf-8"),
                    port["input_offset"],port["type"]["words"]==1) for port in meta["inputs"]]
            assert {name for name,_,_ in ports}=={"A","factor","threshold","fill"},ports
            entries=", ".join(f"({at}, {str(scalar).lower()})" for _,at,scalar in ports)
            (out/"layout.rs").write_text(
                f"const INPUT_WORDS: usize = {meta['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {meta['output_words']};\n"
                f"const INPUTS: [(usize, bool); {len(ports)}] = [{entries}];\n"
            )
            shutil.copyfile(HERE/"inputs-host.rs",out/"main.rs")
            shutil.copytree(REPO/"hosts/gpu/src/native_artifact/compact_runtime",out/"compact_runtime")
            with (out/"link.log").open("wb") as log:
                subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                                "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=out,env=ENV,
                               stdout=log,stderr=log,check=True)
            receipts={}
            for mode,caps in RUNS.items():
                tests=[item for item in cases(ports) if not caps or item[0]!="owned"]
                payload="\n".join(item[3] for item in tests)+"\n"
                proc=subprocess.run([out/"worker",*caps],input=payload,text=True,env=ENV,capture_output=True)
                (out/f"{mode}.stdin").write_text(payload)
                saved=out/f"{mode}.stdout"
                saved.write_text(proc.stdout)
                (out/f"{mode}.stderr").write_text(proc.stderr)
                proc.check_returncode()
                data=parse(proc.stdout)
                assert len(data)==len(tests)
                before=parse((args.previous/name/form/f"{mode}.stdout").read_text()) if args.previous else None
                for label, rows, cols, _ in tests:
                    actual=data[label]
                    status=actual["status"][0]
                    if label.startswith("bad-packet"):
                        assert status
                    elif not caps:
                        assert status==0,(name,form,mode,label,actual)
                    if before is None:
                        continue
                    baseline=before[label]
                    assert (baseline["status"],baseline["out"])==(actual["status"],actual["out"]),(name,form,mode,label)
                    if fused and not caps and status==0:
                        extent=cols if axis=="row" else rows
                        expected=actual["storage"]
                        assert baseline["storage"][0]-expected[0] == 2*bool(extent),(name,mode,label,baseline,actual)
                        assert baseline["storage"][1]-expected[1] == 16*extent
                        assert baseline["storage"][2]==expected[2]
                    else:
                        assert baseline["storage"]==actual["storage"],(name,form,mode,label,baseline,actual)
                receipts[mode]={"calls":len(tests),"successes":sum(not row["status"][0] for row in data.values()),
                                "stdout_sha256":sha(saved)}
            cases_seen[name][form]={"fused":fused,"object_sha256":sha(obj),"runs":receipts}
            print(name,form,fused,receipts["system"],flush=True)
    write(args.out/"qualification.json",{"driver":sha(args.driver),"qualifications":cases_seen})

if __name__=="__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("driver",type=Path)
    parser.add_argument("out",type=Path)
    parser.add_argument("--previous",type=Path)
    args=parser.parse_args()
    args.driver=args.driver.resolve()
    args.out=args.out.resolve()
    if args.previous:
        args.previous=args.previous.resolve()
    verify(args)
