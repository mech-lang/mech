"""Compare the new result transport with the original using one host runtime."""
import re
import struct
from common import *

reference=read(BASE)
a,b=(read(HERE/f"qualified-{role}/arm/arm.json") for role in "AB")
assert a["host"]["sha256"]==b["host"]["sha256"]
assert a["inventory"]["compiler"]["sha256"]==BASE_SHA
assert set(a["inventory"]["cases"])==set(b["inventory"]["cases"])
cases={}
changed=[]
expected={"2mm","3mm","atax"}

def code(path, symbol, size):
    data=path.read_bytes()
    symbols=subprocess.check_output(["nm","-n",path],text=True)
    target=int(re.search(rf"(?m)^([0-9a-f]+) \w _{re.escape(symbol)}$",symbols)[1],16)
    position=32
    for _ in range(struct.unpack_from("<I",data,16)[0]):
        kind,length=struct.unpack_from("<II",data,position)
        if kind==0x19:
            vm,_,at,span=struct.unpack_from("<QQQQ",data,position+24)
            if vm<=target and target+size<=vm+span:
                start=at+target-vm
                return hashlib.sha256(data[start:start+size]).hexdigest()
        position+=length
    raise ValueError((path,symbol,size))

for name in a["inventory"]["cases"]:
    variants={}
    for form in ("original","decoded"):
        a0=reference["inventory"]["cases"][name][form]
        records={}
        for side,arm in (("A",a),("B",b)):
            info=arm["inventory"]["cases"][name][form]
            whole=arm["boundary_workers"]["cases"][name][form]["whole"]
            source=valid(info["object"])
            meta=read(valid(info["metadata"]))
            if side=="A":
                assert sha(source)==a0["object"]["sha256"]
            report=meta.get("automatic_matrix_storage",{})
            binary=valid(info["worker"])
            whole_binary=Path(whole["argv"][0])
            assert sha(whole_binary)==whole["sha256"]
            if name in expected:
                assembly=subprocess.check_output(["nm","-u",source],text=True)
                has_result="mech_compact_allocate_owned_f64_result" in assembly
                assert has_result==(side=="B"), (name,side)
                exports={}
                for key in ("arithmetic","streamed_column"):
                    function=report.get(key)
                    if function and "arithmetic" in function:
                        function=function["arithmetic"]
                    if function and "symbol" in function:
                        exports[key]=code(binary,function["symbol"],function["code_bytes"])
            else:
                exports={}
            records[side]={
                "source":info["source_sha256"],"packet":info["packets_sha256"],
                "liveout":whole["actual"],"arithmetic":exports,
                "wrapper":report.get("ordinary_entry"),
                "object_sha256":sha(source),"entry":sha(binary),"whole":sha(whole_binary),
                "same_entry_as_published":sha(binary)==a0["worker"]["sha256"],
            }
        for key in ("source","packet","liveout","arithmetic"):
            assert records["A"][key]==records["B"][key],(name,form,key)
        for key in ("object_sha256","entry","whole"):
            assert (records["A"][key]!=records["B"][key])==(name in expected), (name,form,key)
        variants[form]=records
    if name in expected:
        changed.append(name)
    cases[name]=variants
scope={"changed_cases":sorted(changed),"cases":cases,"qualified_cases":len(cases)}
write(HERE/"focused-scope.json",scope)
write(HERE/"physical-work.json",{
    side:{name:{form:result[form][side] for form in ("original","decoded")}
          for name,result in cases.items() if name in expected} for side in "AB"})
for case in changed:
    row=cases[case]["original"]
    print(case,*({k:row[side][k] for k in ("wrapper","same_entry_as_published")}
                 for side in "AB"))
