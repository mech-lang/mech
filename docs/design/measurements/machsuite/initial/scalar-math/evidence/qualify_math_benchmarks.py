"""Qualify the two completed MachSuite ports and strict C for fresh timed runs."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import os
import shutil
import sys

ROOT=Path(__file__).resolve().parent
PRIOR=Path("./scratch/holdout")
HISTORY=Path("./scratch/history")
REST=Path("./scratch/rest")
sys.path[:0]=[str(REST),str(HISTORY),str(PRIOR)]
from remaining_c import CASES,CLANG,C_FLAGS
from complete_call import WHOLE
from qualify_mech import compact_module,digest,explain,load,packet_source,record,save,worker_source

NAMES=("fft-transpose","backprop")
EXAMPLE=ROOT/"target/release/examples/polybench_qualification"
RUNTIME=ROOT/"source/hosts/gpu/src/native_artifact/compact_runtime"
MOD=compact_module()
ENTRY=worker_source()
START=ENTRY.index("#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main()")
STOP=ENTRY.index("#[cfg(all(automatic_storage, durbin_controls))]\nfn main()",START)
COMPLETE=ENTRY[:START]+WHOLE+"\n"+ENTRY[STOP:]

def checked(argv,cwd,label):
    code,out,err=record(argv,cwd,label,timeout=180)
    if code:
        raise RuntimeError(f"{label}: {cwd.name} {explain(code,out,err)}")
    return out

def reference_for(name,where,case,fixture):
    c=load(REST/"c-qualification.json")[name]
    path=REST/"cases"/name
    target=where/"c"
    target.mkdir()
    shutil.copy2(path/"c-worker",target/"c-worker")
    c_proof=dict(arguments=c["arguments"],binary_sha256=digest(target/"c-worker"))
    if name=="backprop":
        assert fixture["oracle_exact_count"]==len(fixture["expected"])
        assert fixture["oracle_max_absolute_error"]==0
        expected=fixture["expected"]
        reference=target/"independent-check.data"
        i=0
        parts=[]
        for rows,cols in fixture["shapes"]:
            count=rows*cols
            parts.append("%%\n"+"\n".join(format(v,".17g") for v in expected[i:i+count]))
            i+=count
        assert i==len(expected)
        reference.write_text("\n".join(parts)+"\n")
        c_proof["arguments"]=[c["arguments"][0],str(reference)]
        shutil.copyfile(path/"adapter.c",target/"adapter.c")
        upstream=REST/"upstream"/case.upstream
        common=REST/"upstream/common"
        audit=[CLANG,*C_FLAGS,"-fsanitize=address,undefined","-fno-sanitize-recover=all",
               "-I",str(upstream),"-I",str(common),str(upstream/(case.stem+".c")),
               str(upstream/"local_support.c"),str(common/"support.c"),"adapter.c","-lm","-o","c-audit"]
        checked(audit,target,"audit-build")
    else:
        assert c["status"]=="C qualified" and c["sanitizers"]=="passed"
        assert c_proof["binary_sha256"]==c["binary_sha256"]
        shutil.copy2(path/"c-audit",target/"c-audit")
    expected_record=dict(elapsed_ns=0,values=fixture["expected"])
    for actor in ("c-worker","c-audit"):
        for mode in ("check","check-whole"):
            result=checked(["./"+actor,mode,*c_proof["arguments"]],target,actor+"-"+mode)
            assert [json.loads(line) for line in result.splitlines()]==[expected_record,expected_record]
    return c_proof

def validate_compact(name,where,fixture,c_proof):
    res={"C":c_proof}
    for form in ("original","decoded"):
        actor=where/form
        actor.mkdir()
        shutil.copytree(RUNTIME,actor/"compact_runtime")
        name_and_output="emit-compact"+("-decoded" if form=="decoded" else "")+"=entry.o"
        code,out,err=record([str(EXAMPLE),str(where/"main.mec"),str(where/"typed-inputs.json"),"0",name_and_output],
                            actor,"emit",timeout=180)
        obj=actor/"entry.o"
        if code or not obj.is_file():
            raise RuntimeError(f"{name} {form}: {explain(code,out,err)}")
        meta=load(actor/"entry.metadata.json")
        assert meta["object_sha256"]==digest(obj)
        (actor/"packets.rs").write_text(packet_source(fixture,meta))
        qualified={}
        for lane,worker in [("entry",ENTRY),("whole",COMPLETE)]:
            codefile=lane+".rs"
            binary="mech-"+lane
            (actor/codefile).write_text(worker)
            link=MOD.compact_runtime_link(
                ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C",
                 "link-arg=entry.o",codefile,"-o",binary],obj)
            save(actor/(lane+"-link.json"),link)
            checked(link,actor,lane+"-link")
            result=checked(["./"+binary,"check"],actor,lane+"-check")
            calls=MOD.validation(result,len(fixture["expected"]),False)
            actual=calls["actual"]
            assert actual["shapes"]==fixture["shapes"]
            qualified[lane]={"binary_sha256":digest(actor/binary),
                 "output_sha256":actual["liveout_sha256"],
                 "max_error":actual["max_absolute_error"],"storage":actual["storage"]}
        assert qualified["entry"]["output_sha256"]==qualified["whole"]["output_sha256"]
        res[form]=dict(object_sha256=digest(obj),qualified=qualified)
        print(name,form,"correct at both boundaries",qualified["entry"]["max_error"],flush=True)
    assert res["original"]["qualified"]["entry"]["output_sha256"]==res["decoded"]["qualified"]["entry"]["output_sha256"]
    save(where/"qualification.json",res)
    return res

def qualify(name):
    parent=ROOT/"qualification"/name
    parent.mkdir(parents=True)
    old=REST/"cases"/name
    fixture=load(ROOT/"backprop-fixture.json" if name=="backprop" else old/"typed-fixture.json")
    save(parent/"typed-fixture.json",fixture)
    for file in ("main.mec","typed-inputs.json"):
        override=ROOT/"ports"/(name+".mec")
        shutil.copyfile(override if file=="main.mec" and override.is_file() else old/file,parent/file)
    ready=ROOT/"c-ready"/name
    c_proof=load(ready/"reference.json")
    c_proof["directory"]=str(ready/"c")
    assert digest(ready/"c/c-worker")==c_proof["binary_sha256"]
    return name,validate_compact(name,parent,fixture,c_proof)

if __name__=="__main__":
    names=sys.argv[1:] or NAMES
    with ThreadPoolExecutor(max_workers=2) as pool:
        results=dict(pool.map(qualify,names))
    if set(names)==set(NAMES):
        save(ROOT/"qualification.json",results)
