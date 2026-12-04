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


def automatic_source(meta):
    route = meta.get("automatic_matrix_storage", {})
    plan = route.get("plan", {})
    steps = plan.get("steps", [])
    product_only = bool(steps) and all(step["op"] == "product" for step in steps)
    epilogue = (len(steps) >= 2 and steps[0]["op"] == "product"
                and all(step["op"] == "broadcast" for step in steps[1:])
                and all(step["storage"] == "scalar or independent SIMD lanes" for step in steps[:-1])
                and steps[-1]["storage"] == "result" and plan["scratch_slots"] == 0)
    if not (route.get("selected")
            and route["arithmetic"]["symbol"] == "mech_compact_f64_products"
            and (product_only or epilogue)):
        return [
            "const AUTO_TIER: Option<(usize,usize)> = None;",
            "const AUTO_INPUTS: &[(usize,usize,Option<[usize;2]>)] = &[];",
            "const AUTO_PRODUCTS: &[ProductAllocation] = &[];",
        ]

    def integer(value):
        assert type(value) is int and value >= 0
        return str(value)

    def optional(value):
        return "None" if value is None else f"Some({integer(value)})"

    def axis(schema):
        if "fixed" in schema:
            extent = integer(schema["fixed"])
            return f"(None,{extent},Some({extent}))"
        return f"({optional(schema['parameter'])},{integer(schema['minimum'])},{optional(schema['maximum'])})"

    inputs = []
    operands = {value for step in plan["steps"] for value in step["operands"]}
    for port in plan["inputs"]:
        if port["value"] in operands:
            assert epilogue or port["matrix"]
            fixed = port["fixed_shape"]
            shape = "None" if fixed is None else f"Some([{','.join(map(integer, fixed))}])"
            inputs.append(f"({integer(port['value'])},{integer(port['packet_offset'])},{shape})")

    products = []
    for step in plan["steps"]:
        assert step["fully_overwritten"] and len(step["operands"]) == len(step["output_schema"]) == 2
        place = step["storage"]
        slot = "None" if epilogue or place == "result" else optional(place["scratch_slot"])
        operands = ",".join(map(integer, step["operands"]))
        axes = ",".join(map(axis, step["output_schema"]))
        products.append(f"ProductAllocation {{ operands: [{operands}], output: {integer(step['output'])}, "
                        f"axes: [{axes}], scratch: {slot} }}")

    return [
        f"const AUTO_TIER: Option<(usize,usize)> = Some(({integer(route['stack_tier_bytes'])},{integer(plan['scratch_slots'])}));",
        f"const AUTO_INPUTS: &[(usize,usize,Option<[usize;2]>)] = &[{','.join(inputs)}];",
        f"const AUTO_PRODUCTS: &[ProductAllocation] = &[{','.join(products)}];",
    ]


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
        *automatic_source(meta),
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
              "effective_automatic_storage":meta.get("automatic_matrix_storage"),
              "packet_sha256":code.digest(folder/"packets.rs"),"workers":{}}
    for probe in (False,True):
        label = "probe" if probe else "score"
        worker = folder/label
        command = ["rustc","--edition=2024","-Dwarnings","-C","opt-level=3","-C","panic=abort",
                   "--cfg","workspace_graph","-C","link-arg=entry.o","main.rs","-o",label]
        if probe:
            command.extend(["--cfg","allocation_probe"])
        command = code.compact_runtime_link(command, obj)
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


def compare_denials(result, folder, reference, code, env):
    """Replay both complete Objects against identical genuinely short backings."""
    historical = reference / "entry.o"
    shutil.copyfile(historical, folder / "reference.o")
    command = list(result["workers"]["probe"]["command"])
    flags = code.compact_runtime_flags(folder / "entry.o")
    assert command[1:1+len(flags)] == flags
    command = code.compact_runtime_link([command[0], *command[1+len(flags):]], historical)
    command[command.index("link-arg=entry.o")] = "link-arg=reference.o"
    command[command.index("-o") + 1] = "reference-probe"
    run_logged(command, folder, "build-reference", env)
    bound = result["workers"]["probe"]["actors"]["workspace"]["check"]["bounds"]
    total, slots = bound["payload_bytes"], bound["owner_slots"]
    assert total >= 8 and slots > 0
    rows = []
    for budget, owners in dict.fromkeys([(0, slots), (total - 8, slots), (total, 0)]):
        row = {"payload_bytes": budget, "owner_slots": owners}
        for worker in ("probe", "reference-probe"):
            label = f"denial-only-{budget}-{owners}-{worker}"
            run_logged([folder / worker, "denial-only", str(budget), str(owners)], folder, label, env)
            tag, kind, status, origin, requests, private = (folder / (label + ".stdout")).read_text().split()
            assert (tag, kind, int(status)) == ("denied", "replay", 0x19402)
            row[worker] = dict(status=int(status), origin=int(origin), successful_requests=int(requests),
                               private_before_cleanup=int(private))
        assert row["probe"] == row["reference-probe"], row
        rows.append(row)
    return {"reference_object_sha256": code.digest(historical), "same_capacity_failures": rows}


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--repo",type=Path,default=Path(__file__).resolve().parents[1])
    p.add_argument("--driver",type=Path,required=True)
    p.add_argument("--case",required=True,dest="name")
    p.add_argument("--out",type=Path,required=True)
    p.add_argument("--denial-reference", type=Path,
                   help="earlier qualification directory with the source-order dynamic Objects")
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
    reference = args.denial_reference.resolve() if args.denial_reference is not None else None
    if reference is not None:
        comparison = code.read(reference / "qualification.json")
        assert comparison["complete"] and comparison["source_sha256"] == case["mech_sha256"]
    results = {}
    for f in ("original","decoded"):
        results[f] = form(root, template, driver, case, shapes, out/f, code, f, env)
        if reference is not None:
            assert code.digest(reference/f/"entry.o") == comparison["results"][f]["object_sha256"]
            results[f]["source_order_denial_comparison"] = compare_denials(results[f], out/f, reference/f, code, env)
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
