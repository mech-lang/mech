from common import *
import re

study = HERE / "studies/generator-definite-initialization"
component = read(study / "plan.json")
forms = {}
trace = {k: read(HERE / f"{k}-work.json") for k in "AB"}
for form in ("original", "decoded"):
    scored = {}
    seed_loops = {}
    for role in "AB":
        case = read(valid(component["arms"][role]))["inventory"]["cases"]["deriche"][form]
        obj = valid(case["object"])
        meta = read(obj.with_suffix(".metadata.json"))
        observed = trace[role]["deriche/"+form]
        assert observed["objects"]["scored"] == sha(obj)
        assert observed["full_liveout_transcript_matches"]
        assert len(meta["closed_row_generators"]) == 2
        asm = subprocess.check_output(["otool", "-tvV", "-p", "_mech_compact_closed_v2", obj], text=True)
        lines = asm.splitlines()
        instructions = {
            int(line.split("\t")[0],16): line for line in lines if re.match(r"^[0-9a-f]{16}\t",line)
        }
        if role == "A":
            seed_loops = {}
            for i in range(len(lines)-6):
                z = re.search(r"\tmov\t(x\d+), #0x0$", lines[i])
                bank = re.search(r"\tadd\t(x\d+), x\d+, #(0x200|0x600)$", lines[i+1])
                if not (z and bank):
                    continue
                store = re.search(r"\tstr\t"+z[1]+r", \["+bank[1]+r", (x\d+), lsl #3\]$",lines[i+2])
                if not store:
                    continue
                assert re.search(r"\tadd\t"+store[1]+", "+store[1]+r", #0x1$",lines[i+3])
                target = int(re.search(r"\tb\t(0x[0-9a-f]+)$",lines[i+6])[1],16)
                loop = [instructions[a] for a in range(target, target+48,4) if a in instructions]
                address = int(lines[i].split("\t")[0], 16)
                entered = next(int(branch[1],16) for row in loop
                               if (branch := re.search(r"\tb.lo\t(0x[0-9a-f]+)$",row)))
                assert 0 <= address-entered <= 20
                assert all(not re.search(r"\t(b|bl|br|cbz|cbnz|b\.[a-z]+)\t", instructions[a])
                           for a in range(entered,address,4))
                assert any(f"\tcmp\t{store[1]}, #0x40" in row for row in loop)
                seed_loops[lines[i].split("\t")[0]] = {
                    "bank_offset_bytes":int(bank[2],16), "store_loop":lines[i:i+7],
                    "test":loop,
                }
            assert len(seed_loops)==4
        else:
            assert not re.search(r"\tmov\t(x\d+), #0x0\n[^\n]*\tadd\t(x\d+), x\d+, #(0x200|0x600)\n[^\n]*\tstr\t\1, \[\2, x\d+, lsl #3\]",asm)
        roots = {}
        for root in meta["closed_row_generators"]:
            header = root["header"]
            assert any(r.startswith(f"source-work actual Some({header}) ") and "phase_calls: 1," in r
                       for r in observed["trace"])
            omitted = root.get("overwritten_seed_maps",{})
            assert len(omitted) == (2 if role == "B" else 0)
            rows, columns = root["destination_shape"]
            assert rows == columns == 64
            cells = sum(seed["visits"] - 1 for seed in omitted.values()) * columns
            roots[header] = {"admitted_calls":1,"source_rows":columns,"cells_per_row_seed":rows,
                             "omitted_maps":omitted,"omitted_stores":cells}
        scored[role] = {"object":sha(obj),"prepared_worker":case["worker"]["sha256"],
                        "code_bytes": meta["code_bytes"],"stack_bytes":meta["stack_bytes"],"roots":roots}
    assert trace["A"]["deriche/"+form]["trace"] == trace["B"]["deriche/"+form]["trace"]
    assert trace["A"]["deriche/"+form]["run"] == trace["B"]["deriche/"+form]["run"]
    removed = sum(r["omitted_stores"] for r in scored["B"]["roots"].values())
    assert removed == 16384
    forms[form] = {"scored":scored,"previous_machine_seed_loops":seed_loops,
                   "omitted_f64_stores":removed,"omitted_bytes":removed*8}
assert forms["original"] == forms["decoded"]
edge_path = HERE/"edge/B/evidence.json"
edge = read(edge_path)
edge_out = {}
for case, form in edge["cases"].items():
    edge_out[case] = {
        "seed_maps_omitted":sum(len(r["overwritten_seed_maps"]) for r in form["completed_generators"]),
        "calls":len(form["outcomes"])+len(form["zero_capacity_status"])+len(form["partial_capacity_status"])+2,
        "evidence":form["source_sha256"],
    }
strict_path = HERE/"strict-changed/qualification.json"
assert read(strict_path)["complete"] and read(strict_path)["calls_timed"] == 0
write(HERE/"physical.json",{"description":"Closed generator source control and exact machine code for reached literal seed loops.",
     "forms":forms,"qualified":edge_out,"witnesses":{p.name:sha(p) for p in (edge_path,strict_path)},
     "heap_storage_and_work_identical":True, "timing_observations":0})
print("Both forms remove four reached seed loops, 16,384 stores and 131,072 bytes per complete call.")
