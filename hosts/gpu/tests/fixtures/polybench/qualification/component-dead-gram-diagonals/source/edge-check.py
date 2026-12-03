from common import *
import argparse
import os
import shutil
import struct

BASE_PROGRAM = """base := A<[f64]>
products := base' ** base
fixed := [[((i == j)? | true => {fill} | false => {off}) | i <- 1u64..=size<u64>]' | j <- 1u64..=size]
{result}
"""
CASES = {
    "literal": ("2.5", "products[i,j]", "fixed", True),
    "runtime-fill": ("fill<f64>", "products[i,j]", "fixed", False),
    "escaped": ("2.5", "products[i,j]", "(products,fixed)", False),
    "read-diagonal": ("products[i,i] + 2.5", "products[i,j]", "fixed", False),
    "transposed-read": ("2.5", "products[j,i]", "fixed", False),
}
RUNS = {"system":[], "bounded":["8192","16"], "denied":["0","0"]}
ENV = {key:value for key,value in os.environ.items() if not key.startswith(("MECH_","DYLD_","LD_"))}

def word(value):
    return struct.pack(">d",value).hex()

def examples(ports):
    array = next(i for i,(name,_,_) in enumerate(ports) if name=="A")
    for label,rows,cols in [
        ("odd-width",3,5),("even-width",5,4),("one-column",5,1),
        ("empty-rows",0,5),("empty-columns",5,0),
        ("nans",3,5),("overflowed-diagonal",1,4),("zero-signs",2,3),
        ("short-result",3,5),("bad-index",3,5),(f"bad-packet-{array}",3,4),("retry",3,5),
    ]:
        fill = word(-0.0)
        cells = [word(float((i%7)-3)) for i in range(rows*cols)]
        if label == "nans":
            cells = [("7ff800000000001d","fff8000000000041","7ff0000000000000",word(-0.0))[i%4] for i in range(rows*cols)]
        if label == "overflowed-diagonal":
            cells = [word(1.e300),word(0.0),word(-0.0),word(0.0)]
        if label == "zero-signs":
            cells = [word(-0.0 if i%2 else 0.0) for i in range(rows*cols)]
        size = cols-1 if label=="short-result" else cols+1 if label=="bad-index" else cols
        values = {"size":f"{size:x}","fill":fill}
        fields=[label]
        for name,_,scalar in ports:
            if scalar:
                fields.append(values[name])
            else:
                fields.extend([str(rows),str(cols),"new",*cells])
        yield label," ".join(fields)

def parse(text):
    rows={}
    for line in text.splitlines():
        event,label,*fields=line.split()
        row=rows.setdefault(label,{"out":[]})
        if event=="out":
            row["out"].append([int(fields[0]),int(fields[1]),fields[2:]])
        else:
            assert event in ("status","storage")
            row[event]=[int(value) for value in fields]
    return rows

def run(driver,out,baseline):
    all_results={}
    for case,(fill,off,result,selected) in CASES.items():
        folder=out/case
        folder.mkdir(parents=True)
        source=folder/"example.mec"
        source.write_text(BASE_PROGRAM.format(fill=fill,off=off,result=result))
        inputs={"A":{"shape":[3,5],"values":[float(i%5-2) for i in range(15)]},"size":{"u64":5}}
        if case=="runtime-fill": inputs["fill"]=-0.0
        packet_file=folder/"inputs.json"
        write(packet_file,inputs)
        for form in ("original","decoded"):
            dest=folder/form
            dest.mkdir()
            obj=dest/"entry.o"
            mode="emit-compact"+("-decoded" if form=="decoded" else "")
            with (dest/"emit.log").open("wb") as log:
                subprocess.run([driver,source,packet_file,"0",mode+"="+str(obj)],env=ENV,cwd=REPO,stdout=log,stderr=log,check=True)
            meta=read(obj.with_suffix(".metadata.json"))
            selected_diagonal=meta.get("dead_gram_diagonals",[])
            if baseline:
                assert bool(selected_diagonal)==selected,(case,form,selected_diagonal)
                if selected:
                    assert selected_diagonal[0]["fill_bits"]==word(2.5)
            ports=[(bytes.fromhex(port["name"].rsplit("-",1)[1]).decode("utf-8"),
                    port["input_offset"],port["type"]["words"]==1) for port in meta["inputs"]]
            entries=", ".join(f"({at}, {str(scalar).lower()})" for _,at,scalar in ports)
            (dest/"layout.rs").write_text(
                f"const INPUT_WORDS: usize = {meta['input_words']};\n"
                f"const OUTPUT_WORDS: usize = {meta['output_words']};\n"
                f"const INPUTS: [(usize, bool); {len(ports)}] = [{entries}];\n"
            )
            shutil.copyfile(HERE/"edge"/"inputs-host.rs",dest/"main.rs")
            shutil.copytree(RUNTIME,dest/"compact_runtime")
            with (dest/"link.log").open("wb") as log:
                subprocess.run(["rustc","--edition=2024","-C","opt-level=2","-C","panic=abort",
                    "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=dest,stdout=log,stderr=log,check=True)
            data={}
            samples=dict(examples(ports))
            payload="\n".join(samples.values())+"\n"
            for policy,flags in RUNS.items():
                proc=subprocess.run([dest/"worker",*flags],env=ENV,cwd=dest,
                    input=payload,text=True,capture_output=True,check=True)
                (dest/(policy+".stdout")).write_text(proc.stdout)
                (dest/(policy+".stderr")).write_text(proc.stderr)
                rows=parse(proc.stdout)
                assert set(rows)==set(samples),(case,form,policy,rows.keys(),samples.keys())
                if not flags: assert rows["retry"]["status"]==[0,0]
                if baseline:
                    previous=parse((baseline/case/form/(policy+".stdout")).read_text())
                    assert rows==previous,(case,form,policy,{label:(previous[label],rows[label])
                        for label in sorted(rows) if previous[label]!=rows[label]})
                data[policy]={"calls":len(rows),"successes":sum(not x["status"][0] for x in rows.values()),
                              "stdout_sha256":sha(dest/(policy+".stdout"))}
            all_results[case+"/"+form]={"selection":selected_diagonal,"object_sha256":sha(obj),"passes":data}
            print(case,form,selected_diagonal,len(samples)*len(RUNS),flush=True)
    write(out/"receipt.json",all_results)

if __name__=="__main__":
    cli=argparse.ArgumentParser()
    cli.add_argument("driver",type=Path)
    cli.add_argument("out",type=Path)
    cli.add_argument("--baseline",type=Path)
    args=cli.parse_args()
    run(args.driver.resolve(),args.out.resolve(),args.baseline.resolve() if args.baseline else None)
