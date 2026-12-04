"""Compare allocator traffic on the qualified Objects without scoring timers."""
import shutil
import runpy
from common import *

resources = SCRATCH / "shared-matvec-current-cost"
runtime_link = runpy.run_path(str(TOOLS/"qualify-polybench-compact-call.py"))["compact_runtime_link"]
report={}
for role, label in (("A","baseline"),("B","candidate")):
    counts=report[role]={}
    for case in ("bicg","mvt"):
        source=HERE/(label+"-qualified")/"entry"/case/"original"
        folder=HERE/"allocation-census"/role/case
        folder.mkdir(parents=True)
        for name in ("entry.o","entry.metadata.json","packets.rs"):
            shutil.copyfile(source/name,folder/name)
        shutil.copytree(source/"compact_runtime",folder/"compact_runtime")
        shutil.copyfile(resources/"profile-worker.rs",folder/"main.rs")
        subprocess.run(["clang","-O2","-c",resources/"sampler.c","-o","sampler.o"],cwd=folder,check=True)
        command=runtime_link(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
            "-C","link-arg=sampler.o","-C","link-arg=entry.o","--cfg","allocation_census","main.rs","-o","worker"],folder/"entry.o")
        subprocess.run(command,cwd=folder,check=True)
        meta=read(folder/"entry.metadata.json")
        output=subprocess.check_output([folder/"worker","0",str(meta["code_bytes"]),"1"],cwd=folder,text=True)
        (folder/"counts.txt").write_text(output)
        rows=[row.split() for row in output.splitlines()]
        allocations,releases=([int(row[1]) for row in rows if row[0]==tag] for tag in ("allocation","release"))
        logical=list(map(int,rows[0][1:]))
        assert sorted(allocations)==sorted(releases)
        assert logical==[2,640,640]
        assert len(allocations)==(1 if role=="A" else 0)
        assert sha(folder/"entry.o")==meta["object_sha256"]
        counts[case]={"physical_allocation_bytes":allocations,"physical_release_bytes":releases,
                      "logical_requests_requested_and_peak_bytes":logical,"object_sha256":meta["object_sha256"]}
        print(role, case, counts[case],flush=True)
write(HERE/"physical.json",report)
