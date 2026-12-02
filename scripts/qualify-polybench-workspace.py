#!/usr/bin/env python3
"""Qualify same-Object caller workspace and system adapters on whole compact entries."""
import argparse
from pathlib import Path
import importlib.util
import json
import math
import os
import shutil
import subprocess


def load_worker_tools(root):
    spec = importlib.util.spec_from_file_location("compact_call", root / "scripts/qualify-polybench-compact-call.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def graph_source(meta):
    graph = meta.get("workspace_allocation_graph")
    if graph is None:
        raise ValueError("the compiler provides no admitted workspace allocation graph")
    ports = {p["value"]: p for p in meta["inputs"]}
    def number(n):
        assert type(n) is int and 0 <= n <= 2**32 - 1
        return n
    known = set()
    inputs = []
    for row in graph["inputs"]:
        value = number(row["value"])
        assert value not in known
        known.add(value)
        p = ports[value]
        matrix = row["matrix"]
        assert type(matrix) is bool and matrix == ("array_element" in p["type"]["kind"])
        inputs.append(f"({value},{number(p['input_offset'])},{str(matrix).lower()})")
    assert known == set(ports)
    steps = []
    for row in graph["steps"]:
        args = [number(n) for n in row["operands"]]
        op = row["op"]
        assert (op == "copy" and len(args) == 1 or op in ("product","broadcast") and len(args) == 2)
        assert all(n in known for n in args)
        output = number(row["output"])
        assert output not in known
        known.add(output)
        expr = f"Step::{op.capitalize()}({','.join(map(str,args))})"
        steps.append(f"({number(row['site'])},{output},{expr})")
    owners = []
    offset = 0
    for ty in meta["output_types"]:
        owners.extend(offset + number(index) for index in ty["owners"])
        offset += ty["words"]
    assert offset == meta["output_words"]
    return "\n".join([
        "const INPUT_GEOMETRY: &[(usize,usize,bool)] = &["+", ".join(inputs)+"];",
        "const GRAPH: &[(usize,usize,Step)] = &["+", ".join(steps)+"];",
        "const OUTPUT_OWNERS: &[usize] = &["+", ".join(map(str,owners))+"];","",
    ])


def inspect(text, cells, measured=False):
    calls = {}
    bounds = None
    denied = {}
    for line in text.splitlines():
        tag, *words = line.split()
        if tag == "bounds":
            assert bounds is None
            bounds = dict(zip(("payload_bytes","alignment","owner_slots","owner_bytes"),map(int,words),strict=True))
        elif tag == "denied":
            kind, *values = words
            assert kind in ("payload","owners") and kind not in denied
            denied[kind] = dict(zip(("status","origin","successful_requests","private_before_cleanup"),map(int,values),strict=True))
            assert denied[kind]["status"] == 0x19402
        elif tag == "call":
            name, status, origin = words
            assert int(status) == 0 and name not in calls
            row = calls[name] = {"status": int(status), "origin": int(origin), "shapes": [], "words": []}
        elif tag == "shape":
            row["shapes"].append(list(map(int,words)))
        elif tag == "word":
            row["words"].append(bytes.fromhex(words[0]))
        elif tag == "verified":
            count, error = words
            assert int(count) == cells and math.isfinite(float(error))
            row["cells"], row["max_absolute_error"] = int(count), float(error)
        elif tag == "storage":
            row["storage"] = dict(zip(("requests","requested_bytes","copied_bytes_runtime_counter","zeroed_bytes","peak_payload_bytes"),map(int,words),strict=True))
        elif tag == "allocator":
            row["global_allocations"], row["global_allocated_bytes"] = map(int, words)
        elif tag == "sample":
            assert name == "actual" and measured
            seconds = float(words[0])
            assert math.isfinite(seconds) and seconds > 0
            row["seconds"] = seconds
        else:
            raise ValueError(line)
    assert bounds is not None
    import hashlib
    for row in calls.values():
        words = row.pop("words")
        assert row["cells"] == len(words) == cells and row["storage"]["requests"] > 0
        row["liveout_sha256"] = hashlib.sha256(b"".join(words)).hexdigest()
    assert ("actual" in calls and "seconds" in calls["actual"]) == measured
    return {"bounds": bounds, "calls": calls, "denial": denied}


def run_logged(args, folder, label, env, cwd=None):
    with (folder / (label+".stdout")).open("x") as out, (folder / (label+".stderr")).open("x") as err:
        subprocess.run(args,cwd=cwd or folder,env=env,stdout=out,stderr=err,check=True)


def form(root, template, driver, case, shapes, folder, code, worker_form, env):
    folder.mkdir(parents=True)
    source = root / "hosts/gpu/tests/fixtures/polybench" / (case["name"]+".mec")
    assert code.digest(source) == case["mech_sha256"]
    data = folder / "inputs.json"
    data.write_text(json.dumps(case["inputs"])+"\n")
    obj = folder / "entry.o"
    mode = {"original":"emit-compact","decoded":"emit-compact-decoded"}[worker_form]
    run_logged([driver,source,data,"0",f"{mode}={obj}"],folder,"emit",env,root)
    emitted = json.loads((folder/"emit.stdout").read_text().splitlines()[-1])
    assert emitted["status"] == "ok"
    meta_path = Path(emitted["metadata"])
    meta = code.read(meta_path)
    assert meta["symbol"] == "mech_compact_closed_v2" and meta["concrete_heap_context"]
    (folder/"allocation_graph.rs").write_text(graph_source(meta))
    (folder/"packets.rs").write_text(code.packets(case,meta,shapes))
    shutil.copyfile(template/"polybench_compact/worker.rs",folder/"main.rs")
    shutil.copyfile(template/"polybench_compact/workspace.rs",folder/"workspace.rs")
    shutil.copyfile(root/"src/core/tests/support/allocation_probe.rs",folder/"allocation_probe.rs")
    shutil.copytree(root/"hosts/gpu/src/native_artifact/compact_runtime",folder/"compact_runtime")
    result = {"source_sha256": code.digest(source),"object_sha256":code.digest(obj),
              "metadata_sha256":code.digest(meta_path),"allocation_graph":meta["workspace_allocation_graph"],
              "packet_sha256":code.digest(folder/"packets.rs"),"workers":{}}
    for probe in (False,True):
        label = "probe" if probe else "score"
        worker = folder/label
        command = ["rustc","--edition=2024","-Dwarnings","-C","opt-level=3","-C","panic=abort",
                   "--cfg","workspace_graph","-C","link-arg=entry.o","main.rs","-o",label]
        if probe:
            command.extend(["--cfg","allocation_probe"])
        run_logged(command,folder,"build-"+label,env)
        measurements = {}
        for adapter in ("system","workspace"):
            check = {}
            for task in ("check","changed"):
                tmp = f"{label}-{adapter}-{task}"
                run_logged([worker,adapter,task],folder,tmp,env)
                result_run = inspect((folder/(tmp+".stdout")).read_text(),len(case["expected"]))
                calls = result_run["calls"]
                assert list(calls) == (["warm","actual"] if task == "check" else ["warm","changed","retry"])
                assert set(result_run["denial"]) == ({"payload", "owners"} if adapter=="workspace" and task=="changed" else set())
                baseline = calls["warm"]["liveout_sha256"]
                for name, row in calls.items():
                    assert row["shapes"] == shapes
                    assert (row["liveout_sha256"] != baseline) == (name == "changed")
                    if probe:
                        assert (row["global_allocations"] == row["global_allocated_bytes"] == 0) == (adapter=="workspace")
                    else:
                        assert "global_allocations" not in row
                result_run["stdout_sha256"] = code.digest(folder/(tmp+".stdout"))
                check[task] = result_run
            measurements[adapter] = check
        result["workers"][label] = {"command":command, "sha256":code.digest(worker),"actors":measurements}
    return result


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1])
    p.add_argument("--driver",type=Path,required=True)
    p.add_argument("--case",required=True,dest="name")
    p.add_argument("--out",type=Path,required=True)
    args = p.parse_args()
    root, driver, out = args.repo.resolve(), args.driver.resolve(), args.out.resolve()
    code = load_worker_tools(root)
    fixture = root/"hosts/gpu/tests/fixtures/polybench"
    assert args.name in code.read(fixture/"optimization-protocol.json")["optimization"]
    case = next(c for c in code.read(fixture/"cases.json")["cases"] if c["name"]==args.name)
    shapes=code.read(fixture/"training-experiments/r233-compact-polybench-qualification.json")["cases"][args.name]["output_shapes"]
    template = Path(__file__).resolve().parent
    out.mkdir(parents=True,exist_ok=False)
    env = {k:v for k,v in os.environ.items() if not k.startswith(("MECH_","DYLD_","LD_"))}
    results = {}
    for f in ("original","decoded"):
        results[f] = form(root, template, driver, case, shapes, out/f, code, f, env)
    assert results["original"]["allocation_graph"] == results["decoded"]["allocation_graph"]
    for mode in ("check","changed"):
        reference = results["original"]["workers"]["score"]["actors"]["system"][mode]
        for f in results.values():
            for worker in f["workers"].values():
                for adapter in worker["actors"].values():
                    row = adapter[mode]
                    assert row["bounds"] == reference["bounds"]
                    for name, call in row["calls"].items():
                        for k in ("status","origin","cells","shapes","liveout_sha256","max_absolute_error","storage"):
                            assert call[k] == reference["calls"][name][k]
    receipt = {"schema":"mech.polybench.caller-workspace-qualification.v1","complete":True,
               "case":args.name,"compiler_sha256":code.digest(driver),"source_sha256":case["mech_sha256"],
               "worker_source_sha256":{n:code.digest(template/"polybench_compact"/n) for n in ("worker.rs","workspace.rs")},
               "calls_timed":0,"changed_input_oracle":"reverse both matrix axes and permute pinned strict-C live-outs under the existing finite tolerances; also compare all four adapter/form outputs bit for bit",
               "results":results}
    (out/"qualification.json").write_text(json.dumps(receipt,indent=2,allow_nan=False)+"\n")
    print(out/"qualification.json",flush=True)


if __name__=="__main__":
    main()
