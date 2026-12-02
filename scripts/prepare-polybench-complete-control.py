#!/usr/bin/env python3
"""Build and qualify published strict-C kernels with ordinary storage preparation."""
import argparse
import hashlib
import importlib.util
import json
import math
import os
from pathlib import Path
import shutil
import struct
import subprocess

SUPPORT = {

    "utilities/polybench.c": "5de1de319495831bdb589a1ae8c2bfaf336f55c5549ab428c83d9d5905177f58",
    "utilities/polybench.h": "a709a71b20ae86e46215c2645c604ea0296771bc3e8efbce63bcd9676f58b521",
}

SCOPE = {
    "deriche": {"header":"8570ecf0f1db2dd23ee174861be7797cf636e1d6b87ca1604e34ab15536b3c91",
        "visible":"imgOut (owned return)", "mutable_inputs":[], "c_scratch":["y1","y2"],
        "included":["allocate imgOut, y1 and y2, run published kernel_deriche including coefficients, all four recursive filters and both image combines",
                    "free y2, y1 and imgOut"],
        "prepared":"only the 64 by 64 imgIn and alpha; none of the three output or scratch images are initialized by the published initializer"},
    "gramschmidt": {"header":"cdd62972c51689f2c0408da9aa5fd331e8883453ab4b29b653630f94edbba0c5",
        "visible":"A, R, Q (caller-owned inputs/outputs, in that order)", "mutable_inputs":["A","R","Q"],
        "c_scratch":[], "included":["call published kernel_gramschmidt on all three current matrices, including its scalar locals and return"],
        "prepared":"A, R and Q are caller-owned initialized matrices. Restore all three snapshots before cache preparation"},
    "3mm": {"header":"93158ef7ccd8f9558029303299d000548f888eb77bf52b8b42d618c12d669804",
        "visible":"G", "mutable_inputs":[], "c_scratch":["E","F"],
        "included":["allocate E, F, G using the published declarations; execute all three matrix products","free G, F and E"],
        "prepared":"A, B, C and D bound and initialized"},
    "doitgen": {"header":"8de32c7d685c028f6c7f2e1992f4013bd5e64cd1548c653a4eed5e93dd318d35",
        "visible":"A (caller-owned input/output)", "mutable_inputs":["A"], "c_scratch":["sum"],
        "included":["allocate NP-cell sum; execute all ordered per-slice reductions and writes back to A","free sum"],
        "prepared":"A and C4 bound and initialized; restore the mutable A to its snapshot before cache preparation"},
    "gemm": {"header":"69147d88e4d87e4e5e0be1fdfa0e766863072bc23aa73739a9d3fc378304ba52",
        "visible":"C (caller-owned input/output)", "mutable_inputs":["C"], "c_scratch":[],
        "included":["call the published kernel_gemm on caller-owned C; scale C by beta, then accumulate (alpha*A[i,k])*B[k,j] in source order"],
        "prepared":"A, B, C, alpha and beta initialized by the published initializer; restore C from its snapshot before cache preparation"},
    "durbin": {"header":"fa4fb13ad8dbf44edf1136ecdc9356bcb4ee62c1486432ef40b7dc1397a7f99c",
        "visible":"y (returned vector)", "mutable_inputs":[], "c_scratch":["z (local to kernel_durbin)"],
        "included":["allocate the published y array and call the original kernel_durbin, including its local prefix scratch","free y"],
        "prepared":"r bound and initialized by the published initializer"},
}

def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()

