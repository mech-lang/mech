"""Qualify an intact historical compact compiler on the seven frozen ports."""
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import json
import shutil
import subprocess
import sys

PORTS = Path("./scratch/holdout")
sys.path.insert(0, str(PORTS))
from qualify_mech import compact_module, digest, explain, load, packet_source, record, save, worker_source
from measure import NAMES

ROOT = Path(__file__).resolve().parent
RUNTIME = "hosts/gpu/src/native_artifact/compact_runtime"

def check(commit, driver, source):
    target = ROOT/"qualification"/commit
    target.mkdir(parents=True)
    validation = compact_module()
    def run(name):
        case = target/name
        case.mkdir()
        reference = PORTS/"cases"/name
        for filename in ("main.mec","typed-inputs.json","typed-fixture.json"):
            shutil.copyfile(reference/filename,case/filename)
        got = {
            "source_sha256":digest(case/"main.mec"),
            "inputs_sha256":digest(case/"typed-inputs.json"),
        }
        def finish(status, **details):
            result=dict(got,status=status,**details)
            save(case/"qualification.json",result)
            print(name,status,details.get("detail","")[:450],flush=True)
            return name,result

        argv=[str(driver),"main.mec","typed-inputs.json","0","emit-compact=entry.o"]
        code,out,err=record(argv,case,"emit",timeout=180)
        obj=case/"entry.o"
        if code or not obj.is_file():
            return finish("Mech compile failed",detail=explain(code,out,err))
        meta=load(case/"entry.metadata.json")
        got["object_sha256"]=digest(obj)
        assert meta.get("object_sha256", got["object_sha256"])==got["object_sha256"]
        fixture=load(case/"typed-fixture.json")
        try:
            (case/"packets.rs").write_text(packet_source(fixture,meta))
        except (AssertionError,ValueError,KeyError,StopIteration) as ex:
            return finish("Host ABI qualification failed",detail=repr(ex))
        shutil.copytree(source/RUNTIME,case/"compact_runtime")
        (case/"main.rs").write_text(worker_source())
        link=validation.compact_runtime_link(
            ["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
             "-C","link-arg=entry.o","main.rs","-o","mech-entry"],obj)
        save(case/"mech-link.json",link)
        code,out,err=record(link,case,"mech-link")
        if code:
            return finish("Mech Object link failed",detail=explain(code,out,err))
        code,out,err=record(["./mech-entry","check"],case,"mech-check")
        if code:
            return finish("Mech execution or output check failed",detail=explain(code,out,err))
        calls=validation.validation(out,len(fixture["expected"]),False)
        assert calls["actual"]["shapes"]==fixture["shapes"]
        return finish("qualified",
                      binary_sha256=digest(case/"mech-entry"),
                      output_sha256=calls["actual"]["liveout_sha256"],
                      max_absolute_error=calls["actual"]["max_absolute_error"],
                      cells=calls["actual"]["cells"])

    with ThreadPoolExecutor(max_workers=3) as executor:
        cases=dict(executor.map(run,NAMES))
    report=dict(
        commit=commit,driver_sha256=digest(driver),
        correct_native=sum(r["status"]=="qualified" for r in cases.values()),
        cases=cases,
    )
    save(target/"qualification.json",report)
    print(commit,report["correct_native"],"/",len(NAMES),flush=True)
    return report

if __name__=="__main__":
    ref,driver,source=sys.argv[1:]
    commit=subprocess.check_output(["git","-C","./mech","rev-parse",ref],text=True).strip()
    check(commit,Path(driver).resolve(),Path(source).resolve())
