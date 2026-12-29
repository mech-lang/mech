"""Qualification on the two already frozen compilers for all remaining MachSuite sources."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil
import sys

from remaining_c import ROOT, PRIOR, CASES
HISTORY=Path("./scratch/history")
sys.path.insert(0,str(HISTORY))
from complete_call import WHOLE
sys.path.insert(0,str(PRIOR))
from qualify_mech import compact_module,digest,explain,load,packet_source,record,save,worker_source

PINS={
    "A":{
        "commit":"5dbbe82d347d3fd64c3b08de9a89a227fdbda28a",
        "driver":HISTORY/"target/release/examples/historical_machsuite",
        "source":HISTORY/"source",
        "sha256":"c4ffacf2f748087270c3966c0a5e665c397b11fcf9ffd1463baaf9dfc33c06ff",
    },
    "B":{
        "commit":"38373ecb6ea23a8856168c5e5904cca962b362b3",
        "driver":PRIOR/"frozen-target/release/examples/machsuite_input_adapter",
        "source":PRIOR/"frozen-source",
        "sha256":load(PRIOR/"mech-qualification.json")["md"]["mech_driver_sha256"],
    },
}
MOD=compact_module()
WORKER=worker_source()
START=WORKER.index("#[cfg(not(any(workspace_graph, automatic_storage)))]\nfn main()")
STOP=WORKER.index("#[cfg(all(automatic_storage, durbin_controls))]\nfn main()",START)
COMPLETE=WORKER[:START]+WHOLE+"\n"+WORKER[STOP:]

def qualify(name,role):
    source=ROOT/"cases"/name
    actor=source/role
    actor.mkdir(exist_ok=False)
    pin=PINS[role]
    summary={"compiler_commit":pin["commit"],"source_sha256":digest(source/"main.mec"),
             "inputs_sha256":digest(source/"typed-inputs.json")}
    def status(label,detail="",**info):
        result=dict(summary,status=label,detail=detail,**info)
        save(actor/"qualification.json",result)
        print(name,role,label,detail[:300],flush=True)
        return result

    argv=[str(pin["driver"]),str(source/"main.mec"),str(source/"typed-inputs.json"),"0","emit-compact=entry.o"]
    code,out,err=record(argv,actor,"emit",timeout=180)
    obj=actor/"entry.o"
    if code or not obj.is_file():
        return status("Mech compile failed",explain(code,out,err))
    summary["object_sha256"]=digest(obj)
    if not (source/"typed-fixture.json").is_file():
        return status("C reference unavailable")
    fixture=load(source/"typed-fixture.json")
    meta=load(actor/"entry.metadata.json")
    assert meta.get("object_sha256",summary["object_sha256"])==summary["object_sha256"]
    try:
        packet=packet_source(fixture,meta)
    except (AssertionError,ValueError,KeyError,StopIteration) as problem:
        return status("Host ABI validation failed",repr(problem))
    (actor/"packets.rs").write_text(packet)
    shutil.copytree(pin["source"]/"hosts/gpu/src/native_artifact/compact_runtime",actor/"compact_runtime")
    validated={}
    for lane,worker in [("entry",WORKER),("whole",COMPLETE)]:
        codefile=lane+".rs"
        binary="mech-"+lane
        (actor/codefile).write_text(worker)
        link=MOD.compact_runtime_link(
            ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort","-C","link-arg=entry.o",
             codefile,"-o",binary],obj)
        save(actor/(lane+"-link.json"),link)
        code,out,err=record(link,actor,lane+"-link")
        if code:
            return status("Mech link failed",explain(code,out,err),qualified=validated)
        code,out,err=record(["./"+binary,"check"],actor,lane+"-check")
        if code:
            return status("Mech execution or output check failed",explain(code,out,err),qualified=validated)
        calls=MOD.validation(out,len(fixture["expected"]),False)
        assert calls["actual"]["shapes"]==fixture["shapes"]
        validated[lane]=dict(binary_sha256=digest(actor/binary),output_sha256=calls["actual"]["liveout_sha256"],
                        max_error=calls["actual"]["max_absolute_error"],storage=calls["actual"]["storage"])
    assert validated["entry"]["output_sha256"]==validated["whole"]["output_sha256"]
    return status("qualified",qualified=validated)

def main():
    for role,pin in PINS.items():
        assert digest(pin["driver"])==pin["sha256"]
    names=sys.argv[1:] or list(CASES)
    tasks=[(name,role) for name in names for role in PINS]
    def go(item):
        name,role=item
        return (name,role),qualify(name,role)
    with ThreadPoolExecutor(max_workers=4) as executor:
        outputs=dict(executor.map(go,tasks))
    complete={name:{role:outputs[name,role] for role in PINS} for name in names}
    if names==list(CASES):
        save(ROOT/"qualification.json",complete)
if __name__=="__main__":
    main()
