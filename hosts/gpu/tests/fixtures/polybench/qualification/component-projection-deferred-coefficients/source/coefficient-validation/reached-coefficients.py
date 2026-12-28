"""Count coefficient guards and reach the terminal scan on an overflowing coefficient."""
import re
import shutil
from common import *

api_path = SCRATCH/"row-run-projection-suite/count-native.py"
source = api_path.read_text().replace("def invoke(cwd,*args):","def invoke(cwd,*args,input_data=None):")
source = source.replace("cwd=cwd,capture_output=True)","cwd=cwd,capture_output=True,input=input_data)")
source = source.replace('control=invoke(out,out/"linked"); actual=invoke(out,counted)', '''packet = form / "call.stdin"
    data = packet.read_bytes() if packet.exists() else None
    control=invoke(out,out/"linked",input_data=data); actual=invoke(out,counted,input_data=data)''')
api={}
exec(compile(source,str(api_path),'exec'),api)
roots={"guarded":SCRATCH/"private-column-copy/qualified/arm/arm.json",
       "deferred":HERE/"qualified/arm/arm.json"}

def points(phase,ops):
    extent=phase["code_bytes"]
    entries={p:op for p,op in ops.items() if p<extent}
    assert [p for p,o in entries.items() if o["op"] in ("b","cbz","cbnz") or o["op"].startswith("b.")], "expected one phase"
    lane=[p for p,o in entries.items() if o["op"]=="fmul.2d" and re.search(r"v\d+\[[01]\]",o["args"])]
    assert len(lane)==40
    region={p:o for p,o in entries.items() if lane[19]<p<lane[20]}
    publish,=[p for p,o in entries.items() if p<0x120 and o["op"]=="mov" and re.fullmatch(r"x1, #(?:0xe9|233)",o["args"])]
    scan_check,=[p for p,o in entries.items() if p<publish and o["op"]=="cmeq.2d"]
    scan,=[p for p,o in entries.items() if scan_check-16<p<scan_check and o["op"] in ("ldr","ldur") and o["args"].startswith("q")]
    coef,=[p for p,o in region.items() if o["op"]=="str" and o["args"].startswith("q")]
    tests=[p for p,o in region.items() if o["op"]=="cmeq.2d"]
    assert len(tests)<=1
    sites={coef:"paired_coefficient_store",scan:"terminal_residual_load",publish:"phase_publication"}
    sites.update({p:"paired_coefficient_check" for p in tests})
    return sites

def count(path, out, phase, sites):
    r=api["run_counts"](path,out,phase["symbol"],sites)
    return {p["group"]:p["hits_per_call"] for p in r["sites"]}

observed={}
for role,ref in roots.items():
    case=read(ref)["inventory"]["cases"]["gramschmidt"]
    assert case["original"]["object"]["sha256"]==case["decoded"]["object"]["sha256"]
    obj=valid(case["original"]["object"])
    phase=read(valid(case["original"]["metadata"]))["numeric_phases"][0]
    sites=points(phase, api["disassemble"](obj))
    assert ("paired_coefficient_check" in sites.values())==(role=="guarded")
    ordinary=count(obj.parent,HERE/"probes"/role,phase,sites)
    assert ordinary["paired_coefficient_store"]==210 and ordinary["terminal_residual_load"]==300 and ordinary["phase_publication"]==1
    if role=="guarded":
        assert ordinary["paired_coefficient_check"]==210
    path=HERE/"overflow-witness"/role
    path.mkdir(parents=True)
    replay=HERE/"gram-replay/B/original"
    for file in ("main.rs","layout.rs"):
        shutil.copy2(replay/file,path)
    shutil.copytree(replay/"compact_runtime",path/"compact_runtime")
    shutil.copy2(obj,path/"entry.o")
    rows=(replay/"ordinary.stdin").read_text().splitlines(keepends=True)
    row=next(line for line in rows if line.startswith("coefficient-overflow "))
    (path/"call.stdin").write_text(row*2)
    subprocess.run(["rustc","--edition=2024","-C","opt-level=3","-C","panic=abort",
                    "-C","link-arg=entry.o","main.rs","-o","worker"],cwd=path,check=True)
    exact=subprocess.check_output([path/"worker"],input=(row*2).encode())
    (path/"call.stdout").write_bytes(exact)
    overflow=count(path,HERE/"probes"/(role+"-overflow"),phase,sites)
    assert overflow["phase_publication"]==0
    if role=="guarded":
        assert overflow=={"paired_coefficient_check":1,"paired_coefficient_store":0,
                          "terminal_residual_load":0,"phase_publication":0},overflow
    else:
        assert overflow=={"paired_coefficient_store":14,"terminal_residual_load":1,"phase_publication":0},overflow
    observed[role]={"ordinary":ordinary,"overflow":overflow,"Object_sha256":sha(obj),
                    "overflow_output_sha256":hashlib.sha256(exact).hexdigest(),
                    "phase":{"code_bytes":phase["code_bytes"],"stack_bytes":phase["stack_bytes"]}}
assert observed["guarded"]["overflow_output_sha256"]==observed["deferred"]["overflow_output_sha256"]
write(HERE/"physical.json",observed)
print(json.dumps(observed,indent=2))
