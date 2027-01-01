"""Symbolically verify the allocated program in the backend for both artifact forms."""
from common import *
import os

folder=HERE/"regalloc-check"
folder.mkdir()
fixture=next(row for row in read(FIXTURE/"cases.json")["cases"] if row["name"]=="3mm")
inputs=folder/"inputs.json"
write(inputs,fixture["inputs"])
environment={k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
environment["MECH_COMPACT_PAIR_REGISTER_SPILLS"]="checked"
details={}
for form in ("original","decoded"):
    mode="emit-compact" if form=="original" else "emit-compact-decoded"
    obj=folder/f"{form}.o"
    run=subprocess.run([HERE/"compiler",FIXTURE/"3mm.mec",inputs,"0",f"{mode}={obj}"],
                       cwd=REPO,env=environment,capture_output=True,check=False)
    (folder/f"{form}.stdout").write_bytes(run.stdout)
    (folder/f"{form}.stderr").write_bytes(run.stderr)
    run.check_returncode()
    receipt=json.loads(run.stdout.splitlines()[-1])
    assert receipt["status"]=="ok"
    details[form]={"object":sha(obj),"stderr":sha(folder/f"{form}.stderr"),"status":"ok"}
write(folder/"checked.json",details)
print(json.dumps(details),flush=True)