def main():
    p = argparse.ArgumentParser(description=__doc__)
    for key in ("repo", "suite", "strict-kernel", "out"):
        p.add_argument("--"+key, required=True, type=Path)
    p.add_argument("--case",choices=SCOPE,default="3mm")
    p.add_argument("--raw-build",type=Path,help="retained original C adapter build with sources, binaries and manifest.json")
    p.add_argument("--cc", default="clang")
    args = p.parse_args()
    repo, suite, kernel, out = [v.resolve() for v in (args.repo,args.suite,args.strict_kernel,args.out)]
    fixture = repo/"hosts/gpu/tests/fixtures/polybench"
    manifest = json.loads((fixture/"cases.json").read_text())
    name=args.case
    scope=SCOPE[name]
    case = next(c for c in manifest["cases"] if c["name"] == name)
    strict = json.loads((fixture/"baseline-m3-mini.json").read_text())["runs"][name+"-mini"]["c_binary_sha256"]
    assert sha(kernel) == strict
    inputs = dict(SUPPORT)
    inputs[case["upstream_c_path"]] = case["upstream_c_sha256"]
    inputs[str(Path(case["upstream_c_path"]).with_suffix(".h"))]=scope["header"]
    assert all(sha(suite/path) == fingerprint for path, fingerprint in inputs.items())
    checks = repo/"scripts/qualify-polybench-compact-call.py"
    spec=importlib.util.spec_from_file_location("call_validation",checks)
    v=importlib.util.module_from_spec(spec)
    spec.loader.exec_module(v)

    out.mkdir(parents=True,exist_ok=False)
    for path in inputs:
        dest=out/"upstream"/path
        dest.parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(suite/path,dest)
    templates=Path(__file__).resolve().parent/"polybench_compact"
    source=templates/(name+"-complete.c")
    shutil.copyfile(templates/"complete-control.h",out/"complete-control.h")
    shutil.copyfile(source,out/"control.c")
    values=case["expected"]
    header=out/"expected.inc"
    header.write_text("static const double expected_values[] = {\n" +
                      ",\n".join(float(value).hex() for value in values)+"\n};\n")
    target=out/"strict-complete"
    build=[args.cc,*manifest["c_flags"],"-I","upstream/utilities","-I",
           str(Path("upstream")/Path(case["upstream_c_path"]).parent),"control.c","-lm","-o",target.name]
    env={key:value for key,value in os.environ.items() if not key.startswith(("DYLD_","LD_","MECH_"))}
    compile=subprocess.run(build,cwd=out,env=env,capture_output=True)
    (out/"compile.stderr").write_bytes(compile.stderr)
    compile.check_returncode()
    cmd=[str(target),"check"]
    check=subprocess.run(cmd,cwd=out,env=env,capture_output=True)
    (out/"check.stdout").write_bytes(check.stdout)
    (out/"check.stderr").write_bytes(check.stderr)
    check.check_returncode()
    calls=v.validation(check.stdout.decode(),len(values),False)
    mats=case["inputs"]
    shape=([mats["A"]["shape"][0],mats["D"]["shape"][1]] if name=="3mm"
           else mats["imgOut"]["shape"] if name=="deriche"
           else mats["y"]["shape"] if name=="durbin" else mats[scope["mutable_inputs"][0]]["shape"])
    visible_shapes=([mats[k]["shape"] for k in ("A","R","Q")] if name=="gramschmidt" else [shape])
    assert all(c["shapes"]==visible_shapes for c in calls.values())
    # Verify every live-out against the fixture in Python as well as in the C call.
    for segment in check.stdout.decode().split("call ")[1:]:
        actual=[struct.unpack(">d",bytes.fromhex(line[5:]))[0] for line in segment.splitlines() if line.startswith("word ")]
        assert len(actual)==len(values) and all(math.isfinite(a) and math.isclose(a,b,rel_tol=1e-10,abs_tol=1e-9)
                                                 for a,b in zip(actual,values))
    # Match the generated raw source and measured binary to the retained baseline build.
    generator=repo/"scripts/prepare-polybench-c.py"
    spec=importlib.util.spec_from_file_location("published_c",generator)
    original=importlib.util.module_from_spec(spec); spec.loader.exec_module(original)
    original.SUITE=suite
    raw_source,_=original.wrapper(suite/case["upstream_c_path"])
    raw=out/"raw-c"; raw.mkdir()
    (raw/(name+".c")).write_text(raw_source)
    retained=args.raw_build.resolve() if args.raw_build else suite.parent.parent/"build/v4.2.1-mini"
    build_record=json.loads((retained/"manifest.json").read_text())[name]
    assert build_record["status"]=="ok" and build_record["source_sha256"]==case["upstream_c_sha256"]
    assert (retained/(name+".c")).read_text()==raw_source and sha(retained/name)==strict
    (raw/"build-record.json").write_text(json.dumps(build_record,indent=2)+"\n")
    raw_build=build_record["compile_command"]
    receipt={"schema":"mech.polybench.automatic-c-control.v1","complete":True,"case":name,"calls_timed":0,
             "compiler":subprocess.check_output([args.cc,"--version"],text=True).strip(),
             "compile":build,"compiler_flags":manifest["c_flags"],"published_sources":inputs,
             "strict_kernel_sha256":strict,"control_sha256":sha(target),"source_sha256":sha(out/"control.c"),
             "common_header_sha256":sha(out/"complete-control.h"),"expected_header_sha256":sha(header),"checks_sha256":sha(checks),"raw_check_sha256":sha(out/"check.stdout"),
             "calls":calls,"visible_output":scope["visible"],"upstream_scratch":scope["c_scratch"],
             "upstream_mutated_inputs":scope["mutable_inputs"],
             "whole_timer":scope["included"],"excluded":[scope["prepared"],"warm-up and cache preparation",
                      "inspect the measured live output after computation and before timing final cleanup"],
             "strict_kernel_timer":{"binary_sha256":strict,"retained_binary_sha256":sha(retained/name),"retained_build_sha256":sha(raw/"build-record.json"),"compile":raw_build,
                       "generated_source_sha256":sha(raw/(name+".c")),"generator_sha256":sha(generator),
                       "inside":"unmodified published kernel writes and arithmetic",
                       "outside":"all published buffers, initialization, snapshot restoration, matched warm-up/cache and output inspection",
                       "command":[str(kernel),"1"]}}
    receipt["matrix_shapes"]={k:v["shape"] for k,v in mats.items() if isinstance(v,dict) and "shape" in v}
    if name=="gramschmidt":
        receipt["visible_shapes"]=visible_shapes
        receipt["whole_timer_segments"]=["kernel_gramschmidt"]
        receipt["excluded"]=[scope["prepared"],"warm-up and cache preparation",
                             "inspect all three arrays and free caller backing after the timer"]
        changed=subprocess.run([str(target),"changed"],cwd=out,env=env,capture_output=True,check=True)
        (out/"changed.stdout").write_bytes(changed.stdout)
        table=[line.split() for line in changed.stdout.decode().splitlines()]
        names=["A","R","Q"]
        wanted=[(key,struct.pack(">d",2*value if key=="A" else -(index+1)*0.125 if key=="R" else (index+1)*0.25).hex())
                for key in names for index,value in enumerate(mats[key]["values"])]
        assert [(key,bits) for key,bits,_ in table]==wanted
        assert all(math.isfinite(struct.unpack(">d",bytes.fromhex(bits))[0]) for _,_,bits in table)
        retained=sum(1 for j,(_,a,b) in enumerate([r for r in table if r[0]=="R"])
                     if j%visible_shapes[1][1]<j//visible_shapes[1][1] and a==b)
        assert retained==visible_shapes[1][0]*(visible_shapes[1][0]-1)//2
        receipt["changed_oracle"]={"method":"published strict kernel on 2*A, distinct nonzero initialized Q and R",
                                   "raw_sha256":sha(out/"changed.stdout"),"rows":len(table),
                                   "unchanged_strict_lower_R_words":retained}
    else:
        receipt["visible_shape"]=shape
    if name=="durbin":
        changed=subprocess.run([str(target),"changed"],cwd=out,env=env,capture_output=True,check=True)
        (out/"changed.stdout").write_bytes(changed.stdout)
        rows=[line.split() for line in changed.stdout.decode().splitlines()]
        assert len(rows)==len(values) and all(len(row)==2 for row in rows)
        assert [r for r,_ in rows]==[struct.pack(">d",x).hex() for x in reversed(mats["r"]["values"])]
        assert all(math.isfinite(struct.unpack(">d",bytes.fromhex(y))[0]) for _,y in rows)
        receipt["changed_oracle"]={"method":"published strict kernel on reversed r","raw_sha256":sha(out/"changed.stdout"),
                                   "rows":len(rows)}
    if name=="deriche":
        receipt["whole_timer_segments"]=["allocate imgOut/y1/y2; kernel_deriche","free y2/y1/imgOut"]
        receipt["scalar_inputs"]={"alpha":mats["alpha"]}
        for mode in ("changed","feedback"):
            oracle=subprocess.run([str(target),mode],cwd=out,env=env,capture_output=True,check=True)
            output=out/(mode+".stdout")
            output.write_bytes(oracle.stdout)
            words=[line.split() for line in oracle.stdout.decode().splitlines()]
            width,height=shape
            assert len(words)==width*height and all(len(row)==2 for row in words)
            before=([((17*i+59*j+3*i*j)%97-48)/64.0 for i in range(width) for j in range(height)]
                    if mode=="changed" else values)
            assert [source for source,_ in words]==[struct.pack(">d",v).hex() for v in before]
            assert all(math.isfinite(struct.unpack(">d",bytes.fromhex(result))[0]) for _,result in words)
            receipt[mode+"_oracle"]={"method":"strict published kernel on a signed asymmetric image" if mode=="changed"
                                     else "strict second filter of the published result",
                                     "raw_sha256":sha(output),"rows":len(words)}
    if name=="gemm":
        receipt["scalars"]={k:mats[k] for k in ("alpha","beta")}
        receipt["whole_timer_segments"]=["kernel_gemm"]
        receipt["excluded"]=[scope["prepared"],"warm-up and cache preparation",
                             "inspect the mutated C and release caller-owned inputs after the timer"]
    (out/"qualification.json").write_text(json.dumps(receipt,indent=2,allow_nan=False)+"\n")
    print(target, calls["actual"]["cells"],calls["actual"]["liveout_sha256"])

if __name__=="__main__":
    main()
