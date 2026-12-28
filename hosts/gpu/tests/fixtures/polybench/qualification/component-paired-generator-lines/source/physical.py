from common import *
import re

study = HERE / "studies/paired-generator-lines"
component = read(study / "plan.json")
trace = {k: read(HERE / f"{k}-work.json") for k in "AB"}
forms = {}
for form in ("original", "decoded"):
    scored = {}
    for role in "AB":
        actor = read(valid(component["arms"][role]))["inventory"]["cases"]["deriche"][form]
        obj = valid(actor["object"])
        meta = read(obj.with_suffix(".metadata.json"))
        work = trace[role]["deriche/"+form]
        assert work["objects"]["scored"] == sha(obj) and work["full_liveout_transcript_matches"]
        asm = subprocess.check_output(["otool","-tvV","-p","_mech_compact_closed_v2",obj],text=True)
        text = asm.split("\n_mech_compact_closed_v2:\n",1)[1].splitlines()
        lines = [row for row in text if re.match(r"^[0-9a-f]{16}\t",row)]
        start = int(lines[0].split()[0],16)
        instructions = [row for row in lines if int(row.split()[0],16)<start+meta["code_bytes"]]
        ops = [line.split("\t")[1] for line in instructions]
        pattern = [f"f{op}.2d" for op in ("mul","mul","add","mul","add","mul","add")]
        bodies = [instructions[i-3:i+len(pattern)+6] for i in range(len(ops)-len(pattern)) if ops[i:i+len(pattern)]==pattern]
        assert len(bodies)==(4 if role=="B" else 0), (form,role,len(bodies))
        assert all(any("\tstr\tq" in row for row in body[-6:]) for body in bodies)
        roots = {}
        for root in meta["closed_row_generators"]:
            at=root["header"]
            hit=[line for line in work["trace"] if line.startswith(f"source-work actual Some({at}) ")
                 and "phase_calls: 1," in line]
            assert len(hit)==1
            rows,columns=root["destination_shape"]
            paired=root.get("paired_rows")
            seeds=root["overwritten_seed_maps"]
            assert len(seeds)==2
            assert all(seed["visits"]-1==rows for seed in seeds.values())
            if role=="B":
                assert paired["source_rows"]==columns and paired["paired_groups"]*2==columns
                assert paired["one_row_tail"]==0 and paired["proof"]["scratch_cells"]==root["scratch_cells"]
                assert set(paired["proof"]["row_read_strides"].values())=={8*rows}
            else:
                assert paired is None
            roots[at]={"reached_calls":len(hit),"source_rows":columns,"cells_per_recurrence":rows,
                       "complete_recurrences_in_each_row":len(seeds),
                       "simd_groups":paired["paired_groups"] if paired else 0,
                       "scalar_steps":rows*columns*len(seeds) if not paired else 0,
                       "paired_steps":rows*paired["paired_groups"]*len(seeds) if paired else 0}
        assert len(roots)==2
        scored[role]={"object":sha(obj),"worker":actor["worker"]["sha256"],
                      "code_bytes":meta["code_bytes"],"stack_bytes":meta["stack_bytes"],
                      "reached_roots":roots,"packed_loop_bodies":bodies,"storage":work["run"]["storage"]}
    assert trace["A"]["deriche/"+form]["trace"]==trace["B"]["deriche/"+form]["trace"]
    assert trace["A"]["deriche/"+form]["run"]==trace["B"]["deriche/"+form]["run"]
    before=sum(r["scalar_steps"] for r in scored["A"]["reached_roots"].values())
    after=sum(r["paired_steps"] for r in scored["B"]["reached_roots"].values())
    assert before==16384 and after==8192
    forms[form]={"scored":scored,"executed_scalar_steps_before":before,
                 "executed_paired_steps_after":after,"packed_multiply_instructions":4*after,
                 "packed_add_instructions":3*after,"source_arithmetic_order_preserved":True}
assert forms["original"]==forms["decoded"]

edges={}
edge_file=HERE/"edge/B/evidence.json"
for case, result in read(edge_file)["cases"].items():
    roots=result["completed_generators"]
    paired=[root["paired_rows"] for root in roots if "paired_rows" in root]
    edges[case]={"packed_roots":paired,"calls":len(result["outcomes"])+len(result["zero_capacity_status"])+len(result["partial_capacity_status"])+2}
    if "divergent" in case:
        assert len(roots)==1 and not paired
strict=HERE/"strict-changed/qualification.json"
assert read(strict)["complete"] and read(strict)["calls_timed"]==0
write(HERE/"physical.json", {"forms":forms,"changed_inputs":sha(strict),"edge_cases":edges,"edge_output_words":sha(edge_file),
                           "heap_requests_and_work_match":True,"timing_observations":0})
print("Both derived artifact forms replace 16,384 scalar recurrence steps with 8,192 paired steps. All recorded heap and source work matches.")
